use idtm_core::{
    InstructionKind, ParsedProgram, TehtaKind, decode_attached_marks, is_base_tengwa,
    is_combining_tehta_char, is_tengwar_punctuation_or_numeral, parse_program,
};
use serde::{Deserialize, Serialize};

/// Semantic kind of a single fixed-width visual cell on an editor line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VisualCellKind {
    /// Authentic Tengwar base letter + optional combining tehta(r).
    Tengwa {
        base: char,
        tehta: Option<TehtaKind>,
        instruction: InstructionKind,
        has_extra_marks: bool,
    },
    /// Combining tehta with no base carrier.
    OrphanTehta,
    /// Tengwar punctuation or numeral.
    TengwarPunctuation(char),
    /// Space or tab character.
    Whitespace(char),
    /// ASCII character (typically part of an active `/command` or `tinco:op` autocomplete chord).
    AsciiTrigger(char),
}

/// A single monospaced visual cell in the custom Tengwar Code Editor grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualCell {
    pub text: String,
    pub byte_start: usize,
    pub byte_end: usize,
    /// 0-based line index.
    pub line_idx: usize,
    /// 0-based visual cell column index.
    pub col_idx: usize,
    pub kind: VisualCellKind,
    /// Instruction slot index into `ParsedProgram::instructions` if applicable.
    pub instruction_index: Option<usize>,
}

/// Precomputed line layout of visual cells for crisp monospace rendering, cursor navigation, and hit-testing.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VisualLine {
    pub line_idx: usize,
    pub byte_start: usize,
    /// Byte offset of the end of line content (excluding `\r` / `\n`).
    pub content_byte_end: usize,
    /// Byte offset including trailing newline (`\n` or `\r\n`), if any.
    pub full_byte_end: usize,
    pub cells: Vec<VisualCell>,
}

impl VisualLine {
    /// Converts a UTF-8 byte offset within this line into a 0-based visual column (`0..=cells.len()`).
    pub fn byte_to_col(&self, byte_offset: usize) -> usize {
        if byte_offset <= self.byte_start {
            return 0;
        }
        for cell in &self.cells {
            if byte_offset <= cell.byte_start {
                return cell.col_idx;
            }
            if byte_offset < cell.byte_end {
                return cell.col_idx;
            }
        }
        self.cells.len()
    }

    /// Converts a 0-based visual column (`0..=cells.len()`) into a UTF-8 byte offset on this line.
    pub fn col_to_byte(&self, col: usize) -> usize {
        if col == 0 {
            return self.byte_start;
        }
        if let Some(cell) = self.cells.get(col) {
            cell.byte_start
        } else {
            self.content_byte_end
        }
    }
}

/// Complete visual grid derived from a source buffer and its `ParsedProgram`.
#[derive(Debug, Clone, Default)]
pub struct EditorVisualGrid {
    pub lines: Vec<VisualLine>,
    pub parsed: ParsedProgram,
}

impl EditorVisualGrid {
    pub fn build(source: &str) -> Self {
        let parsed = parse_program(source);

        // Map byte_start -> instruction_index for O(1) lookup while building visual cells
        let mut instr_by_byte = std::collections::HashMap::with_capacity(parsed.instructions.len());
        for ins in &parsed.instructions {
            instr_by_byte.insert(ins.span.byte_start, ins.index);
        }

        let mut lines = Vec::new();
        let mut line_start = 0usize;
        let mut line_idx = 0usize;
        let bytes = source.as_bytes();
        let mut pos = 0usize;

        while pos <= bytes.len() {
            let nl_pos = source[pos..].find('\n').map(|rel| pos + rel);
            let (content_end, full_end) = match nl_pos {
                Some(nl) => {
                    let c_end = if nl > line_start && bytes[nl - 1] == b'\r' {
                        nl - 1
                    } else {
                        nl
                    };
                    (c_end, nl + 1)
                }
                None => (bytes.len(), bytes.len()),
            };

            let slice = &source[line_start..content_end];
            let cells = segment_line_cells(slice, line_start, line_idx, &instr_by_byte);
            lines.push(VisualLine {
                line_idx,
                byte_start: line_start,
                content_byte_end: content_end,
                full_byte_end: full_end,
                cells,
            });

            if nl_pos.is_none() {
                break;
            }
            pos = full_end;
            line_start = full_end;
            line_idx += 1;
        }

        if lines.is_empty() {
            lines.push(VisualLine {
                line_idx: 0,
                byte_start: 0,
                content_byte_end: 0,
                full_byte_end: 0,
                cells: Vec::new(),
            });
        }

        Self { lines, parsed }
    }

