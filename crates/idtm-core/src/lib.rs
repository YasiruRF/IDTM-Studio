//! Core CSUR/UCSUR Tengwar registry, character ring, instruction metadata, and lossless parser for IDTM.

pub mod char_ring;
pub mod instruction;
pub mod syntax;
pub mod ucsur;

pub use char_ring::{CHAR_RING_LEN, CHAR_RING_PRINTABLE, CellChar};
pub use instruction::{InstructionCategory, InstructionKind};
pub use syntax::{
    DecodedInstruction, Diagnostic, DiagnosticSeverity, LoopMatchMode, ParsedProgram, Span, Token,
    TokenKind, parse_program, parse_program_with_mode,
};
pub use ucsur::{
    LONG_CARRIER, SHORT_CARRIER, TENGWAR_LETTERS, TehtaKind, TehtaPlacement, TengwaInfo,
    TengwaSeries, decode_attached_marks, is_base_tengwa, is_combining_tehta_char,
    is_tengwar_punctuation_or_numeral, lookup_tengwa,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_ring_matches_exact_idtm_spec() {
        assert_eq!(CHAR_RING_LEN, 90);
        // Index 0 is empty
        let c0 = CellChar::Empty;
        assert!(c0.is_empty());

        // Increment from empty -> 'a'
        let c1 = c0.increment();
        assert_eq!(c1.as_char(), Some('a'));

        // 26 increments from empty -> 'z', 27 -> ' ', 28 -> 'A'
        let mut cur = CellChar::Empty;
        for _ in 0..26 {
            cur = cur.increment();
        }
        assert_eq!(cur.as_char(), Some('z'));
        cur = cur.increment();
        assert_eq!(cur.as_char(), Some(' '));
        cur = cur.increment();
        assert_eq!(cur.as_char(), Some('A'));

        // Wrap-around at end ('¦' <-> Empty)
        let last = CellChar::Empty.decrement();
        assert_eq!(last.as_char(), Some('¦'));
        assert_eq!(last.increment(), CellChar::Empty);

        // ASCII digits 0..9 are absent from the character ring
        for digit in '0'..='9' {
            assert_eq!(CellChar::from_char(digit), None);
        }
    }

    #[test]
    fn all_13_instructions_roundtrip_on_any_base_tengwa() {
        for tengwa in TENGWAR_LETTERS {
            for kind in InstructionKind::ALL {
                let encoded = kind.encode_on_carrier(tengwa.codepoint);
                let parsed = parse_program(&encoded);
                match kind {
                    InstructionKind::LoopStart => {
                        assert!(parsed.diagnostics.iter().any(|d| d.code == "E001"));
                    }
                    InstructionKind::LoopEnd => {
                        assert!(parsed.diagnostics.iter().any(|d| d.code == "E002"));
                    }
                    _ => {
                        assert!(
                            !parsed.has_errors(),
                            "unexpected error for {:?} on {}: {:?}",
                            kind,
                            tengwa.name,
                            parsed.diagnostics
                        );
                    }
                }
                assert_eq!(parsed.instructions.len(), 1);
                assert_eq!(parsed.instructions[0].kind, kind);
                assert_eq!(parsed.instructions[0].base_tengwa, tengwa.codepoint);
                assert_eq!(parsed.to_source_string(), encoded);
            }
        }
    }

    #[test]
    fn entropy_immutability_invariants_hold() {
        assert_eq!(InstructionKind::MUTABLE_POOL.len(), 10);
        assert!(!InstructionKind::NoOp.is_entropy_mutable());
        assert!(!InstructionKind::LoopStart.is_entropy_mutable());
        assert!(!InstructionKind::LoopEnd.is_entropy_mutable());
        for kind in InstructionKind::MUTABLE_POOL {
            assert!(kind.is_entropy_mutable());
        }
    }

    #[test]
    fn balanced_nested_loops_and_diagnostics() {
        let mut src = String::new();
        src.push_str(&InstructionKind::LoopStart.encode_on_carrier('\u{E000}')); // 0
        src.push_str(&InstructionKind::IncrementInt.encode_on_carrier('\u{E001}')); // 1
        src.push_str(&InstructionKind::LoopStart.encode_on_carrier('\u{E002}')); // 2
        src.push_str(&InstructionKind::MoveForward.encode_on_carrier('\u{E003}')); // 3
        src.push_str(&InstructionKind::LoopEnd.encode_on_carrier('\u{E004}')); // 4
        src.push_str(&InstructionKind::LoopEnd.encode_on_carrier('\u{E005}')); // 5

        let parsed = parse_program(&src);
        assert!(!parsed.has_errors());
        assert_eq!(parsed.instructions[0].matching_loop_peer, Some(5));
        assert_eq!(parsed.instructions[5].matching_loop_peer, Some(0));
        assert_eq!(parsed.instructions[2].matching_loop_peer, Some(4));
        assert_eq!(parsed.instructions[4].matching_loop_peer, Some(2));

        // Unmatched loop start triggers E001
        let bad = InstructionKind::LoopStart.sample_glyph();
        let bad_parsed = parse_program(&bad);
        assert!(bad_parsed.has_errors());
        assert!(bad_parsed.diagnostics.iter().any(|d| d.code == "E001"));
    }

    #[test]
    fn freetengwar_single_codepoint_double_curl_aliases_decode_cleanly() {
        let legacy = "\u{E000}\u{E04F}\u{E001}\u{E04E}";
        let parsed = parse_program(legacy);
        assert!(!parsed.has_errors());
        assert_eq!(parsed.instructions.len(), 2);
        assert_eq!(parsed.instructions[0].kind, InstructionKind::Output);
        assert_eq!(parsed.instructions[1].kind, InstructionKind::Input);
    }
}
