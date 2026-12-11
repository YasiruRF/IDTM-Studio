use serde::{Deserialize, Serialize};

use crate::instruction::InstructionKind;

/// Default CSUR Short Carrier (*telco*, `U+E02E`) used when inserting a standalone instruction tehta.
pub const SHORT_CARRIER: char = '\u{E02E}';

/// CSUR Long Carrier (*ára*, `U+E02C`).
pub const LONG_CARRIER: char = '\u{E02C}';

/// Traditional Tengwar consonant series (*témar*) and supplementary letter groups.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TengwaSeries {
    /// Téma I — Dental / Alveolar (*Tincotéma*)
    Tincotema,
    /// Téma II — Bilabial / Labiodental (*Parmatéma*)
    Parmatema,
    /// Téma III — Palatal / Velar (*Calmatéma*)
    Calmatema,
    /// Téma IV — Velar / Labiovelar (*Quessetéma*)
    Quessetema,
    /// Extended Grade Letters (`U+E018..=U+E01F`)
    Extended,
    /// Additional Letters (*Rómen*, *Lambe*, *Silme*, *Hyarmen*, *Yanta*, *Úre*, etc.)
    Additional,
    /// Vowel / Tehta Carriers (*Telco*, *Ára*, Ligating Carrier)
    Carrier,
}

impl TengwaSeries {
    pub const ALL: [Self; 7] = [
        Self::Carrier,
        Self::Tincotema,
        Self::Parmatema,
        Self::Calmatema,
        Self::Quessetema,
        Self::Additional,
        Self::Extended,
    ];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Tincotema => "Téma I — Tincotéma (Dentals)",
            Self::Parmatema => "Téma II — Parmatéma (Labials)",
            Self::Calmatema => "Téma III — Calmatéma (Palatals)",
            Self::Quessetema => "Téma IV — Quessetéma (Velars)",
            Self::Extended => "Extended Grades",
            Self::Additional => "Additional Tengwar",
            Self::Carrier => "Carriers (Telco & Ára)",
        }
    }
}

/// Metadata for a base CSUR Tengwa character (`U+E000..=U+E03D`, plus capitals `U+E080..=U+E0BB`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TengwaInfo {
    pub codepoint: char,
    pub name: &'static str,
    pub slug: &'static str,
    pub aliases: &'static [&'static str],
    pub series: TengwaSeries,
    pub phonetic_hint: &'static str,
}

