use std::collections::VecDeque;

use idtm_core::CellChar;
use serde::{Deserialize, Serialize};

use crate::memory::Cell;

/// Parsed user input token consumed by `ԑ` (Doubled Right Curl).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputValue {
    Int(i128),
    Char(CellChar),
}

impl InputValue {
    /// Parses user input according to IDTM's dual-type model:
    /// - If trimmed input (or leading token) is a valid signed integer (`"42"`, `"-7"`, `"0"`), parses as `Int`
    ///   (note: digits `'0'..='9'` do not exist in IDTM's 90-state character ring!).
    /// - Otherwise, takes the first character and maps it into IDTM's 90-state character ring.
    pub fn parse_prompt_entry(raw: &str) -> Result<Self, InputParseError> {
        if raw.is_empty() {
            // Empty submission sets the cell to `(empty)` / `0`
            return Ok(Self::Char(CellChar::Empty));
        }

        let trimmed = raw.trim();
        if !trimmed.is_empty()
            && let Ok(number) = trimmed.parse::<i128>()
        {
            return Ok(Self::Int(number));
        }

        let first_char = raw.chars().next().ok_or(InputParseError::Empty)?;
        if let Some(ring_char) = CellChar::from_char(first_char) {
            Ok(Self::Char(ring_char))
        } else if first_char.is_ascii_digit() {
            // Leading digit followed by other text: extract leading integer
            let digits_end = raw
                .char_indices()
                .take_while(|(_, c)| c.is_ascii_digit())
                .map(|(i, c)| i + c.len_utf8())
                .last()
                .unwrap_or(1);
            let value = raw[..digits_end]
                .parse::<i128>()
                .map_err(|_| InputParseError::IntegerOverflow)?;
            Ok(Self::Int(value))
        } else {
            Err(InputParseError::UnsupportedCharacter(first_char))
        }
    }

    pub fn apply_to_cell(self, cell: &mut Cell) {
        cell.clear();
        match self {
            Self::Int(n) => cell.set_int(n),
            Self::Char(c) => cell.set_char(c),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
pub enum InputParseError {
    #[error("no input value provided")]
    Empty,
    #[error("integer input exceeds 128-bit signed range")]
    IntegerOverflow,
    #[error("character {0:?} (U+{code:04X}) is outside IDTM's 89-character ring", code = *.0 as u32)]
    UnsupportedCharacter(char),
}

/// Manages queued inputs and captured output events for an IDTM execution session.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IoBus {
    input_queue: VecDeque<InputValue>,
    output_buffer: String,
    output_events: Vec<String>,
}

impl IoBus {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        self.input_queue.clear();
        self.output_buffer.clear();
        self.output_events.clear();
    }

    pub fn push_input(&mut self, val: InputValue) {
        self.input_queue.push_back(val);
    }

    pub fn push_raw_input(&mut self, raw: &str) -> Result<InputValue, InputParseError> {
        let parsed = InputValue::parse_prompt_entry(raw)?;
        self.input_queue.push_back(parsed);
        Ok(parsed)
    }

    pub fn pop_input(&mut self) -> Option<InputValue> {
        self.input_queue.pop_front()
    }

    pub fn pending_inputs(&self) -> usize {
        self.input_queue.len()
    }

    pub fn write_cell_output(&mut self, cell: &Cell) -> String {
        let piece = cell.format_output();
        self.output_buffer.push_str(&piece);
        self.output_events.push(piece.clone());
        piece
    }

    pub fn output_text(&self) -> &str {
        &self.output_buffer
    }

    pub fn output_events(&self) -> &[String] {
        &self.output_events
    }
}
