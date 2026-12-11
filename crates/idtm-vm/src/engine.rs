use std::collections::VecDeque;

use idtm_core::{Diagnostic, InstructionKind, LoopMatchMode, ParsedProgram, Span};
use serde::{Deserialize, Serialize};

use crate::decoder::{RuntimeInstruction, decode_program};
use crate::entropy::{EntropyEngine, EntropyMode, EntropyMutation};
use crate::io::{InputParseError, InputValue, IoBus};
use crate::memory::{Cell, InfiniteMemory, MemoryLimitError, SparseCoord};
use crate::parser_bridge::parse_and_validate;
use crate::pointer::{BoundsPolicy, PointerError, PointerState};

/// Tunable execution profile and resource limits for an IDTM virtual machine instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VmConfig {
    pub bounds_policy: BoundsPolicy,
    pub loop_mode: LoopMatchMode,
    pub entropy_mode: EntropyMode,
    pub max_steps: u64,
    pub max_allocated_cells: usize,
    pub history_capacity: usize,
    /// If `true`, `NoOp` (unmarked prose comment tengwar) are fast-forwarded during single-stepping.
    pub skip_nops_on_step: bool,
}

impl Default for VmConfig {
    fn default() -> Self {
        Self {
            bounds_policy: BoundsPolicy::StrictNonNegative,
            loop_mode: LoopMatchMode::Balanced,
            entropy_mode: EntropyMode::Random,
            max_steps: 250_000,
            max_allocated_cells: 65_536,
            history_capacity: 512,
            skip_nops_on_step: false,
        }
    }
}

/// Execution lifecycle state reported to the IDE status bar and visualiser controls.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VmStatus {
    Ready,
    Running,
    Paused,
    /// Suspended on an `ԑ` (`Input`) instruction waiting for user input.
    AwaitingInput {
        instruction_index: usize,
        span: Span,
    },
    Halted,
    StepLimitReached {
        limit: u64,
    },
    RuntimeError(VmRuntimeError),
}