    /// Maps any UTF-8 byte offset in the document to `(line_idx, visual_col_idx)` (both 0-based).
    pub fn byte_to_line_col(&self, byte_offset: usize) -> (usize, usize) {
        for (idx, line) in self.lines.iter().enumerate() {
            if byte_offset <= line.content_byte_end
                || (byte_offset < line.full_byte_end)
                || idx + 1 == self.lines.len()
            {
                return (idx, line.byte_to_col(byte_offset));
            }
        }
        (0, 0)
    }

    /// Maps `(line_idx, visual_col_idx)` (both 0-based) to a valid UTF-8 byte boundary.
    pub fn line_col_to_byte(&self, line_idx: usize, col_idx: usize) -> usize {
        if self.lines.is_empty() {
            return 0;
        }
        let clamped_line = line_idx.min(self.lines.len() - 1);
        self.lines[clamped_line].col_to_byte(col_idx)
    }
}

fn segment_line_cells(
    line_slice: &str,
    line_byte_offset: usize,
    line_idx: usize,
    instr_by_byte: &std::collections::HashMap<usize, usize>,
) -> Vec<VisualCell> {
    let mut cells = Vec::new();
    let mut chars = line_slice.char_indices().peekable();
    let mut col_idx = 0usize;

    while let Some((rel_start, ch)) = chars.next() {
        let abs_start = line_byte_offset + rel_start;

        if is_base_tengwa(ch) {
            let mut rel_end = rel_start + ch.len_utf8();
            let mut marks = Vec::new();
            while let Some(&(next_rel, next_ch)) = chars.peek() {
                if is_combining_tehta_char(next_ch) {
                    chars.next();
                    marks.push(next_ch);
                    rel_end = next_rel + next_ch.len_utf8();
                } else {
                    break;
                }
            }
            let abs_end = line_byte_offset + rel_end;
            let (tehta, extra) = decode_attached_marks(&marks);
            let instruction = tehta.map_or(InstructionKind::NoOp, TehtaKind::instruction);

            cells.push(VisualCell {
                text: line_slice[rel_start..rel_end].to_string(),
                byte_start: abs_start,
                byte_end: abs_end,
                line_idx,
                col_idx,
                kind: VisualCellKind::Tengwa {
                    base: ch,
                    tehta,
                    instruction,
                    has_extra_marks: !extra.is_empty() || (!marks.is_empty() && tehta.is_none()),
                },
                instruction_index: instr_by_byte.get(&abs_start).copied(),
            });
            col_idx += 1;
            continue;
        }

        if is_combining_tehta_char(ch) {
            let mut rel_end = rel_start + ch.len_utf8();
            while let Some(&(next_rel, next_ch)) = chars.peek() {
                if is_combining_tehta_char(next_ch) {
                    chars.next();
                    rel_end = next_rel + next_ch.len_utf8();
                } else {
                    break;
                }
            }
            cells.push(VisualCell {
                text: line_slice[rel_start..rel_end].to_string(),
                byte_start: abs_start,
                byte_end: line_byte_offset + rel_end,
                line_idx,
                col_idx,
                kind: VisualCellKind::OrphanTehta,
                instruction_index: None,
            });
            col_idx += 1;
            continue;
        }

        let rel_end = rel_start + ch.len_utf8();
        let abs_end = line_byte_offset + rel_end;
        let kind = if ch.is_whitespace() {
            VisualCellKind::Whitespace(ch)
        } else if is_tengwar_punctuation_or_numeral(ch) {
            VisualCellKind::TengwarPunctuation(ch)
        } else {
            VisualCellKind::AsciiTrigger(ch)
        };

        cells.push(VisualCell {
            text: line_slice[rel_start..rel_end].to_string(),
            byte_start: abs_start,
            byte_end: abs_end,
            line_idx,
            col_idx,
            kind,
            instruction_index: None,
        });
        col_idx += 1;
    }

    cells
}

/// Public re-export shim for `decode_attached_marks` inside `idtm_core::ucsur`.
pub trait DecodeMarksExt {}
