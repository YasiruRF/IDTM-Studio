//! Dedicated 4-mode Tengwar & IDTM autocomplete engine (`idtm-complete`).

pub mod engine;
pub mod lexicon;

pub use engine::{
    CellDomainHint, CompletionEngine, CompletionItem, CompletionKind, CompletionResponse,
    CursorContext,
};
pub use lexicon::{ELVISH_PROSE_LEXICON, ProseWordEntry, transliterate_roman_skeleton};

#[cfg(test)]
mod tests {
    use idtm_core::{InstructionKind, parse_program};

    use super::*;

    #[test]
    fn slash_command_completes_to_pure_csur_tengwar() {
        let engine = CompletionEngine::default();
        let resp = engine.complete("/int+", 5, false);
        assert!(!resp.items.is_empty());
        let top = &resp.items[0];
        assert_eq!(top.kind, CompletionKind::Instruction);
        assert_eq!(top.replace_start, 0);
        assert_eq!(top.replace_end, 5);

        let parsed = parse_program(&top.insert_text);
        assert_eq!(parsed.instructions.len(), 1);
        assert_eq!(parsed.instructions[0].kind, InstructionKind::IncrementInt);
    }

    #[test]
    fn open_loop_prioritizes_right_curl_closure_and_tehta_attachment() {
        let engine = CompletionEngine::default();
        // Open loop followed by an unmarked Tinco (`U+E000`)
        let mut src = InstructionKind::LoopStart.sample_glyph();
        src.push('\u{E000}');

        let resp = engine.complete(&src, src.len(), false);
        assert_eq!(resp.context.open_loop_depth, 1);
        assert_eq!(resp.context.preceding_bare_tengwa, Some('\u{E000}'));
        assert!(!resp.items.is_empty());

        // Top suggestion attaches Right Curl (`ˁ`, U+E04A) to close the open loop!
        let top = &resp.items[0];
        assert_eq!(top.kind, CompletionKind::TehtaModifier);
        assert_eq!(top.insert_text, "\u{E04A}");

        let mut completed = src.clone();
        completed.push_str(&top.insert_text);
        let parsed = parse_program(&completed);
        assert!(!parsed.has_errors());
        assert_eq!(parsed.instructions[1].kind, InstructionKind::LoopEnd);
    }

    #[test]
    fn chord_syntax_composes_specific_tengwa_with_tehta() {
        let engine = CompletionEngine::default();
        let src = "parma:out";
        let resp = engine.complete(src, src.len(), false);
        assert!(!resp.items.is_empty());
        let top = &resp.items[0];
        let parsed = parse_program(&top.insert_text);
        assert_eq!(parsed.instructions.len(), 1);
        assert_eq!(parsed.instructions[0].base_tengwa, '\u{E001}'); // Parma
        assert_eq!(parsed.instructions[0].kind, InstructionKind::Output);
    }

    #[test]
    fn prose_disguise_preserves_exact_instruction_semantics() {
        let engine = CompletionEngine::default();
        let ops = [
            InstructionKind::IncrementChar,
            InstructionKind::Output,
            InstructionKind::IncrementDimension,
            InstructionKind::MoveForward,
            InstructionKind::IncrementInt,
        ];
        let disguised = engine.disguise_instructions_as_prose(&ops, "alcarin");
        let parsed = parse_program(&disguised);
        assert!(!parsed.has_errors());
        let decoded_kinds: Vec<_> = parsed.instructions.iter().map(|i| i.kind).collect();
        assert_eq!(decoded_kinds, ops);
    }
}
