use idtm_complete::CompletionEngine;
use idtm_core::InstructionKind;

/// A verified IDTM example program bundled directly into IDTM Studio.
#[derive(Debug, Clone)]
pub struct VerifiedExample {
    pub slug: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub expected_behavior: &'static str,
    pub source: String,
}

/// Builds all verified IDTM example programs using authentic CSUR Tengwar prose carriers.
pub fn verified_examples() -> Vec<VerifiedExample> {
    let composer = CompletionEngine::default();

    // Example 1: Straight-line (entropy-immune!) greeting outputting "Hi!"
    // Character ring indices:
    // - 'H' = index 28 ('A') + 7 = 35 increments from (empty)
    // - 'i' = index 9 ('a'=1 .. 'i'=9) = 9 increments from (empty)
    // - '!' = index 56 ('.'=54, ','=55, '!'=56) => 90 - 56 = 34 decrements from (empty)
    let mut hi_ops = Vec::new();
    // Prologue comment in unmarked Tengwar ("elen sila")
    for _ in 0..5 {
        hi_ops.push(InstructionKind::NoOp);
    }
    hi_ops.extend(std::iter::repeat_n(InstructionKind::IncrementChar, 35));
    hi_ops.push(InstructionKind::Output);
    hi_ops.push(InstructionKind::MoveForward);
    hi_ops.extend(std::iter::repeat_n(InstructionKind::IncrementChar, 9));
    hi_ops.push(InstructionKind::Output);
    hi_ops.push(InstructionKind::MoveForward);
    hi_ops.extend(std::iter::repeat_n(InstructionKind::DecrementChar, 34));
    hi_ops.push(InstructionKind::Output);
    let hi_source = format_multiline_tengwar(
        &composer.disguise_instructions_as_prose(&hi_ops, "elensilalumennomentielvo"),
        12,
    );

    // Example 2: 3D Infinite Tensor Axis Navigation
    // Writes 'X' (index 28 + 23 = 51) at origin, steps into dim 1 [d1:1] and writes int 7,
    // steps into dim 2 [d1:1, d2:1] and writes int 3, then returns to origin [all 0] and outputs 'X'!
    let mut tensor_ops = Vec::new();
    tensor_ops.extend(std::iter::repeat_n(InstructionKind::IncrementChar, 51)); // 'X' at origin
    tensor_ops.push(InstructionKind::Output); // 'X'
    tensor_ops.push(InstructionKind::IncrementDimension); // active dim = 1
    tensor_ops.push(InstructionKind::MoveForward); // [d1:1]
    tensor_ops.extend(std::iter::repeat_n(InstructionKind::IncrementInt, 7)); // int 7
    tensor_ops.push(InstructionKind::Output); // "7"
    tensor_ops.push(InstructionKind::IncrementDimension); // active dim = 2
    tensor_ops.push(InstructionKind::MoveForward); // [d1:1, d2:1]
    tensor_ops.extend(std::iter::repeat_n(InstructionKind::IncrementInt, 3)); // int 3
    tensor_ops.push(InstructionKind::Output); // "3"
    tensor_ops.push(InstructionKind::MoveBackward); // [d1:1, d2:0]
    tensor_ops.push(InstructionKind::DecrementDimension); // active dim = 1
    tensor_ops.push(InstructionKind::MoveBackward); // back at true tensor origin [all 0]!
    tensor_ops.push(InstructionKind::Output); // "X"
    let tensor_source = format_multiline_tengwar(
        &composer.disguise_instructions_as_prose(&tensor_ops, "alcarintengwarvalimar"),
        11,
    );

    // Example 3: Dual-Type Cell Wiping Demonstration
    let wipe_ops = [
        InstructionKind::IncrementInt,
        InstructionKind::IncrementInt,
        InstructionKind::IncrementInt,
        InstructionKind::IncrementInt,
        InstructionKind::Output,        // outputs "4"
        InstructionKind::IncrementChar, // wipes int 4 -> 0, sets char 'a'
        InstructionKind::IncrementChar, // 'b'
        InstructionKind::Output,        // outputs "b"
        InstructionKind::IncrementInt,  // wipes char 'b' -> (empty), increments int 0 -> 1
        InstructionKind::Output,        // outputs "1"
    ];
    let wipe_source = composer.disguise_instructions_as_prose(&wipe_ops, "calacirya");

    // Example 4: Interactive Input & Arithmetic Echo (`ԑ` and `з`)
    let echo_ops = [
        InstructionKind::NoOp,
        InstructionKind::NoOp,
        InstructionKind::Input, // prompt #1 (char or int)
        InstructionKind::Output,
        InstructionKind::MoveForward,
        InstructionKind::Input, // prompt #2 (try entering an int; program adds +1!)
        InstructionKind::IncrementInt,
        InstructionKind::Output,
    ];
    let echo_source = composer.disguise_instructions_as_prose(&echo_ops, "namarie");

    // Example 5: Runtime Entropy ("Meltdown") Loop Showcase
    // Initializes cell to int 5, then enters a `ˀ … ˁ` loop containing output + decrement + prose NOPs.
    // Under Frozen entropy, outputs "54321" and halts cleanly.
    // Under Live/Seeded entropy, watch the loop body mutate after each pass while `ˀ`, `ˁ`, and NOPs stay immune!
    let meltdown_ops = [
        InstructionKind::IncrementInt,
        InstructionKind::IncrementInt,
        InstructionKind::IncrementInt,
        InstructionKind::IncrementInt,
        InstructionKind::IncrementInt,
        InstructionKind::LoopStart,
        InstructionKind::NoOp,
        InstructionKind::Output,
        InstructionKind::DecrementInt,
        InstructionKind::NoOp,
        InstructionKind::LoopEnd,
    ];
    let meltdown_source = composer.disguise_instructions_as_prose(&meltdown_ops, "mithrandir");

    vec![
        VerifiedExample {
            slug: "01_star_greeting.idtm",
            title: "01 · Star Greeting (\"Hi!\")",
            subtitle: "Linear entropy-immune character ring synthesis disguised as Quenya prose",
            expected_behavior: "Outputs \"Hi!\" deterministically across all entropy seeds.",
            source: hi_source,
        },
        VerifiedExample {
            slug: "02_dimensional_tensor.idtm",
            title: "02 · 3D Tensor Axis Hop",
            subtitle: "Navigates across dimensions d0, d1, and d2 and returns to tensor origin",
            expected_behavior: "Outputs \"X73X\", proving shared multi-dimensional origin persistence.",
            source: tensor_source,
        },
        VerifiedExample {
            slug: "03_type_wiping.idtm",
            title: "03 · Dual-Type Cell Wiping",
            subtitle: "Demonstrates mutual exclusion between int and char slots in a single cell",
            expected_behavior: "Outputs \"4b1\" (char op wipes int 4→0; subsequent int op wipes 'b'→empty).",
            source: wipe_source,
        },
        VerifiedExample {
            slug: "04_interactive_io.idtm",
            title: "04 · Interactive Input & +1",
            subtitle: "Prompts twice via ԑ (Doubled Right Curl), echoing input #1 and incrementing input #2",
            expected_behavior: "Pauses for two inputs in the console and outputs echo + incremented integer.",
            source: echo_source,
        },
        VerifiedExample {
            slug: "05_entropy_meltdown.idtm",
            title: "05 · Loop Entropy Meltdown",
            subtitle: "Demonstrates post-instruction code decay inside ˀ … ˁ loops",
            expected_behavior: "Outputs \"54321\" when Frozen; undergoes live tehta meltdown under Random/Seeded entropy!",
            source: meltdown_source,
        },
    ]
}

