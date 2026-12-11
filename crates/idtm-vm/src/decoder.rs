use idtm_core::{InstructionKind, ParsedProgram, Span};
use serde::{Deserialize, Serialize};

/// A live runtime instruction slot inside `idtm-vm`.
///
/// Tracks both the immutable original instruction from source code and the potentially
/// entropy-mutated `current_kind` in runtime memory, so the IDE Visualiser can display
/// live "Meltdown" diffs without altering the user's source buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeInstruction {
    pub index: usize,
    pub token_index: usize,
    pub base_tengwa: char,
    pub original_kind: InstructionKind,
    pub current_kind: InstructionKind,
    pub mutation_count: u64,
    pub span: Span,
    pub matching_loop_peer: Option<usize>,
}

impl RuntimeInstruction {
    /// Renders the live Tengwar glyph reflecting any runtime Entropy mutation on the original base tengwa.
    pub fn live_glyph(&self) -> String {
        self.current_kind.encode_on_carrier(self.base_tengwa)
    }

    /// Renders the original unmutated Tengwar glyph from source code.
    pub fn original_glyph(&self) -> String {
        self.original_kind.encode_on_carrier(self.base_tengwa)
    }

    pub fn is_mutated(&self) -> bool {
        self.current_kind != self.original_kind
    }
}

/// Stage 2 of the IDTM Interpreter pipeline: decodes a `ParsedProgram` into a mutable runtime buffer.
pub fn decode_program(parsed: &ParsedProgram) -> Vec<RuntimeInstruction> {
    parsed
        .instructions
        .iter()
        .map(|ins| RuntimeInstruction {
            index: ins.index,
            token_index: ins.token_index,
            base_tengwa: ins.base_tengwa,
            original_kind: ins.kind,
            current_kind: ins.kind,
            mutation_count: 0,
            span: ins.span,
            matching_loop_peer: ins.matching_loop_peer,
        })
        .collect()
}