/// Canonical CSUR base Tengwar catalog verified against `AlcarinTengwar-Regular.ttf`.
pub const TENGWAR_LETTERS: &[TengwaInfo] = &[
    // Carriers first for rapid IDE access
    TengwaInfo {
        codepoint: '\u{E02E}',
        name: "Telco (Short Carrier)",
        slug: "telco",
        aliases: &["carrier", "short-carrier", "i-carrier"],
        series: TengwaSeries::Carrier,
        phonetic_hint: "short carrier",
    },
    TengwaInfo {
        codepoint: '\u{E02C}',
        name: "Ára (Long Carrier)",
        slug: "ara",
        aliases: &["aara", "long-carrier", "j-carrier"],
        series: TengwaSeries::Carrier,
        phonetic_hint: "long carrier",
    },
    TengwaInfo {
        codepoint: '\u{E034}',
        name: "Ligating Short Carrier",
        slug: "ligating-carrier",
        aliases: &["schwa-carrier"],
        series: TengwaSeries::Carrier,
        phonetic_hint: "ligating carrier",
    },
    // Téma I..IV across Tyeller 1..6 (U+E000..=U+E017)
    TengwaInfo {
        codepoint: '\u{E000}',
        name: "Tinco",
        slug: "tinco",
        aliases: &["t"],
        series: TengwaSeries::Tincotema,
        phonetic_hint: "t",
    },
    TengwaInfo {
        codepoint: '\u{E001}',
        name: "Parma",
        slug: "parma",
        aliases: &["p"],
        series: TengwaSeries::Parmatema,
        phonetic_hint: "p",
    },
    TengwaInfo {
        codepoint: '\u{E002}',
        name: "Calma",
        slug: "calma",
        aliases: &["c", "ch"],
        series: TengwaSeries::Calmatema,
        phonetic_hint: "c / ch",
    },
    TengwaInfo {
        codepoint: '\u{E003}',
        name: "Quesse",
        slug: "quesse",
        aliases: &["q", "k", "kw"],
        series: TengwaSeries::Quessetema,
        phonetic_hint: "k / qu",
    },
    TengwaInfo {
        codepoint: '\u{E004}',
        name: "Ando",
        slug: "ando",
        aliases: &["d", "nd"],
        series: TengwaSeries::Tincotema,
        phonetic_hint: "d / nd",
    },
    TengwaInfo {
        codepoint: '\u{E005}',
        name: "Umbar",
        slug: "umbar",
        aliases: &["b", "mb"],
        series: TengwaSeries::Parmatema,
        phonetic_hint: "b / mb",
    },
    TengwaInfo {
        codepoint: '\u{E006}',
        name: "Anga",
        slug: "anga",
        aliases: &["j", "ngj"],
        series: TengwaSeries::Calmatema,
        phonetic_hint: "j / ng",
    },
    TengwaInfo {
        codepoint: '\u{E007}',
        name: "Ungwe",
        slug: "ungwe",
        aliases: &["g", "ngw"],
        series: TengwaSeries::Quessetema,
        phonetic_hint: "g / ngw",
    },
    TengwaInfo {
        codepoint: '\u{E008}',
        name: "Thúle (Súle)",
        slug: "thule",
        aliases: &["sule", "thuule", "th"],
        series: TengwaSeries::Tincotema,
        phonetic_hint: "th",
    },
    TengwaInfo {
        codepoint: '\u{E009}',
        name: "Formen",
        slug: "formen",
        aliases: &["f", "ph"],
        series: TengwaSeries::Parmatema,
        phonetic_hint: "f",
    },
    TengwaInfo {
        codepoint: '\u{E00A}',
        name: "Harma (Aha)",
        slug: "harma",
        aliases: &["aha", "sh", "kh"],
        series: TengwaSeries::Calmatema,
        phonetic_hint: "sh / ch",
    },
    TengwaInfo {
        codepoint: '\u{E00B}',
        name: "Hwesta",
        slug: "hwesta",
        aliases: &["hw", "khw"],
        series: TengwaSeries::Quessetema,
        phonetic_hint: "hw / kh",
    },
    TengwaInfo {
        codepoint: '\u{E00C}',
        name: "Anto",
        slug: "anto",
        aliases: &["dh", "nt"],
        series: TengwaSeries::Tincotema,
        phonetic_hint: "dh / nt",
    },
    TengwaInfo {
        codepoint: '\u{E00D}',
        name: "Ampa",
        slug: "ampa",
        aliases: &["v", "mp"],
        series: TengwaSeries::Parmatema,
        phonetic_hint: "v / mp",
    },
    TengwaInfo {
        codepoint: '\u{E00E}',
        name: "Anca",
        slug: "anca",
        aliases: &["zh", "nc"],
        series: TengwaSeries::Calmatema,
        phonetic_hint: "zh / nc",
    },
    TengwaInfo {
        codepoint: '\u{E00F}',
        name: "Unque",
        slug: "unque",
        aliases: &["gh", "nq"],
        series: TengwaSeries::Quessetema,
        phonetic_hint: "gh / nqu",
    },
    TengwaInfo {
        codepoint: '\u{E010}',
        name: "Númen",
        slug: "numen",
        aliases: &["nuumen", "n"],
        series: TengwaSeries::Tincotema,
        phonetic_hint: "n",
    },
    TengwaInfo {
        codepoint: '\u{E011}',
        name: "Malta",
        slug: "malta",
        aliases: &["m"],
        series: TengwaSeries::Parmatema,
        phonetic_hint: "m",
    },
    TengwaInfo {
        codepoint: '\u{E012}',
        name: "Noldo (Ngoldo)",
        slug: "noldo",
        aliases: &["ngoldo", "ny", "ng"],
        series: TengwaSeries::Calmatema,
        phonetic_hint: "ñ / ng",
    },
    TengwaInfo {
        codepoint: '\u{E013}',
        name: "Nwalme (Ngwalme)",
        slug: "nwalme",
        aliases: &["ngwalme", "nw"],
        series: TengwaSeries::Quessetema,
        phonetic_hint: "nw / ñw",
    },
    TengwaInfo {
        codepoint: '\u{E014}',
        name: "Óre",
        slug: "ore",
        aliases: &["oore", "r-weak"],
        series: TengwaSeries::Tincotema,
        phonetic_hint: "r (coda)",
    },
    TengwaInfo {
        codepoint: '\u{E015}',
        name: "Vala",
        slug: "vala",
        aliases: &["w"],
        series: TengwaSeries::Parmatema,
        phonetic_hint: "w / v",
    },
    TengwaInfo {
        codepoint: '\u{E016}',
        name: "Anna",
        slug: "anna",
        aliases: &["y-cons"],
        series: TengwaSeries::Calmatema,
        phonetic_hint: "y",
    },
    TengwaInfo {
        codepoint: '\u{E017}',
        name: "Vilya (Wilya)",
        slug: "vilya",
        aliases: &["wilya"],
        series: TengwaSeries::Quessetema,
        phonetic_hint: "w / a",
    },
    // Extended Grades (U+E018..=U+E01F)
    TengwaInfo {
        codepoint: '\u{E018}',
        name: "Extended Tinco",
        slug: "ext-tinco",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. t",
    },
    TengwaInfo {
        codepoint: '\u{E019}',
        name: "Extended Parma",
        slug: "ext-parma",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. p",
    },
    TengwaInfo {
        codepoint: '\u{E01A}',
        name: "Extended Calma",
        slug: "ext-calma",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. c",
    },
    TengwaInfo {
        codepoint: '\u{E01B}',
        name: "Extended Quesse",
        slug: "ext-quesse",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. k",
    },
    TengwaInfo {
        codepoint: '\u{E01C}',
        name: "Extended Ando",
        slug: "ext-ando",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. d",
    },
    TengwaInfo {
        codepoint: '\u{E01D}',
        name: "Extended Umbar",
        slug: "ext-umbar",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. b",
    },
    TengwaInfo {
        codepoint: '\u{E01E}',
        name: "Extended Anga",
        slug: "ext-anga",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. j",
    },
    TengwaInfo {
        codepoint: '\u{E01F}',
        name: "Extended Ungwe",
        slug: "ext-ungwe",
        aliases: &[],
        series: TengwaSeries::Extended,
        phonetic_hint: "ext. g",
    },
    // Additional Tengwar (U+E020..=U+E02D)
    TengwaInfo {
        codepoint: '\u{E020}',
        name: "Rómen",
        slug: "romen",
        aliases: &["roomen", "r"],
        series: TengwaSeries::Additional,
        phonetic_hint: "r (trill)",
    },
    TengwaInfo {
        codepoint: '\u{E021}',
        name: "Arda",
        slug: "arda",
        aliases: &["rd", "rh"],
        series: TengwaSeries::Additional,
        phonetic_hint: "rd / rh",
    },
    TengwaInfo {
        codepoint: '\u{E022}',
        name: "Lambe",
        slug: "lambe",
        aliases: &["l"],
        series: TengwaSeries::Additional,
        phonetic_hint: "l",
    },
    TengwaInfo {
        codepoint: '\u{E023}',
        name: "Alda",
        slug: "alda",
        aliases: &["ld", "lh"],
        series: TengwaSeries::Additional,
        phonetic_hint: "ld / lh",
    },
    TengwaInfo {
        codepoint: '\u{E024}',
        name: "Silme",
        slug: "silme",
        aliases: &["s"],
        series: TengwaSeries::Additional,
        phonetic_hint: "s",
    },
    TengwaInfo {
        codepoint: '\u{E025}',
        name: "Silme Nuquerna",
        slug: "silme-nuquerna",
        aliases: &["sn"],
        series: TengwaSeries::Additional,
        phonetic_hint: "s (flipped)",
    },
    TengwaInfo {
        codepoint: '\u{E026}',
        name: "Áre / Esse",
        slug: "esse",
        aliases: &["aare", "aaze", "z", "ss"],
        series: TengwaSeries::Additional,
        phonetic_hint: "z / ss",
    },
    TengwaInfo {
        codepoint: '\u{E027}',
        name: "Esse Nuquerna",
        slug: "esse-nuquerna",
        aliases: &["zn"],
        series: TengwaSeries::Additional,
        phonetic_hint: "z (flipped)",
    },
    TengwaInfo {
        codepoint: '\u{E028}',
        name: "Hyarmen",
        slug: "hyarmen",
        aliases: &["h"],
        series: TengwaSeries::Additional,
        phonetic_hint: "h",
    },
    TengwaInfo {
        codepoint: '\u{E029}',
        name: "Hwesta Sindarinwa",
        slug: "hwesta-sindarinwa",
        aliases: &["wh"],
        series: TengwaSeries::Additional,
        phonetic_hint: "wh",
    },
    TengwaInfo {
        codepoint: '\u{E02A}',
        name: "Yanta",
        slug: "yanta",
        aliases: &["ai-glide", "e-letter"],
        series: TengwaSeries::Additional,
        phonetic_hint: "-i / e",
    },
    TengwaInfo {
        codepoint: '\u{E02B}',
        name: "Úre",
        slug: "ure",
        aliases: &["uure", "au-glide", "o-letter"],
        series: TengwaSeries::Additional,
        phonetic_hint: "-u / o",
    },
    TengwaInfo {
        codepoint: '\u{E02D}',
        name: "Halla",
        slug: "halla",
        aliases: &["breath-h"],
        series: TengwaSeries::Additional,
        phonetic_hint: "h (breath)",
    },
];

