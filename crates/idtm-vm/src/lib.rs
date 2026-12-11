//! Verified Infinite Dimensional Tengwar Meltdown (IDTM) virtual machine.
//!
//! Modularized strictly into 7 subsystems:
//! 1. `parser_bridge` — Lexer/parser validation gateway
//! 2. `decoder` — Runtime instruction slot decoder
//! 3. `memory` — Dual-type wiping `Cell` & sparse infinite-dimensional tensor `InfiniteMemory`
//! 4. `pointer` — Multi-dimensional `PointerState` & `BoundsPolicy`
//! 5. `engine` — Steppable `VirtualMachine`, execution limits, and history recorder
//! 6. `io` — Dual-type `InputValue` parser and `IoBus`
//! 7. `entropy` — Post-instruction runtime `EntropyEngine` (`Random`, `Seeded`, `Frozen`)

pub mod decoder;
pub mod engine;
pub mod entropy;
pub mod io;
pub mod memory;
pub mod parser_bridge;
pub mod pointer;

pub use decoder::{RuntimeInstruction, decode_program};
pub use engine::{StepRecord, VirtualMachine, VmConfig, VmRuntimeError, VmStatus};
pub use entropy::{EntropyEngine, EntropyMode, EntropyMutation};
pub use io::{InputParseError, InputValue, IoBus};
pub use memory::{Cell, InfiniteMemory, MemoryLimitError, SparseCoord};
pub use parser_bridge::parse_and_validate;
pub use pointer::{BoundsPolicy, PointerError, PointerState};

#[cfg(test)]
mod tests {
    use idtm_core::{InstructionKind, SHORT_CARRIER};

    use super::*;

    fn encode(ops: &[InstructionKind]) -> String {
        let mut out = String::new();
        for (i, op) in ops.iter().enumerate() {
            // Cycle across distinct base tengwar to verify carrier independence!
            let carrier = char::from_u32(0xE000 + (i as u32 % 24)).unwrap_or(SHORT_CARRIER);
            out.push_str(&op.encode_on_carrier(carrier));
        }
        out
    }

    #[test]
    fn linear_program_is_100_percent_immune_to_entropy_across_runs() {
        // Straight-line program outputting "Hi!" + integer 3:
        // 'H' is index 28 + 7 = 35 in char ring (`a-z` = 1..26, `' '` = 27, `'A'` = 28 -> `'H'` = 35)
        // Or decrementing from 'a' / incrementing from empty:
        // Let's output "ab" in cell (0,0) and int 2 in dimension 1 cell (0,1)!
        let ops = [
            InstructionKind::IncrementChar,      // 'a'
            InstructionKind::Output,             // emits "a"
            InstructionKind::IncrementChar,      // 'b'
            InstructionKind::Output,             // emits "b"
            InstructionKind::IncrementDimension, // dim 1 (still at origin!)
            InstructionKind::MoveForward,        // coord [d1:1]
            InstructionKind::IncrementInt,       // 1
            InstructionKind::IncrementInt,       // 2
            InstructionKind::Output,             // emits "2"
            InstructionKind::MoveBackward,       // back to origin [all 0] where 'b' lives!
            InstructionKind::Output, // emits "b" — proves true multi-D tensor origin sharing!
        ];
        let src = encode(&ops);

        for seed in 0..25 {
            let cfg = VmConfig {
                entropy_mode: EntropyMode::Seeded(seed),
                ..VmConfig::default()
            };
            let mut vm = VirtualMachine::from_source(&src, cfg).expect("valid source");
            vm.run_to_completion().expect("clean run");
            assert_eq!(vm.status(), &VmStatus::Halted);
            assert_eq!(vm.io().output_text(), "ab2b");
            // Verify every executed mutable instruction mutated after running
            assert_eq!(vm.mutations().len(), ops.len());
        }
    }

    #[test]
    fn dual_type_cell_wiping_obeys_specification() {
        // Increment int to 3, then increment char once -> int wiped to 0, char becomes 'a'.
        // Then increment int once -> char wiped to (empty), int becomes 1 -> output "1".
        let ops = [
            InstructionKind::IncrementInt,
            InstructionKind::IncrementInt,
            InstructionKind::IncrementInt,
            InstructionKind::IncrementChar,
            InstructionKind::Output, // 'a'
            InstructionKind::IncrementInt,
            InstructionKind::Output, // '1' (not '4'!)
        ];
        let mut vm =
            VirtualMachine::from_source(&encode(&ops), VmConfig::default()).expect("valid");
        vm.run_to_completion().expect("exec");
        assert_eq!(vm.io().output_text(), "a1");
    }

