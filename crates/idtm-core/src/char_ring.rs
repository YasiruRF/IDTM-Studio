use serde::{Deserialize, Serialize};

/// Exact 89 printable characters in IDTM's character cycling ring (indices 1..=89).
/// Index 0 is `(empty)`.
///
/// Verified verbatim against https://esolangs.org/wiki/IDTM:
/// `(empty)abcdefghijklmnopqrstuvwxyz(space)ABCDEFGHIJKLMNOPQRSTUVWXYZ.,!?()[]{}=+-*/\%"£$€^&_:;@'~#<>|¬`¦`
pub const CHAR_RING_PRINTABLE: [char; 89] = [
    // 1..=26: a-z
    'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o', 'p', 'q', 'r', 's',
    't', 'u', 'v', 'w', 'x', 'y', 'z',
    // 27: space
    ' ',
    // 28..=53: A-Z
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
    // 54..=89: punctuation and symbols
    '.', ',', '!', '?', '(', ')', '[', ']', '{', '}', '=', '+', '-', '*', '/', '\\', '%', '"',
    '£', '$', '€', '^', '&', '_', ':', ';', '@', '\'', '~', '#', '<', '>', '|', '¬', '`', '¦',
];

/// Total number of states in the IDTM character cycle, including `(empty)` at index 0.
pub const CHAR_RING_LEN: usize = CHAR_RING_PRINTABLE.len() + 1; // 90

/// Represents the character slot of an IDTM cell along the 90-state circular ring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum CellChar {
    #[default]
    Empty,
    /// 1-based ring index (`1..=89`) into `CHAR_RING_PRINTABLE` (`idx - 1`).
    Indexed(u8),
}

impl CellChar {
    /// Returns the 0-based ring index (`0` = `(empty)`, `1..=89` = printable character).
    #[inline]
    pub const fn ring_index(self) -> usize {
        match self {
            Self::Empty => 0,
            Self::Indexed(idx) => idx as usize,
        }
    }

    /// Constructs a `CellChar` from a ring index (`0..90`), wrapping modulo 90.
    #[inline]
    pub const fn from_ring_index(index: usize) -> Self {
        let rem = index % CHAR_RING_LEN;
        if rem == 0 {
            Self::Empty
        } else {
            Self::Indexed(rem as u8)
        }
    }

    /// Attempts to map a Unicode `char` into the IDTM character ring.
    /// Note that ASCII digits `'0'..='9'` are intentionally absent from the IDTM spec's character ring.
    pub fn from_char(ch: char) -> Option<Self> {
        CHAR_RING_PRINTABLE
            .iter()
            .position(|&c| c == ch)
            .map(|pos| Self::Indexed((pos + 1) as u8))
    }

    /// Returns the underlying `char` if non-empty.
    #[inline]
    pub const fn as_char(self) -> Option<char> {
        match self {
            Self::Empty => None,
            Self::Indexed(idx) => {
                let pos = (idx as usize).saturating_sub(1);
                if pos < CHAR_RING_PRINTABLE.len() {
                    Some(CHAR_RING_PRINTABLE[pos])
                } else {
                    None
                }
            }
        }
    }

    /// Returns `true` if the character value is `(empty)`.
    #[inline]
    pub const fn is_empty(self) -> bool {
        matches!(self, Self::Empty)
    }

    /// Advances one step forward along the IDTM character ring (`¦` wraps to `(empty)`).
    #[inline]
    pub const fn increment(self) -> Self {
        Self::from_ring_index(self.ring_index() + 1)
    }

    /// Steps one position backward along the IDTM character ring (`(empty)` wraps to `¦`).
    #[inline]
    pub const fn decrement(self) -> Self {
        let idx = self.ring_index();
        if idx == 0 {
            Self::Indexed(CHAR_RING_PRINTABLE.len() as u8)
        } else {
            Self::from_ring_index(idx - 1)
        }
    }

    /// Human-readable representation for the UI inspector (`"(empty)"`, `"(space)"`, or `"'x'"`).
    pub fn display_label(self) -> String {
        match self.as_char() {
            None => "(empty)".to_string(),
            Some(' ') => "' ' (space)".to_string(),
            Some(c) => format!("'{c}'"),
        }
    }
}