/// Diacritic placement relative to the base Tengwa stem/bow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TehtaPlacement {
    Above,
    Below,
}

impl TehtaPlacement {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Above => "Above Tengwa",
            Self::Below => "Below Tengwa",
        }
    }
}

/// The 12 verified IDTM *tehtar* mapped bijectively onto CSUR / Alcarin Tengwar OpenType sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TehtaKind {
    /// `..` (under) — `U+E043` (`TENGWAR COMBINING MARK TWO DOTS BELOW`)
    TwoDotsBelow,
    /// `_` (under) — `U+E051` (`TENGWAR COMBINING MARK DOUBLER` / horizontal bar below)
    BarBelow,
    /// `^` (above) — `U+E055` (`TENGWAR COMBINING MARK YANTA ABOVE` / chevron above)
    ChevronAbove,
    /// `...` (above) — `U+E040` (`TENGWAR COMBINING MARK THREE DOTS ABOVE`)
    ThreeDotsAbove,
    /// `.` (above) — `U+E044` (`TENGWAR COMBINING MARK AMATIXE / DOT ABOVE`)
    DotAbove,
    /// `/` (above) — `U+E046` (`TENGWAR COMBINING MARK ACUTE`)
    AcuteAbove,
    /// `..` (above) — `U+E042` (`TENGWAR COMBINING MARK TWO DOTS ABOVE`)
    TwoDotsAbove,
    /// `//` (above) — `U+E048` (`TENGWAR COMBINING MARK DOUBLE ACUTE`)
    DoubleAcuteAbove,
    /// `ˀ` (above) — `U+E04C` (`TENGWAR COMBINING MARK LEFT CURL`)
    LeftCurlAbove,
    /// `ˁ` (above) — `U+E04A` (`TENGWAR COMBINING MARK RIGHT CURL`)
    RightCurlAbove,
    /// `з` (above) — `U+E04C U+E04C` (`leftcurl_leftcurl-teng` OpenType ligature; also parses `U+E04F` in FreeTengwar mode)
    DoubleLeftCurlAbove,
    /// `ԑ` (above) — `U+E04A U+E04A` (`rightcurl_rightcurl-teng` OpenType ligature; also parses `U+E04E` in FreeTengwar mode)
    DoubleRightCurlAbove,
}

