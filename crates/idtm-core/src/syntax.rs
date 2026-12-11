use serde::{Deserialize, Serialize};

use crate::instruction::InstructionKind;
use crate::ucsur::{
    TehtaKind, decode_attached_marks, is_base_tengwa, is_combining_tehta_char,
    is_tengwar_punctuation_or_numeral,
};

/// Source code location span tracking both UTF-8 byte offsets and 1-based visual line/column coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Span {
    pub byte_start: usize,
    pub byte_end: usize,
    /// 1-based line number.
    pub line: usize,
    /// 1-based visual cluster column number.
    pub col: usize,
}

impl Span {
    pub const fn contains_byte(self, byte_offset: usize) -> bool {
        byte_offset >= self.byte_start && byte_offset < self.byte_end
    }
}

/// Lossless concrete syntax token kind preserving original UTF-8 text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenKind {
    /// A base Tengwa letter or carrier together with zero or more combining marks.
    TengwaCluster {
        base: char,
        tehta: Option<TehtaKind>,
        extra_marks: Vec<char>,
        instruction: InstructionKind,
    },
    /// One or more combining tehtar appearing without a preceding base Tengwa carrier.
    OrphanTehta { tehta: Option<TehtaKind> },
    /// Tengwar punctuation (*pusta*, etc.) or numerals — semantically inert commentary.
    Punctuation(char),
    /// Whitespace (`' '`, `'\t'`, `'\r'`, `'\n'`).
    Whitespace,
    /// Non-Tengwar characters (e.g. accidental Latin text) flagged by static diagnostics.
    ForeignText,
}

/// A single lossless CST token.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Token {
    pub kind: TokenKind,
    pub raw: String,
    pub span: Span,
    /// Index into `ParsedProgram::instructions` if this token produced an executable/NOP slot.
    pub instruction_index: Option<usize>,
}

/// Severity level for static analysis diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DiagnosticSeverity {
    Info,
    Warning,
    Error,
}

/// Static diagnostic emitted by the IDTM lexer/parser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub code: String,
    pub message: String,
    pub span: Span,
}

/// Strategy used to resolve loop jumps (`ˀ` and `ˁ`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LoopMatchMode {
    /// Standard balanced depth matching supporting nested loops (`ˀ ... ˀ ... ˁ ... ˁ`).
    #[default]
    Balanced,
    /// Literal 2014 wiki wording ("next `ˁ`" / "most recent `ˀ`", non-nesting).
    FlatNearest,
}

/// A decoded instruction slot ready for execution in `idtm-vm`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecodedInstruction {
    pub index: usize,
    pub token_index: usize,
    pub base_tengwa: char,
    pub original_tehta: Option<TehtaKind>,
    pub kind: InstructionKind,
    pub span: Span,
    /// Target instruction index for `LoopStart` (index of matching `LoopEnd`) or `LoopEnd` (index of matching `LoopStart`).
    pub matching_loop_peer: Option<usize>,
}

/// Complete lossless parse result for an `.idtm` source document.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedProgram {
    pub tokens: Vec<Token>,
    pub instructions: Vec<DecodedInstruction>,
    pub diagnostics: Vec<Diagnostic>,
}

impl ParsedProgram {
    /// Reconstructs the exact UTF-8 source text from the lossless token stream.
    pub fn to_source_string(&self) -> String {
        let total_len: usize = self.tokens.iter().map(|t| t.raw.len()).sum();
        let mut out = String::with_capacity(total_len);
        for tok in &self.tokens {
            out.push_str(&tok.raw);
        }
        out
    }

    /// Returns `true` if there are any `DiagnosticSeverity::Error` diagnostics.
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == DiagnosticSeverity::Error)
    }

    /// Finds the token containing `byte_offset` (or immediately preceding the caret).
    pub fn token_at_byte(&self, byte_offset: usize) -> Option<&Token> {
        self.tokens
            .iter()
            .find(|t| t.span.contains_byte(byte_offset))
            .or_else(|| {
                if byte_offset == 0 {
                    return None;
                }
                self.tokens.iter().find(|t| {
                    t.span.byte_end == byte_offset && !matches!(t.kind, TokenKind::Whitespace)
                })
            })
    }
}

/// Parses an IDTM UTF-8 source buffer using balanced loop matching by default.
pub fn parse_program(source: &str) -> ParsedProgram {
    parse_program_with_mode(source, LoopMatchMode::Balanced)
}

