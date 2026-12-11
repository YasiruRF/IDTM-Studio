use idtm_core::{InstructionKind, parse_program};
use serde::{Deserialize, Serialize};

/// Search mode supporting both literal UTF-8 Tengwar matching and carrier-agnostic instruction search.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FindQuery {
    /// Exact UTF-8 substring match (Tengwar glyphs or text).
    Literal(String),
    /// Matches every Tengwa cluster encoding `InstructionKind`, regardless of its base Tengwa prose carrier!
    ByInstruction(InstructionKind),
}

/// Byte range of a search hit in the document.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchMatch {
    pub byte_start: usize,
    pub byte_end: usize,
    pub line: usize,
    pub col: usize,
}

/// Finds all non-overlapping matches of `query` in `source`.
pub fn find_all(source: &str, query: &FindQuery) -> Vec<SearchMatch> {
    match query {
        FindQuery::Literal(needle) => {
            if needle.is_empty() {
                return Vec::new();
            }
            let mut matches = Vec::new();
            let mut offset = 0usize;
            while let Some(rel) = source[offset..].find(needle.as_str()) {
                let start = offset + rel;
                let end = start + needle.len();
                let (line, col) = line_col_at_byte(source, start);
                matches.push(SearchMatch {
                    byte_start: start,
                    byte_end: end,
                    line,
                    col,
                });
                offset = end;
            }
            matches
        }
        FindQuery::ByInstruction(target_kind) => {
            let parsed = parse_program(source);
            parsed
                .instructions
                .into_iter()
                .filter(|ins| ins.kind == *target_kind)
                .map(|ins| SearchMatch {
                    byte_start: ins.span.byte_start,
                    byte_end: ins.span.byte_end,
                    line: ins.span.line,
                    col: ins.span.col,
                })
                .collect()
        }
    }
}

/// Replaces all matches of `query` in `source`.
/// When replacing `FindQuery::ByInstruction` with a replacement tehta/instruction while preserving prose carriers,
/// callers can also use `replace_instruction_preserving_carriers`.
pub fn replace_all_literal(source: &str, query: &FindQuery, replacement: &str) -> (String, usize) {
    let matches = find_all(source, query);
    if matches.is_empty() {
        return (source.to_string(), 0);
    }
    let mut out = String::with_capacity(source.len());
    let mut last_end = 0usize;
    for m in &matches {
        out.push_str(&source[last_end..m.byte_start]);
        out.push_str(replacement);
        last_end = m.byte_end;
    }
    out.push_str(&source[last_end..]);
    (out, matches.len())
}

/// Replaces all occurrences of `from_kind` with `to_kind` while preserving every original base Tengwa prose carrier!
pub fn replace_instruction_preserving_carriers(
    source: &str,
    from_kind: InstructionKind,
    to_kind: InstructionKind,
) -> (String, usize) {
    let parsed = parse_program(source);
    let hits: Vec<_> = parsed
        .instructions
        .iter()
        .filter(|ins| ins.kind == from_kind)
        .collect();
    if hits.is_empty() {
        return (source.to_string(), 0);
    }
    let mut out = String::with_capacity(source.len());
    let mut last_end = 0usize;
    for ins in &hits {
        out.push_str(&source[last_end..ins.span.byte_start]);
        out.push_str(&to_kind.encode_on_carrier(ins.base_tengwa));
        last_end = ins.span.byte_end;
    }
    out.push_str(&source[last_end..]);
    (out, hits.len())
}

fn line_col_at_byte(source: &str, byte_offset: usize) -> (usize, usize) {
    let prefix = &source[..byte_offset.min(source.len())];
    let mut line = 1usize;
    let mut col = 1usize;
    for ch in prefix.chars() {
        if ch == '\n' {
            line += 1;
            col = 1;
        } else if ch != '\r' {
            col += 1;
        }
    }
    (line, col)
}