impl TehtaKind {
    pub const ALL: [Self; 12] = [
        Self::TwoDotsBelow,
        Self::BarBelow,
        Self::ChevronAbove,
        Self::ThreeDotsAbove,
        Self::DotAbove,
        Self::AcuteAbove,
        Self::TwoDotsAbove,
        Self::DoubleAcuteAbove,
        Self::LeftCurlAbove,
        Self::RightCurlAbove,
        Self::DoubleLeftCurlAbove,
        Self::DoubleRightCurlAbove,
    ];

    /// Canonical UTF-8 CSUR sequence supported with full `GSUB`/`GPOS` shaping by bundled *Alcarin Tengwar*.
    pub const fn canonical_csur(self) -> &'static str {
        match self {
            Self::TwoDotsBelow => "\u{E043}",
            Self::BarBelow => "\u{E051}",
            Self::ChevronAbove => "\u{E055}",
            Self::ThreeDotsAbove => "\u{E040}",
            Self::DotAbove => "\u{E044}",
            Self::AcuteAbove => "\u{E046}",
            Self::TwoDotsAbove => "\u{E042}",
            Self::DoubleAcuteAbove => "\u{E048}",
            Self::LeftCurlAbove => "\u{E04C}",
            Self::RightCurlAbove => "\u{E04A}",
            Self::DoubleLeftCurlAbove => "\u{E04C}\u{E04C}",
            Self::DoubleRightCurlAbove => "\u{E04A}\u{E04A}",
        }
    }

    /// Human-readable hexadecimal codepoint string for inspector & reference tables.
    pub const fn hex_codepoints(self) -> &'static str {
        match self {
            Self::TwoDotsBelow => "U+E043",
            Self::BarBelow => "U+E051",
            Self::ChevronAbove => "U+E055",
            Self::ThreeDotsAbove => "U+E040",
            Self::DotAbove => "U+E044",
            Self::AcuteAbove => "U+E046",
            Self::TwoDotsAbove => "U+E042",
            Self::DoubleAcuteAbove => "U+E048",
            Self::LeftCurlAbove => "U+E04C",
            Self::RightCurlAbove => "U+E04A",
            Self::DoubleLeftCurlAbove => "U+E04C U+E04C",
            Self::DoubleRightCurlAbove => "U+E04A U+E04A",
        }
    }

    pub const fn tengwar_name(self) -> &'static str {
        match self {
            Self::TwoDotsBelow => "Unutixe 2 (Two Dots Below)",
            Self::BarBelow => "Lambe-bar / Doubler Below",
            Self::ChevronAbove => "Yanta-tehta (Chevron Above)",
            Self::ThreeDotsAbove => "Amatixe 3 (Three Dots Above)",
            Self::DotAbove => "Amatixe 1 (Single Dot Above)",
            Self::AcuteAbove => "Tecco / Andaith (Acute Above)",
            Self::TwoDotsAbove => "Amatixe 2 (Two Dots Above)",
            Self::DoubleAcuteAbove => "Double Tecco (Double Acute Above)",
            Self::LeftCurlAbove => "Ú-tehta (Left Curl Above)",
            Self::RightCurlAbove => "Ó-tehta (Right Curl Above)",
            Self::DoubleLeftCurlAbove => "Doubled Left Curl Above",
            Self::DoubleRightCurlAbove => "Doubled Right Curl Above",
        }
    }

    pub const fn placement(self) -> TehtaPlacement {
        match self {
            Self::TwoDotsBelow | Self::BarBelow => TehtaPlacement::Below,
            _ => TehtaPlacement::Above,
        }
    }

    pub const fn instruction(self) -> InstructionKind {
        match self {
            Self::TwoDotsBelow => InstructionKind::MoveForward,
            Self::BarBelow => InstructionKind::MoveBackward,
            Self::ChevronAbove => InstructionKind::IncrementDimension,
            Self::ThreeDotsAbove => InstructionKind::DecrementDimension,
            Self::DotAbove => InstructionKind::IncrementChar,
            Self::AcuteAbove => InstructionKind::DecrementChar,
            Self::TwoDotsAbove => InstructionKind::IncrementInt,
            Self::DoubleAcuteAbove => InstructionKind::DecrementInt,
            Self::LeftCurlAbove => InstructionKind::LoopStart,
            Self::RightCurlAbove => InstructionKind::LoopEnd,
            Self::DoubleLeftCurlAbove => InstructionKind::Output,
            Self::DoubleRightCurlAbove => InstructionKind::Input,
        }
    }

    /// Renders this tehta on the Short Carrier (*telco*, `U+E02E`) for palette previews.
    pub fn sample_on_carrier(self) -> String {
        let mut s = String::with_capacity(9);
        s.push(SHORT_CARRIER);
        s.push_str(self.canonical_csur());
        s
    }
}