fn format_multiline_tengwar(raw: &str, clusters_per_line: usize) -> String {
    let parsed = idtm_core::parse_program(raw);
    let mut out = String::new();
    for (idx, tok) in parsed.tokens.iter().enumerate() {
        if idx > 0 {
            if idx % clusters_per_line == 0 {
                out.push('\n');
            } else if idx % 4 == 0 {
                out.push(' ');
            }
        }
        out.push_str(&tok.raw);
    }
    out
}

#[cfg(test)]
mod tests {
    use idtm_vm::{EntropyMode, VirtualMachine, VmConfig};

    use super::*;

    #[test]
    fn all_bundled_examples_parse_without_errors_and_verify_against_vm() {
        let examples = verified_examples();
        assert_eq!(examples.len(), 5);

        // Verify Example 1 ("Hi!")
        let mut vm1 = VirtualMachine::from_source(&examples[0].source, VmConfig::default())
            .expect("example 1 valid");
        vm1.run_to_completion().expect("example 1 runs");
        assert_eq!(vm1.io().output_text(), "Hi!");

        // Verify Example 2 ("X73X")
        let mut vm2 = VirtualMachine::from_source(&examples[1].source, VmConfig::default())
            .expect("example 2 valid");
        vm2.run_to_completion().expect("example 2 runs");
        assert_eq!(vm2.io().output_text(), "X73X");

        // Verify Example 3 ("4b1")
        let mut vm3 = VirtualMachine::from_source(&examples[2].source, VmConfig::default())
            .expect("example 3 valid");
        vm3.run_to_completion().expect("example 3 runs");
        assert_eq!(vm3.io().output_text(), "4b1");

        // Verify Example 5 under Frozen ("54321")
        let mut vm5 = VirtualMachine::from_source(
            &examples[4].source,
            VmConfig {
                entropy_mode: EntropyMode::Frozen,
                ..VmConfig::default()
            },
        )
        .expect("example 5 valid");
        vm5.run_to_completion().expect("example 5 runs");
        assert_eq!(vm5.io().output_text(), "54321");

        // Materialize verified .idtm example files & idtm.toml into workspace examples/ directory
        let workspace_examples_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .map(|root| root.join("examples"));
        if let Some(dir) = workspace_examples_dir {
            std::fs::create_dir_all(&dir).expect("create examples dir");
            for ex in &examples {
                let target = dir.join(ex.slug);
                std::fs::write(&target, ex.source.as_bytes()).expect("write .idtm example");
            }
            let manifest = "name = \"idtm-verified-examples\"\nentry = \"01_star_greeting.idtm\"\nmax_steps = 250000\n";
            std::fs::write(dir.join("idtm.toml"), manifest.as_bytes()).expect("write idtm.toml");
        }
    }
}