    #[test]
    fn strict_bounds_halts_on_underflow_while_clamped_continues() {
        let src = encode(&[InstructionKind::MoveBackward]);
        let mut strict_vm = VirtualMachine::from_source(&src, VmConfig::default()).expect("valid");
        let res = strict_vm.run_to_completion();
        assert!(matches!(
            res,
            Err(VmRuntimeError::Pointer(PointerError::CoordinateUnderflow {
                dimension: 0
            }))
        ));

        let clamped_cfg = VmConfig {
            bounds_policy: BoundsPolicy::ClampAtZero,
            ..VmConfig::default()
        };
        let mut clamped_vm = VirtualMachine::from_source(&src, clamped_cfg).expect("valid");
        clamped_vm.run_to_completion().expect("clamped ok");
        assert_eq!(clamped_vm.pointer().active_axis_position(), 0);
    }

    #[test]
    fn loop_skips_when_cell_is_empty_and_zero_and_mutates_body_when_active() {
        // 1. At initial empty/0 cell, loop `ˀ [INT+ OUT] ˁ` must be skipped completely!
        let skip_ops = [
            InstructionKind::LoopStart,
            InstructionKind::IncrementInt,
            InstructionKind::Output,
            InstructionKind::LoopEnd,
            InstructionKind::IncrementChar,
            InstructionKind::Output,
        ];
        let mut vm =
            VirtualMachine::from_source(&encode(&skip_ops), VmConfig::default()).expect("valid");
        vm.run_to_completion().expect("skip ok");
        assert_eq!(vm.io().output_text(), "a");

        // 2. With Frozen entropy override, standard Brainfuck-style countdown loop `++ [ - ]` terminates at 0!
        let countdown_ops = [
            InstructionKind::IncrementInt,
            InstructionKind::IncrementInt,
            InstructionKind::IncrementInt,
            InstructionKind::LoopStart,
            InstructionKind::Output,
            InstructionKind::DecrementInt,
            InstructionKind::LoopEnd,
        ];
        let frozen_cfg = VmConfig {
            entropy_mode: EntropyMode::Frozen,
            ..VmConfig::default()
        };
        let mut frozen_vm =
            VirtualMachine::from_source(&encode(&countdown_ops), frozen_cfg).expect("valid");
        frozen_vm.run_to_completion().expect("countdown ok");
        assert_eq!(frozen_vm.io().output_text(), "321");

        // 3. Under live seeded Entropy, `LoopStart`, `LoopEnd`, and `NoOp` NEVER mutate even after 500 steps!
        let meltdown_ops = [
            InstructionKind::IncrementInt,
            InstructionKind::LoopStart,
            InstructionKind::NoOp,
            InstructionKind::IncrementInt,
            InstructionKind::LoopEnd,
        ];
        let seeded_cfg = VmConfig {
            entropy_mode: EntropyMode::Seeded(42),
            bounds_policy: BoundsPolicy::ClampAtZero,
            max_steps: 500,
            ..VmConfig::default()
        };
        let mut melt_vm =
            VirtualMachine::from_source(&encode(&meltdown_ops), seeded_cfg).expect("valid");
        let _ = melt_vm.run_to_completion();
        assert_eq!(
            melt_vm.instructions()[1].current_kind,
            InstructionKind::LoopStart
        );
        assert_eq!(
            melt_vm.instructions()[2].current_kind,
            InstructionKind::NoOp
        );
        assert_eq!(
            melt_vm.instructions()[4].current_kind,
            InstructionKind::LoopEnd
        );
        assert!(melt_vm.instructions()[3].mutation_count > 0);
    }

    #[test]
    fn interactive_input_pauses_and_resumes_for_both_ints_and_chars() {
        let io_ops = [
            InstructionKind::Input,
            InstructionKind::IncrementInt,
            InstructionKind::Output,
            InstructionKind::Input,
            InstructionKind::IncrementChar,
            InstructionKind::Output,
        ];
        let mut vm =
            VirtualMachine::from_source(&encode(&io_ops), VmConfig::default()).expect("valid");
        vm.run_to_completion().expect("pauses at first input");
        assert!(matches!(
            vm.status(),
            VmStatus::AwaitingInput {
                instruction_index: 0,
                ..
            }
        ));

        vm.submit_interactive_input("41").expect("accept int 41");
        vm.run_to_completion().expect("runs to second input");
        assert_eq!(vm.io().output_text(), "42");
        assert!(matches!(
            vm.status(),
            VmStatus::AwaitingInput {
                instruction_index: 3,
                ..
            }
        ));

        vm.submit_interactive_input("z").expect("accept char 'z'");
        vm.run_to_completion().expect("completes");
        // In IDTM's ring, 'z' + 1 == ' ' (space)!
        assert_eq!(vm.io().output_text(), "42 ");
        assert_eq!(vm.status(), &VmStatus::Halted);
    }
}
