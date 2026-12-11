use serde::{Deserialize, Serialize};

use crate::ucsur::{SHORT_CARRIER, TehtaKind};

/// Semantic category for grouping instructions in the Symbol Palette, Syntax Highlighter, and Inspector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InstructionCategory {
    Commentary,
    PointerMotion,
    DimensionalShift,
    CharacterOp,
    IntegerOp,
    ControlFlow,
    InputOutput,
}

impl InstructionCategory {
    pub const ALL: [Self; 7] = [
        Self::PointerMotion,
        Self::DimensionalShift,
        Self::IntegerOp,
        Self::CharacterOp,
        Self::ControlFlow,
        Self::InputOutput,
        Self::Commentary,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Commentary => "Commentary & Prose Disguise",
            Self::PointerMotion => "Pointer Motion",
            Self::DimensionalShift => "Dimensional Addressing",
            Self::CharacterOp => "Character Operations",
            Self::IntegerOp => "Integer Operations",
            Self::ControlFlow => "Loop Control Flow",
            Self::InputOutput => "Input & Output",
        }
    }
}

/// The 13 verified syntactic instruction forms of IDTM (12 active tehtar + 1 unmarked NOP).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InstructionKind {
    /// Unmarked base tengwa (no tehta): NOP / comment / prose disguise. Immune to entropy.
    NoOp,
    /// `..` (under): Move pointer one cell forward in the active dimension.
    MoveForward,
    /// `_` (under): Move pointer one cell backward in the active dimension.
    MoveBackward,
    /// `^` (above): Increment active dimension index.
    IncrementDimension,
    /// `...` (above): Decrement active dimension index.
    DecrementDimension,
    /// `.` (above): Set int to 0, then increment char value along the 90-state ring.
    IncrementChar,
    /// `/` (above): Set int to 0, then decrement char value along the 90-state ring.
    DecrementChar,
    /// `..` (above): Set char to (empty), then increment int value by 1.
    IncrementInt,
    /// `//` (above): Set char to (empty), then decrement int value by 1.
    DecrementInt,
    /// `ˀ` (above): Begin loop. If char == (empty) && int == 0, skip past matching `ˁ`. Immune to entropy.
    LoopStart,
    /// `ˁ` (above): End loop. Jump back to matching `ˀ`. Immune to entropy.
    LoopEnd,
    /// `з` (above): Output int if char is (empty), else output char.
    Output,
    /// `ԑ` (above): Empty cell, prompt for input, store first char or int given.
    Input,
}

impl InstructionKind {
    /// All 13 IDTM instruction forms.
    pub const ALL: [Self; 13] = [
        Self::NoOp,
        Self::MoveForward,
        Self::MoveBackward,
        Self::IncrementDimension,
        Self::DecrementDimension,
        Self::IncrementChar,
        Self::DecrementChar,
        Self::IncrementInt,
        Self::DecrementInt,
        Self::LoopStart,
        Self::LoopEnd,
        Self::Output,
        Self::Input,
    ];

    /// The exact 10 instructions eligible for post-execution Entropy mutation.
    /// `NoOp`, `LoopStart` (`ˀ`), and `LoopEnd` (`ˁ`) are strictly excluded per specification.
    pub const MUTABLE_POOL: [Self; 10] = [
        Self::MoveForward,
        Self::MoveBackward,
        Self::IncrementDimension,
        Self::DecrementDimension,
        Self::IncrementChar,
        Self::DecrementChar,
        Self::IncrementInt,
        Self::DecrementInt,
        Self::Output,
        Self::Input,
    ];

    /// Returns `true` if this instruction mutates after execution (and can be mutated into).
    #[inline]
    pub const fn is_entropy_mutable(self) -> bool {
        !matches!(self, Self::NoOp | Self::LoopStart | Self::LoopEnd)
    }

    pub const fn category(self) -> InstructionCategory {
        match self {
            Self::NoOp => InstructionCategory::Commentary,
            Self::MoveForward | Self::MoveBackward => InstructionCategory::PointerMotion,
            Self::IncrementDimension | Self::DecrementDimension => {
                InstructionCategory::DimensionalShift
            }
            Self::IncrementChar | Self::DecrementChar => InstructionCategory::CharacterOp,
            Self::IncrementInt | Self::DecrementInt => InstructionCategory::IntegerOp,
            Self::LoopStart | Self::LoopEnd => InstructionCategory::ControlFlow,
            Self::Output | Self::Input => InstructionCategory::InputOutput,
        }
    }