/// Parses an IDTM UTF-8 source buffer with the specified `LoopMatchMode`.
pub fn parse_program_with_mode(source: &str, loop_mode: LoopMatchMode) -> ParsedProgram {
    let mut tokens = Vec::new();
    let mut instructions = Vec::new();
    let mut diagnostics = Vec::new();

    let mut chars = source.char_indices().peekable();
    let mut line = 1usize;
    let mut col = 1usize;

    while let Some((byte_start, ch)) = chars.next() {
        let token_line = line;
        let token_col = col;

        if ch.is_whitespace() {
            let mut byte_end = byte_start + ch.len_utf8();
            advance_line_col(ch, &mut line, &mut col);

            while let Some(&(next_idx, next_ch)) = chars.peek() {
                if next_ch.is_whitespace() {
                    chars.next();
                    byte_end = next_idx + next_ch.len_utf8();
                    advance_line_col(next_ch, &mut line, &mut col);
                } else {
                    break;
                }
            }

            tokens.push(Token {
                kind: TokenKind::Whitespace,
                raw: source[byte_start..byte_end].to_string(),
                span: Span {
                    byte_start,
                    byte_end,
                    line: token_line,
                    col: token_col,
                },
                instruction_index: None,
            });
            continue;
        }

        if is_base_tengwa(ch) {
            let mut byte_end = byte_start + ch.len_utf8();
            let mut marks = Vec::new();

            while let Some(&(next_idx, next_ch)) = chars.peek() {
                if is_combining_tehta_char(next_ch) {
                    chars.next();
                    marks.push(next_ch);
                    byte_end = next_idx + next_ch.len_utf8();
                } else {
                    break;
                }
            }

            col += 1;
            let span = Span {
                byte_start,
                byte_end,
                line: token_line,
                col: token_col,
            };

            let (tehta, extra_marks) = decode_attached_marks(&marks);
            let instruction_kind = tehta.map_or(InstructionKind::NoOp, TehtaKind::instruction);

            if !marks.is_empty() && tehta.is_none() {
                diagnostics.push(Diagnostic {
                    severity: DiagnosticSeverity::Warning,
                    code: "W002".to_string(),
                    message: format!(
                        "Unrecognized Tengwar modifier mark U+{:04X} attached to base tengwa; treated as NOP.",
                        marks[0] as u32
                    ),
                    span,
                });
            } else if !extra_marks.is_empty() {
                diagnostics.push(Diagnostic {
                    severity: DiagnosticSeverity::Warning,
                    code: "W002".to_string(),
                    message: format!(
                        "Multiple tehtar stacked on one base tengwa; decoded '{}' and ignored {} trailing mark(s).",
                        instruction_kind.title(),
                        extra_marks.len()
                    ),
                    span,
                });
            }

            let token_index = tokens.len();
            let instr_index = instructions.len();

            instructions.push(DecodedInstruction {
                index: instr_index,
                token_index,
                base_tengwa: ch,
                original_tehta: tehta,
                kind: instruction_kind,
                span,
                matching_loop_peer: None,
            });

            tokens.push(Token {
                kind: TokenKind::TengwaCluster {
                    base: ch,
                    tehta,
                    extra_marks,
                    instruction: instruction_kind,
                },
                raw: source[byte_start..byte_end].to_string(),
                span,
                instruction_index: Some(instr_index),
            });
            continue;
        }

        if is_combining_tehta_char(ch) {
            let mut byte_end = byte_start + ch.len_utf8();
            let mut marks = vec![ch];

            while let Some(&(next_idx, next_ch)) = chars.peek() {
                if is_combining_tehta_char(next_ch) {
                    chars.next();
                    marks.push(next_ch);
                    byte_end = next_idx + next_ch.len_utf8();
                } else {
                    break;
                }
            }

            col += 1;
            let span = Span {
                byte_start,
                byte_end,
                line: token_line,
                col: token_col,
            };
            let (tehta, _) = decode_attached_marks(&marks);
            diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Warning,
                code: "W001".to_string(),
                message: "Orphan combining tehta without a base tengwa or carrier (use Telco U+E02E to host standalone tehtar)."
                    .to_string(),
                span,
            });
            tokens.push(Token {
                kind: TokenKind::OrphanTehta { tehta },
                raw: source[byte_start..byte_end].to_string(),
                span,
                instruction_index: None,
            });
            continue;
        }

        if is_tengwar_punctuation_or_numeral(ch) {
            let byte_end = byte_start + ch.len_utf8();
            col += 1;
            tokens.push(Token {
                kind: TokenKind::Punctuation(ch),
                raw: source[byte_start..byte_end].to_string(),
                span: Span {
                    byte_start,
                    byte_end,
                    line: token_line,
                    col: token_col,
                },
                instruction_index: None,
            });
            continue;
        }

        // Foreign / non-Tengwar characters (e.g., accidental Latin letters)
        let mut byte_end = byte_start + ch.len_utf8();
        col += 1;
        while let Some(&(next_idx, next_ch)) = chars.peek() {
            if !next_ch.is_whitespace()
                && !is_base_tengwa(next_ch)
                && !is_combining_tehta_char(next_ch)
                && !is_tengwar_punctuation_or_numeral(next_ch)
            {
                chars.next();
                byte_end = next_idx + next_ch.len_utf8();
                col += 1;
            } else {
                break;
            }
        }
        let span = Span {
            byte_start,
            byte_end,
            line: token_line,
            col: token_col,
        };
        diagnostics.push(Diagnostic {
            severity: DiagnosticSeverity::Warning,
            code: "W003".to_string(),
            message: format!(
                "Non-Tengwar text {:?} found in source. IDTM source should use Tengwar characters (unmarked tengwar serve as comments).",
                &source[byte_start..byte_end]
            ),
            span,
        });
        tokens.push(Token {
            kind: TokenKind::ForeignText,
            raw: source[byte_start..byte_end].to_string(),
            span,
            instruction_index: None,
        });
    }

    resolve_loops(&mut instructions, &mut diagnostics, loop_mode);
    emit_entropy_loop_hints(&instructions, &mut diagnostics);

    ParsedProgram {
        tokens,
        instructions,
        diagnostics,
    }
}

