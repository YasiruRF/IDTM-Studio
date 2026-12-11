/// Curated Elvish (Quenya / Sindarin) Tengwar carrier word stems for IDTM's Prose-Disguise Composer.
///
/// Because IDTM ignores base *tengwa* identity during execution, any sequence of instructions
/// can be hosted on authentic Tengwar consonant skeletons to disguise executable code as readable Elvish prose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProseWordEntry {
    pub roman: &'static str,
    pub gloss: &'static str,
    /// Sequence of CSUR base *tengwar* codepoints forming the word's consonant skeleton.
    pub tengwar_skeleton: &'static [char],
}

pub const ELVISH_PROSE_LEXICON: &[ProseWordEntry] = &[
    ProseWordEntry {
        roman: "elen",
        gloss: "star (Quenya)",
        tengwar_skeleton: &['\u{E02E}', '\u{E022}', '\u{E010}'], // telco + lambe + numen
    },
    ProseWordEntry {
        roman: "síla",
        gloss: "shines (Quenya)",
        tengwar_skeleton: &['\u{E025}', '\u{E02C}', '\u{E022}'], // silme nuquerna + ara + lambe
    },
    ProseWordEntry {
        roman: "lúmenn",
        gloss: "upon the hour (Quenya)",
        tengwar_skeleton: &['\u{E022}', '\u{E02C}', '\u{E011}', '\u{E010}'], // lambe + ara + malta + numen
    },
    ProseWordEntry {
        roman: "omentielvo",
        gloss: "of our meeting (Quenya)",
        tengwar_skeleton: &[
            '\u{E02E}', '\u{E011}', '\u{E00C}', '\u{E02E}', '\u{E022}', '\u{E00D}',
        ],
    },
    ProseWordEntry {
        roman: "namárië",
        gloss: "farewell (Quenya)",
        tengwar_skeleton: &['\u{E010}', '\u{E011}', '\u{E02C}', '\u{E020}', '\u{E02E}'],
    },
    ProseWordEntry {
        roman: "alcarin",
        gloss: "brilliant / glorious (Quenya)",
        tengwar_skeleton: &['\u{E02E}', '\u{E022}', '\u{E003}', '\u{E020}', '\u{E010}'],
    },
    ProseWordEntry {
        roman: "valimar",
        gloss: "city of the Valar (Quenya)",
        tengwar_skeleton: &['\u{E015}', '\u{E022}', '\u{E011}', '\u{E014}'],
    },
    ProseWordEntry {
        roman: "calacirya",
        gloss: "cleft of light (Quenya)",
        tengwar_skeleton: &['\u{E003}', '\u{E022}', '\u{E003}', '\u{E020}', '\u{E02A}'],
    },
    ProseWordEntry {
        roman: "tinúviel",
        gloss: "nightingale (Sindarin)",
        tengwar_skeleton: &[
            '\u{E000}', '\u{E010}', '\u{E02C}', '\u{E00D}', '\u{E02E}', '\u{E022}',
        ],
    },
    ProseWordEntry {
        roman: "mithrandir",
        gloss: "grey pilgrim (Sindarin)",
        tengwar_skeleton: &['\u{E011}', '\u{E008}', '\u{E020}', '\u{E004}', '\u{E014}'],
    },
    ProseWordEntry {
        roman: "tengwar",
        gloss: "letters / script (Quenya)",
        tengwar_skeleton: &['\u{E000}', '\u{E007}', '\u{E015}', '\u{E014}'],
    },
    ProseWordEntry {
        roman: "laurië",
        gloss: "golden (Quenya)",
        tengwar_skeleton: &['\u{E022}', '\u{E02B}', '\u{E020}', '\u{E02E}'],
    },
];

/// Transliterates a plain ASCII Roman word into a sequence of unmarked CSUR base Tengwar carriers
/// so developers can write natural-looking Tengwar prose comments or instruction carriers.
pub fn transliterate_roman_skeleton(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let mut i = 0;
    let mut out = String::new();

    while i < bytes.len() {
        // Digraphs first
        if i + 1 < bytes.len() {
            let pair = &lower[i..i + 2];
            let matched = match pair {
                "th" => Some('\u{E008}'),        // thúle
                "dh" | "nt" => Some('\u{E00C}'), // anto
                "sh" | "kh" => Some('\u{E00A}'), // harma
                "ch" => Some('\u{E002}'),        // calma
                "hw" | "wh" => Some('\u{E029}'), // hwesta sindarinwa
                "qu" | "kw" => Some('\u{E003}'), // quesse
                "nd" => Some('\u{E004}'),        // ando
                "mb" => Some('\u{E005}'),        // umbar
                "ng" => Some('\u{E012}'),        // noldo
                "nw" => Some('\u{E013}'),        // nwalme
                "rd" | "rh" => Some('\u{E021}'), // arda
                "ld" | "lh" => Some('\u{E023}'), // alda
                "ss" => Some('\u{E026}'),        // esse
                "ph" => Some('\u{E009}'),        // formen
                _ => None,
            };
            if let Some(tengwa) = matched {
                out.push(tengwa);
                i += 2;
                continue;
            }
        }

        let ch = bytes[i] as char;
        let mapped = match ch {
            't' => Some('\u{E000}'),
            'p' => Some('\u{E001}'),
            'c' | 'k' => Some('\u{E003}'),
            'd' => Some('\u{E004}'),
            'b' => Some('\u{E005}'),
            'j' => Some('\u{E006}'),
            'g' => Some('\u{E007}'),
            'f' => Some('\u{E009}'),
            'v' => Some('\u{E00D}'),
            'n' => Some('\u{E010}'),
            'm' => Some('\u{E011}'),
            'w' => Some('\u{E015}'),
            'y' => Some('\u{E016}'),
            'r' => Some('\u{E020}'),
            'l' => Some('\u{E022}'),
            's' => Some('\u{E024}'),
            'z' => Some('\u{E026}'),
            'h' => Some('\u{E028}'),
            'a' | 'e' | 'i' | 'o' | 'u' => Some('\u{E02E}'), // short carrier for standalone vowel slots
            _ => None,
        };
        if let Some(tengwa) = mapped {
            out.push(tengwa);
        }
        i += 1;
    }

    out
}