    /// Compact developer mnemonic for inspector badges and debug views (never replaces Tengwar source!).
    pub const fn mnemonic(self) -> &'static str {
        match self {
            Self::NoOp => "NOP",
            Self::MoveForward => "PTR+",
            Self::MoveBackward => "PTR-",
            Self::IncrementDimension => "DIM+",
            Self::DecrementDimension => "DIM-",
            Self::IncrementChar => "CHR+",
            Self::DecrementChar => "CHR-",
            Self::IncrementInt => "INT+",
            Self::DecrementInt => "INT-",
            Self::LoopStart => "LOOP[",
            Self::LoopEnd => "]LOOP",
            Self::Output => "OUT",
            Self::Input => "IN",
        }
    }

    /// Primary `/command` trigger used by the dedicated autocomplete engine to insert Tengwar Unicode.
    pub const fn slash_trigger(self) -> &'static str {
        match self {
            Self::NoOp => "/nop",
            Self::MoveForward => "/fwd",
            Self::MoveBackward => "/back",
            Self::IncrementDimension => "/dim+",
            Self::DecrementDimension => "/dim-",
            Self::IncrementChar => "/char+",
            Self::DecrementChar => "/char-",
            Self::IncrementInt => "/int+",
            Self::DecrementInt => "/int-",
            Self::LoopStart => "/loop",
            Self::LoopEnd => "/end",
            Self::Output => "/out",
            Self::Input => "/in",
        }
    }

    /// Notation used on the Esolangs IDTM specification wiki page.
    pub const fn wiki_notation(self) -> &'static str {
        match self {
            Self::NoOp => "(no tehtar)",
            Self::MoveForward => ".. (under)",
            Self::MoveBackward => "_ (under)",
            Self::IncrementDimension => "^ (above)",
            Self::DecrementDimension => "... (above)",
            Self::IncrementChar => ". (above)",
            Self::DecrementChar => "/ (above)",
            Self::IncrementInt => ".. (above)",
            Self::DecrementInt => "// (above)",
            Self::LoopStart => "ˀ (above)",
            Self::LoopEnd => "ˁ (above)",
            Self::Output => "з (above)",
            Self::Input => "ԑ (above)",
        }
    }

    /// Concise English title for palette cards and autocomplete items.
    pub const fn title(self) -> &'static str {
        match self {
            Self::NoOp => "No Operation (Comment / Prose Carrier)",
            Self::MoveForward => "Move Pointer Forward",
            Self::MoveBackward => "Move Pointer Backward",
            Self::IncrementDimension => "Increment Active Dimension",
            Self::DecrementDimension => "Decrement Active Dimension",
            Self::IncrementChar => "Increment Character Value",
            Self::DecrementChar => "Decrement Character Value",
            Self::IncrementInt => "Increment Integer Value",
            Self::DecrementInt => "Decrement Integer Value",
            Self::LoopStart => "Begin Loop",
            Self::LoopEnd => "End Loop",
            Self::Output => "Output Cell Value",
            Self::Input => "Input Cell Value",
        }
    }

    /// Exact specification behaviour description.
    pub const fn specification_text(self) -> &'static str {
        match self {
            Self::NoOp => {
                "No operation. Base tengwa acts purely as commentary or prose disguise; immune to runtime entropy."
            }
            Self::MoveForward => {
                "Increment the position of the pointer by 1 cell in the active dimension."
            }
            Self::MoveBackward => {
                "Decrement the position of the pointer by 1 cell in the active dimension."
            }
            Self::IncrementDimension => {
                "Increment the index value of the dimension in which the pointer is currently moving."
            }
            Self::DecrementDimension => {
                "Decrement the index value of the dimension in which the pointer is currently moving."
            }
            Self::IncrementChar => {
                "Wipe int value to 0, then advance char value one step along the 90-state IDTM character cycle."
            }
            Self::DecrementChar => {
                "Wipe int value to 0, then step char value one position backward along the 90-state IDTM character cycle."
            }
            Self::IncrementInt => {
                "Wipe char value to (empty), then increment the cell's integer value by 1."
            }
            Self::DecrementInt => {
                "Wipe char value to (empty), then decrement the cell's integer value by 1."
            }
            Self::LoopStart => {
                "If current cell holds no char ((empty)) and int == 0, jump past matching right-curl (ˁ); otherwise enter loop. Immune to entropy."
            }
            Self::LoopEnd => {
                "Jump backward to matching left-curl (ˀ) to re-evaluate loop condition. Immune to entropy."
            }
            Self::Output => {
                "If cell's char value is (empty), output its int value; otherwise output its char value."
            }
            Self::Input => {
                "Empty the current cell, prompt for input, and store the first char or int value provided."
            }
        }
    }

    /// Describes any dual-type cell wiping side effect.
    pub const fn wiping_effect(self) -> Option<&'static str> {
        match self {
            Self::IncrementChar | Self::DecrementChar => Some("Resets int slot to 0"),
            Self::IncrementInt | Self::DecrementInt => Some("Wipes char slot to (empty)"),
            Self::Input => Some("Empties both char and int slots before storing input"),
            _ => None,
        }
    }

    /// Associated `TehtaKind` (`None` only for `NoOp`).
    pub const fn tehta_kind(self) -> Option<TehtaKind> {
        match self {
            Self::NoOp => None,
            Self::MoveForward => Some(TehtaKind::TwoDotsBelow),
            Self::MoveBackward => Some(TehtaKind::BarBelow),
            Self::IncrementDimension => Some(TehtaKind::ChevronAbove),
            Self::DecrementDimension => Some(TehtaKind::ThreeDotsAbove),
            Self::IncrementChar => Some(TehtaKind::DotAbove),
            Self::DecrementChar => Some(TehtaKind::AcuteAbove),
            Self::IncrementInt => Some(TehtaKind::TwoDotsAbove),
            Self::DecrementInt => Some(TehtaKind::DoubleAcuteAbove),
            Self::LoopStart => Some(TehtaKind::LeftCurlAbove),
            Self::LoopEnd => Some(TehtaKind::RightCurlAbove),
            Self::Output => Some(TehtaKind::DoubleLeftCurlAbove),
            Self::Input => Some(TehtaKind::DoubleRightCurlAbove),
        }
    }

    /// Encodes this instruction as an authentic CSUR Tengwar UTF-8 string on the given `carrier` tengwa.
    pub fn encode_on_carrier(self, carrier: char) -> String {
        let mut out = String::with_capacity(9);
        out.push(carrier);
        if let Some(tehta) = self.tehta_kind() {
            out.push_str(tehta.canonical_csur());
        }
        out
    }

    /// Encodes this instruction on the default Short Carrier (*telco*, `U+E02E`).
    pub fn sample_glyph(self) -> String {
        self.encode_on_carrier(SHORT_CARRIER)
    }
}