impl VmStatus {
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Halted | Self::StepLimitReached { .. } | Self::RuntimeError(_)
        )
    }

    pub fn label(&self) -> String {
        match self {
            Self::Ready => "Ready".to_string(),
            Self::Running => "Running".to_string(),
            Self::Paused => "Paused".to_string(),
            Self::AwaitingInput { .. } => "Awaiting Input (ԑ)".to_string(),
            Self::Halted => "Completed".to_string(),
            Self::StepLimitReached { limit } => format!("Step Limit Reached ({limit})"),
            Self::RuntimeError(err) => format!("Runtime Error: {err}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
pub enum VmRuntimeError {
    #[error("static syntax error(s) prevent execution: {0}")]
    SyntaxError(String),
    #[error("{0}")]
    Pointer(#[from] PointerError),
    #[error("memory limit exceeded: more than {limit} non-zero cells allocated")]
    MemoryLimit { limit: usize },
    #[error("unmatched loop delimiter at instruction #{instruction_index}")]
    UnmatchedLoop { instruction_index: usize },
    #[error("input parse error: {0}")]
    Input(#[from] InputParseError),
}

impl From<MemoryLimitError> for VmRuntimeError {
    fn from(err: MemoryLimitError) -> Self {
        Self::MemoryLimit { limit: err.limit }
    }
}

/// Snapshot of a single executed instruction for the Execution History panel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepRecord {
    pub step_number: u64,
    pub instruction_index: usize,
    pub executed_kind: InstructionKind,
    pub mutated_to: Option<InstructionKind>,
    pub active_dimension: i128,
    pub pointer_coord: SparseCoord,
    pub cell_after: Cell,
    pub emitted_output: Option<String>,
    pub span: Span,
}

/// Complete steppable IDTM Virtual Machine.
#[derive(Debug, Clone)]
pub struct VirtualMachine {
    config: VmConfig,
    parsed: ParsedProgram,
    program: Vec<RuntimeInstruction>,
    ip: usize,
    step_count: u64,
    status: VmStatus,
    pointer: PointerState,
    memory: InfiniteMemory,
    io: IoBus,
    entropy: EntropyEngine,
    history: VecDeque<StepRecord>,
    mutations: VecDeque<EntropyMutation>,
}

impl VirtualMachine {
    /// Compiles and initializes a new VM instance from raw UTF-8 Tengwar source.
    pub fn from_source(source: &str, config: VmConfig) -> Result<Self, Vec<Diagnostic>> {
        let parsed = parse_and_validate(source, config.loop_mode)?;
        Ok(Self::from_parsed(parsed, config))
    }

    /// Initializes a VM from an already-parsed program (even if warnings are present;
    /// if errors are present, status starts in `RuntimeError::SyntaxError`).
    pub fn from_parsed(parsed: ParsedProgram, config: VmConfig) -> Self {
        let program = decode_program(&parsed);
        let initial_status = if parsed.has_errors() {
            let msg = parsed
                .diagnostics
                .iter()
                .find(|d| d.code.starts_with('E'))
                .map(|d| d.message.clone())
                .unwrap_or_else(|| "invalid loop structure".to_string());
            VmStatus::RuntimeError(VmRuntimeError::SyntaxError(msg))
        } else if program.is_empty() {
            VmStatus::Halted
        } else {
            VmStatus::Ready
        };

        Self {
            config,
            parsed,
            program,
            ip: 0,
            step_count: 0,
            status: initial_status,
            pointer: PointerState::new(),
            memory: InfiniteMemory::new(config.max_allocated_cells),
            io: IoBus::new(),
            entropy: EntropyEngine::new(config.entropy_mode),
            history: VecDeque::with_capacity(config.history_capacity.min(1024)),
            mutations: VecDeque::with_capacity(config.history_capacity.min(1024)),
        }
    }

    /// Resets memory, pointer, I/O, instruction mutations, and step counter back to initial state.
    pub fn reset(&mut self) {
        self.program = decode_program(&self.parsed);
        self.ip = 0;
        self.step_count = 0;
        self.pointer.reset();
        self.memory = InfiniteMemory::new(self.config.max_allocated_cells);
        self.io.reset();
        self.entropy.reset(self.config.entropy_mode);
        self.history.clear();
        self.mutations.clear();
        self.status = if self.parsed.has_errors() {
            let msg = self
                .parsed
                .diagnostics
                .iter()
                .find(|d| d.code.starts_with('E'))
                .map(|d| d.message.clone())
                .unwrap_or_else(|| "invalid loop structure".to_string());
            VmStatus::RuntimeError(VmRuntimeError::SyntaxError(msg))
        } else if self.program.is_empty() {
            VmStatus::Halted
        } else {
            VmStatus::Ready
        };
    }

    pub fn update_config(&mut self, config: VmConfig) {
        let entropy_changed = self.config.entropy_mode != config.entropy_mode;
        self.config = config;
        if entropy_changed {
            self.entropy.reset(config.entropy_mode);
        }
    }

    pub const fn config(&self) -> VmConfig {
        self.config
    }

    pub const fn ip(&self) -> usize {
        self.ip
    }

    pub const fn step_count(&self) -> u64 {
        self.step_count
    }

    pub fn status(&self) -> &VmStatus {
        &self.status
    }

    pub fn pointer(&self) -> &PointerState {
        &self.pointer
    }

    pub fn memory(&self) -> &InfiniteMemory {
        &self.memory
    }

    pub fn current_cell(&self) -> Cell {
        self.memory.read(self.pointer.coord())
    }

    pub fn io(&self) -> &IoBus {
        &self.io
    }

    pub fn io_mut(&mut self) -> &mut IoBus {
        &mut self.io
    }

    pub fn entropy(&self) -> &EntropyEngine {
        &self.entropy
    }

    pub fn instructions(&self) -> &[RuntimeInstruction] {
        &self.program
    }

    pub fn current_instruction(&self) -> Option<&RuntimeInstruction> {
        self.program.get(self.ip)
    }

    pub fn history(&self) -> &VecDeque<StepRecord> {
        &self.history
    }

    pub fn mutations(&self) -> &VecDeque<EntropyMutation> {
        &self.mutations
    }

    pub fn pause(&mut self) {
        if matches!(self.status, VmStatus::Running) {
            self.status = VmStatus::Paused;
        }
    }

    pub fn stop(&mut self) {
        if !self.status.is_terminal() {
            self.status = VmStatus::Halted;
        }
    }

    /// Supplies interactive input when the VM is paused in `VmStatus::AwaitingInput`,
    /// immediately completing the pending `ԑ` instruction.
    pub fn submit_interactive_input(&mut self, raw: &str) -> Result<&VmStatus, VmRuntimeError> {
        let parsed = InputValue::parse_prompt_entry(raw)?;
        self.io.push_input(parsed);
        if matches!(self.status, VmStatus::AwaitingInput { .. }) {
            self.status = VmStatus::Running;
            self.step_single_internal()?;
        }
        Ok(&self.status)
    }

    /// Executes a single VM step (optionally fast-forwarding unmarked `NoOp` commentary carriers if configured).
    pub fn step(&mut self) -> Result<&VmStatus, VmRuntimeError> {
        if self.status.is_terminal() || matches!(self.status, VmStatus::AwaitingInput { .. }) {
            return Ok(&self.status);
        }

        loop {
            let was_nop = self
                .program
                .get(self.ip)
                .is_some_and(|ins| ins.current_kind == InstructionKind::NoOp);
            self.step_single_internal()?;
            if !self.config.skip_nops_on_step
                || !was_nop
                || self.status.is_terminal()
                || matches!(self.status, VmStatus::AwaitingInput { .. })
            {
                break;
            }
        }

        if matches!(self.status, VmStatus::Running) {
            self.status = VmStatus::Paused;
        }
        Ok(&self.status)
    }

    /// Executes up to `chunk_budget` steps in one slice (ideal for responsive non-blocking GUI frame ticks).
    pub fn run_slice(&mut self, chunk_budget: usize) -> Result<&VmStatus, VmRuntimeError> {
        if self.status.is_terminal() || matches!(self.status, VmStatus::AwaitingInput { .. }) {
            return Ok(&self.status);
        }
        self.status = VmStatus::Running;
        for _ in 0..chunk_budget {
            if self.status.is_terminal() || matches!(self.status, VmStatus::AwaitingInput { .. }) {
                break;
            }
            self.step_single_internal()?;
        }
        Ok(&self.status)
    }

    /// Runs synchronously until program termination, input request, step limit, or runtime error.
    pub fn run_to_completion(&mut self) -> Result<&VmStatus, VmRuntimeError> {
        while !self.status.is_terminal() && !matches!(self.status, VmStatus::AwaitingInput { .. }) {
            self.run_slice(4096)?;
        }
        Ok(&self.status)
    }

    fn step_single_internal(&mut self) -> Result<(), VmRuntimeError> {
        if self.ip >= self.program.len() {
            self.status = VmStatus::Halted;
            return Ok(());
        }

        if self.step_count >= self.config.max_steps {
            self.status = VmStatus::StepLimitReached {
                limit: self.config.max_steps,
            };
            return Ok(());
        }

        let current_ip = self.ip;
        let kind = self.program[current_ip].current_kind;
        let span = self.program[current_ip].span;
        let peer = self.program[current_ip].matching_loop_peer;

        // Check input availability BEFORE mutating state or advancing step count
        if kind == InstructionKind::Input && self.io.pending_inputs() == 0 {
            self.status = VmStatus::AwaitingInput {
                instruction_index: current_ip,
                span,
            };
            return Ok(());
        }

        let mut next_ip = current_ip + 1;
        let mut emitted_output = None;

        let exec_result: Result<(), VmRuntimeError> = (|| {
            match kind {
                InstructionKind::NoOp => {}
                InstructionKind::MoveForward => {
                    self.pointer.move_forward();
                }
                InstructionKind::MoveBackward => {
                    self.pointer.move_backward(self.config.bounds_policy)?;
                }
                InstructionKind::IncrementDimension => {
                    self.pointer.increment_dimension();
                }
                InstructionKind::DecrementDimension => {
                    self.pointer
                        .decrement_dimension(self.config.bounds_policy)?;
                }
                InstructionKind::IncrementChar => {
                    let coord = self.pointer.coord().clone();
                    self.memory.mutate(&coord, Cell::increment_char)?;
                }
                InstructionKind::DecrementChar => {
                    let coord = self.pointer.coord().clone();
                    self.memory.mutate(&coord, Cell::decrement_char)?;
                }
                InstructionKind::IncrementInt => {
                    let coord = self.pointer.coord().clone();
                    self.memory.mutate(&coord, Cell::increment_int)?;
                }
                InstructionKind::DecrementInt => {
                    let coord = self.pointer.coord().clone();
                    self.memory.mutate(&coord, Cell::decrement_int)?;
                }
                InstructionKind::LoopStart => {
                    let end_idx = peer.ok_or(VmRuntimeError::UnmatchedLoop {
                        instruction_index: current_ip,
                    })?;
                    let cell = self.memory.read(self.pointer.coord());
                    if cell.is_default_zero() {
                        next_ip = end_idx + 1;
                    }
                }
                InstructionKind::LoopEnd => {
                    let start_idx = peer.ok_or(VmRuntimeError::UnmatchedLoop {
                        instruction_index: current_ip,
                    })?;
                    next_ip = start_idx;
                }
                InstructionKind::Output => {
                    let cell = self.memory.read(self.pointer.coord());
                    emitted_output = Some(self.io.write_cell_output(&cell));
                }
                InstructionKind::Input => {
                    let input_val = self
                        .io
                        .pop_input()
                        .expect("verified non-empty input queue above");
                    let coord = self.pointer.coord().clone();
                    self.memory
                        .mutate(&coord, |cell| input_val.apply_to_cell(cell))?;
                }
            }
            Ok(())
        })();

        if let Err(err) = exec_result {
            self.status = VmStatus::RuntimeError(err.clone());
            return Err(err);
        }

        self.step_count += 1;

        // Apply post-instruction IDTM Entropy ("Meltdown")
        let (after_kind, mutation_event) =
            self.entropy
                .mutate_after_exec(self.step_count, current_ip, kind);
        let mut mutated_to = None;
        if let Some(ev) = mutation_event {
            self.program[current_ip].current_kind = after_kind;
            self.program[current_ip].mutation_count += 1;
            mutated_to = Some(after_kind);
            if self.mutations.len() >= self.config.history_capacity {
                self.mutations.pop_front();
            }
            self.mutations.push_back(ev);
        }

        let record = StepRecord {
            step_number: self.step_count,
            instruction_index: current_ip,
            executed_kind: kind,
            mutated_to,
            active_dimension: self.pointer.active_dimension(),
            pointer_coord: self.pointer.coord().clone(),
            cell_after: self.memory.read(self.pointer.coord()),
            emitted_output,
            span,
        };
        if self.history.len() >= self.config.history_capacity {
            self.history.pop_front();
        }
        self.history.push_back(record);

        self.ip = next_ip;
        if self.ip >= self.program.len() {
            self.status = VmStatus::Halted;
        }
        Ok(())
    }
}