fn advance_line_col(ch: char, line: &mut usize, col: &mut usize) {
    if ch == '\n' {
        *line += 1;
        *col = 1;
    } else if ch != '\r' {
        *col += 1;
    }
}

fn resolve_loops(
    instructions: &mut [DecodedInstruction],
    diagnostics: &mut Vec<Diagnostic>,
    mode: LoopMatchMode,
) {
    match mode {
        LoopMatchMode::Balanced => {
            let mut stack: Vec<usize> = Vec::new();
            for idx in 0..instructions.len() {
                match instructions[idx].kind {
                    InstructionKind::LoopStart => stack.push(idx),
                    InstructionKind::LoopEnd => {
                        if let Some(open_idx) = stack.pop() {
                            instructions[open_idx].matching_loop_peer = Some(idx);
                            instructions[idx].matching_loop_peer = Some(open_idx);
                        } else {
                            diagnostics.push(Diagnostic {
                                severity: DiagnosticSeverity::Error,
                                code: "E002".to_string(),
                                message: "Unmatched loop end 'ˁ' (Right Curl) with no preceding 'ˀ' (Left Curl)."
                                    .to_string(),
                                span: instructions[idx].span,
                            });
                        }
                    }
                    _ => {}
                }
            }
            for unclosed_idx in stack {
                diagnostics.push(Diagnostic {
                    severity: DiagnosticSeverity::Error,
                    code: "E001".to_string(),
                    message:
                        "Unclosed loop start 'ˀ' (Left Curl) missing matching 'ˁ' (Right Curl)."
                            .to_string(),
                    span: instructions[unclosed_idx].span,
                });
            }
        }
        LoopMatchMode::FlatNearest => {
            for idx in 0..instructions.len() {
                match instructions[idx].kind {
                    InstructionKind::LoopStart => {
                        let next_end = instructions[idx + 1..]
                            .iter()
                            .find(|ins| ins.kind == InstructionKind::LoopEnd)
                            .map(|ins| ins.index);
                        if let Some(end_idx) = next_end {
                            instructions[idx].matching_loop_peer = Some(end_idx);
                        } else {
                            diagnostics.push(Diagnostic {
                                severity: DiagnosticSeverity::Error,
                                code: "E001".to_string(),
                                message: "Loop start 'ˀ' has no subsequent 'ˁ' instruction."
                                    .to_string(),
                                span: instructions[idx].span,
                            });
                        }
                    }
                    InstructionKind::LoopEnd => {
                        let prev_start = instructions[..idx]
                            .iter()
                            .rev()
                            .find(|ins| ins.kind == InstructionKind::LoopStart)
                            .map(|ins| ins.index);
                        if let Some(start_idx) = prev_start {
                            instructions[idx].matching_loop_peer = Some(start_idx);
                        } else {
                            diagnostics.push(Diagnostic {
                                severity: DiagnosticSeverity::Error,
                                code: "E002".to_string(),
                                message: "Loop end 'ˁ' has no preceding 'ˀ' instruction."
                                    .to_string(),
                                span: instructions[idx].span,
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

fn emit_entropy_loop_hints(instructions: &[DecodedInstruction], diagnostics: &mut Vec<Diagnostic>) {
    let mut depth = 0usize;
    let mut mutable_in_current_outer_loop = 0usize;
    let mut outer_loop_span = None;

    for ins in instructions {
        match ins.kind {
            InstructionKind::LoopStart => {
                if depth == 0 {
                    outer_loop_span = Some(ins.span);
                    mutable_in_current_outer_loop = 0;
                }
                depth += 1;
            }
            InstructionKind::LoopEnd => {
                if depth == 1 {
                    if mutable_in_current_outer_loop > 0
                        && let Some(span) = outer_loop_span
                    {
                        diagnostics.push(Diagnostic {
                            severity: DiagnosticSeverity::Info,
                            code: "I001".to_string(),
                            message: format!(
                                "Loop contains {mutable_in_current_outer_loop} entropy-mutable instruction(s); repeated iterations will undergo IDTM Meltdown."
                            ),
                            span,
                        });
                    }
                    outer_loop_span = None;
                }
                depth = depth.saturating_sub(1);
            }
            kind if depth > 0 && kind.is_entropy_mutable() => {
                mutable_in_current_outer_loop += 1;
            }
            _ => {}
        }
    }
}