/// Returns `true` if `ch` is a CSUR base Tengwa letter or carrier (including capital variants).
pub const fn is_base_tengwa(ch: char) -> bool {
    matches!(
        ch,
        '\u{E000}'..='\u{E02E}'
            | '\u{E030}'..='\u{E032}'
            | '\u{E034}'..='\u{E03D}'
            | '\u{E058}'
            | '\u{E05B}'..='\u{E05D}'
            | '\u{E080}'..='\u{E08F}'
            | '\u{E090}'..='\u{E0BB}'
    )
}

/// Returns `true` if `ch` is a CSUR combining tehta / modifier mark (`U+E040..=U+E057`, `U+E059..=U+E05A`, `U+E05E..=U+E05F`, `U+E07D`).
pub const fn is_combining_tehta_char(ch: char) -> bool {
    matches!(
        ch,
        '\u{E040}'..='\u{E057}' | '\u{E059}'..='\u{E05A}' | '\u{E05E}'..='\u{E05F}' | '\u{E07D}'
    )
}

/// Returns `true` if `ch` is a CSUR Tengwar punctuation mark, numeral, or traditional middle-dot / pusta separator.
pub const fn is_tengwar_punctuation_or_numeral(ch: char) -> bool {
    matches!(
        ch,
        '\u{E060}'..='\u{E07C}'
            | '\u{E100}'..='\u{E109}'
            | '\u{00B7}'
            | '\u{205D}'
            | '\u{2058}'
            | '\u{2E31}'
            | '\u{2E2C}'
    )
}

