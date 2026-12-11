//! Grapheme-cluster-aware UTF-8 rope buffer, visual cell layout, undo/redo, and search for IDTM Studio.

pub mod buffer;
pub mod grid;
pub mod search;

pub use buffer::EditorDocument;
pub use grid::{EditorVisualGrid, VisualCell, VisualCellKind, VisualLine};
pub use search::{
    FindQuery, SearchMatch, find_all, replace_all_literal, replace_instruction_preserving_carriers,
};

#[cfg(test)]
mod tests {
    use idtm_core::{InstructionKind, TehtaKind};

    use super::*;

    #[test]
    fn cluster_navigation_never_splits_tengwa_and_double_curl_ligature() {
        let mut doc = EditorDocument::default();
        // Insert Output (`U+E02E U+E04C U+E04C` = 9 UTF-8 bytes, 1 visual cell!)
        doc.insert_instruction(InstructionKind::Output);
        assert_eq!(doc.text().len(), 9);
        assert_eq!(doc.cursor_line_col_1based(), (1, 2));

        // Single left-arrow jumps cleanly across the entire 9-byte cluster back to col 1
        doc.move_left(false);
        assert_eq!(doc.cursor_byte(), 0);
        assert_eq!(doc.cursor_line_col_1based(), (1, 1));

        // Single right-arrow jumps back to byte 9 (col 2)
        doc.move_right(false);
        assert_eq!(doc.cursor_byte(), 9);
    }

    #[test]
    fn palette_tehta_modifies_preceding_tengwa_and_alt_backspace_peels_tehta() {
        let mut doc = EditorDocument::default();
        doc.insert_base_tengwa('\u{E000}'); // Tinco (NOP)
        assert_eq!(
            doc.grid().parsed.instructions[0].kind,
            InstructionKind::NoOp
        );

        // Apply TwoDotsAbove (`..` -> IncrementInt) directly onto preceding Tinco
        doc.apply_or_insert_tehta(Some(TehtaKind::TwoDotsAbove));
        assert_eq!(doc.grid().parsed.instructions.len(), 1);
        assert_eq!(doc.grid().parsed.instructions[0].base_tengwa, '\u{E000}');
        assert_eq!(
            doc.grid().parsed.instructions[0].kind,
            InstructionKind::IncrementInt
        );

        // Peel tehta only -> leaves bare Tinco intact!
        doc.backspace(true);
        assert_eq!(doc.text(), "\u{E000}");

        // Undo restores Tinco + TwoDotsAbove!
        assert!(doc.undo());
        assert_eq!(
            doc.grid().parsed.instructions[0].kind,
            InstructionKind::IncrementInt
        );
    }

    #[test]
    fn autocomplete_slash_trigger_splices_tengwar_and_positions_loop_caret() {
        let mut doc = EditorDocument::default();
        doc.insert_text("/loop-pair");
        assert!(doc.is_completion_visible());
        assert!(doc.accept_selected_completion());

        // Must contain LoopStart + LoopEnd (2 instructions) with caret positioned right between them!
        assert_eq!(doc.grid().parsed.instructions.len(), 2);
        assert_eq!(
            doc.grid().parsed.instructions[0].kind,
            InstructionKind::LoopStart
        );
        assert_eq!(
            doc.grid().parsed.instructions[1].kind,
            InstructionKind::LoopEnd
        );
        assert_eq!(doc.cursor_line_col_1based(), (1, 2));
    }

    #[test]
    fn instruction_aware_search_and_carrier_preserving_replace() {
        let mut doc = EditorDocument::default();
        doc.insert_text(&format!(
            "{}{}",
            InstructionKind::IncrementInt.encode_on_carrier('\u{E000}'), // Tinco + INT+
            InstructionKind::IncrementInt.encode_on_carrier('\u{E001}'), // Parma + INT+
        ));
        let hits = doc.find_matches(&FindQuery::ByInstruction(InstructionKind::IncrementInt));
        assert_eq!(hits.len(), 2);

        let (replaced, count) = replace_instruction_preserving_carriers(
            doc.text(),
            InstructionKind::IncrementInt,
            InstructionKind::DecrementInt,
        );
        assert_eq!(count, 2);
        doc.set_content(replaced, None);
        assert_eq!(doc.grid().parsed.instructions[0].base_tengwa, '\u{E000}');
        assert_eq!(doc.grid().parsed.instructions[1].base_tengwa, '\u{E001}');
        assert_eq!(
            doc.grid().parsed.instructions[0].kind,
            InstructionKind::DecrementInt
        );
    }
}
