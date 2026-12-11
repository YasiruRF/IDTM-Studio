use idtm_core::InstructionKind;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// Configuration for IDTM's post-instruction runtime Entropy ("Meltdown") engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EntropyMode {
    /// Canonical specification behaviour: uniform random selection across the 10 mutable instructions.
    #[default]
    Random,
    /// Reproducible deterministic pseudo-random entropy seeded with `u64`.
    Seeded(u64),
    /// Inspector debug override: temporarily suspends post-execution instruction mutation.
    Frozen,
}

impl EntropyMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Random => "Live Entropy (Random)",
            Self::Seeded(_) => "Seeded Entropy (Deterministic)",
            Self::Frozen => "Frozen (Debug Override)",
        }
    }
}

/// Audit record of a single post-execution instruction mutation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntropyMutation {
    pub step: u64,
    pub instruction_index: usize,
    pub before: InstructionKind,
    pub after: InstructionKind,
}

/// Executes IDTM's post-instruction code decay while enforcing strict immunity for `NoOp`, `ˀ`, and `ˁ`.
#[derive(Debug, Clone)]
pub struct EntropyEngine {
    mode: EntropyMode,
    active_seed: u64,
    rng: ChaCha8Rng,
}

impl EntropyEngine {
    pub fn new(mode: EntropyMode) -> Self {
        let active_seed = match mode {
            EntropyMode::Seeded(seed) => seed,
            EntropyMode::Random | EntropyMode::Frozen => rand::thread_rng().r#gen(),
        };
        Self {
            mode,
            active_seed,
            rng: ChaCha8Rng::seed_from_u64(active_seed),
        }
    }

    pub fn reset(&mut self, mode: EntropyMode) {
        *self = Self::new(mode);
    }

    pub const fn mode(&self) -> EntropyMode {
        self.mode
    }

    pub const fn active_seed(&self) -> u64 {
        self.active_seed
    }

    /// Mutates `current` if eligible under IDTM's Entropy rules.
    ///
    /// - `(no tehtar)`, `ˀ` (`LoopStart`), and `ˁ` (`LoopEnd`) NEVER mutate.
    /// - Other instructions never mutate *into* those three.
    /// - An instruction *may* mutate into itself (`1/10` probability).
    pub fn mutate_after_exec(
        &mut self,
        step: u64,
        instruction_index: usize,
        current: InstructionKind,
    ) -> (InstructionKind, Option<EntropyMutation>) {
        if !current.is_entropy_mutable() || matches!(self.mode, EntropyMode::Frozen) {
            return (current, None);
        }

        let pool = InstructionKind::MUTABLE_POOL;
        let idx = self.rng.gen_range(0..pool.len());
        let next = pool[idx];
        let event = EntropyMutation {
            step,
            instruction_index,
            before: current,
            after: next,
        };
        (next, Some(event))
    }
}