/// Looks up detailed metadata for a base Tengwa character.
pub fn lookup_tengwa(ch: char) -> Option<&'static TengwaInfo> {
    TENGWAR_LETTERS.iter().find(|info| info.codepoint == ch)
}

/// Decodes a sequence of CSUR combining mark codepoints attached to a single base Tengwa.
///
/// Returns `(primary_tehta, leftover_marks)`.
/// Recognizes both canonical Alcarin OpenType sequences (`U+E04C U+E04C`, `U+E04A U+E04A`)
/// and doubled single marks (`U+E044 U+E044` -> `TwoDotsAbove`, `U+E046 U+E046` -> `DoubleAcuteAbove`)
/// as well as FreeTengwar single-codepoint aliases (`U+E04F` -> `DoubleLeftCurlAbove`, `U+E04E` -> `DoubleRightCurlAbove`).
pub fn decode_attached_marks(marks: &[char]) -> (Option<TehtaKind>, Vec<char>) {
    if marks.is_empty() {
        return (None, Vec::new());
    }

    // Check two-codepoint composite/ligated tehtar first
    if marks.len() >= 2 {
        let pair_match = match (marks[0], marks[1]) {
            ('\u{E04C}', '\u{E04C}') => Some(TehtaKind::DoubleLeftCurlAbove),
            ('\u{E04A}', '\u{E04A}') => Some(TehtaKind::DoubleRightCurlAbove),
            ('\u{E044}', '\u{E044}') => Some(TehtaKind::TwoDotsAbove),
            ('\u{E046}', '\u{E046}') => Some(TehtaKind::DoubleAcuteAbove),
            _ => None,
        };
        if let Some(tehta) = pair_match {
            return (Some(tehta), marks[2..].to_vec());
        }
    }

    let first = match marks[0] {
        '\u{E043}' => Some(TehtaKind::TwoDotsBelow),
        '\u{E051}' => Some(TehtaKind::BarBelow),
        '\u{E055}' => Some(TehtaKind::ChevronAbove),
        '\u{E040}' => Some(TehtaKind::ThreeDotsAbove),
        '\u{E044}' => Some(TehtaKind::DotAbove),
        '\u{E046}' => Some(TehtaKind::AcuteAbove),
        '\u{E042}' => Some(TehtaKind::TwoDotsAbove),
        '\u{E048}' => Some(TehtaKind::DoubleAcuteAbove),
        '\u{E04C}' => Some(TehtaKind::LeftCurlAbove),
        '\u{E04A}' => Some(TehtaKind::RightCurlAbove),
        // FreeTengwar CSUR compatibility aliases (Telcontar / FreeMonoTengwar)
        '\u{E04F}' => Some(TehtaKind::DoubleLeftCurlAbove),
        '\u{E04E}' => Some(TehtaKind::DoubleRightCurlAbove),
        _ => None,
    };

    match first {
        Some(tehta) => (Some(tehta), marks[1..].to_vec()),
        None => (None, marks.to_vec()),
    }
}
