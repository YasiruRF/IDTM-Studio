use idtm_core::{
    InstructionKind, SHORT_CARRIER, TENGWAR_LETTERS, TokenKind, is_base_tengwa, lookup_tengwa,
    parse_program,
};
use serde::{Deserialize, Serialize};

use crate::lexicon::{ELVISH_PROSE_LEXICON, transliterate_roman_skeleton};

/// Classification of an autocomplete suggestion in IDTM Studio.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompletionKind {
    /// Complete Tengwar + Tehta instruction glyph (from `/command` or `tengwa:op` chord).
    Instruction,
    /// Combining Tehta modifier attached directly to the unmarked base Tengwa before the caret.
    TehtaModifier,
    /// Base Tengwa letter/carrier (from Roman phonetic/name lookup).
    BaseTengwa,
    /// Multi-glyph verified IDTM idiom or matched loop skeleton.
    Snippet,
    /// Elvish prose-disguise carrier word skeleton.
    ProseDisguise,
}

impl CompletionKind {
    pub const fn badge(self) -> &'static str {
        match self {
            Self::Instruction => "OP",
            Self::TehtaModifier => "TEHTA",
            Self::BaseTengwa => "TENGWA",
            Self::Snippet => "IDIOM",
            Self::ProseDisguise => "PROSE",
        }
    }
}

/// A single ranked autocomplete item ready for UI display and buffer insertion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionItem {
    pub kind: CompletionKind,
    /// Pure Tengwar CSUR UTF-8 text to splice into `source[replace_start..replace_end]`.
    pub insert_text: String,
    /// Prominent Tengwar glyph preview rendered with *Alcarin Tengwar*.
    pub glyph_preview: String,
    /// Primary English title / mnemonic label.
    pub label: String,
    /// Detailed explanation (instruction effect, wiping warning, loop closure hint, or codepoints).
    pub detail: String,
    /// UTF-8 byte range in the current document replaced when accepting this item.
    pub replace_start: usize,
    pub replace_end: usize,
    /// Number of bytes from the end of `insert_text` to step the cursor backward after insertion
    /// (e.g. placing the caret inside a newly inserted `ˀ … ˁ` loop pair).
    pub cursor_backtrack_bytes: usize,
    pub score: i32,
}

/// Inferred static context at the editor caret used to rank suggestions intelligently.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CursorContext {
    pub open_loop_depth: usize,
    pub active_cell_domain: CellDomainHint,
    /// Set if the character immediately preceding the cursor is an unmarked base Tengwa.
    pub preceding_bare_tengwa: Option<char>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CellDomainHint {
    #[default]
    Neutral,
    Integer,
    Character,
}

/// Complete response from `CompletionEngine::complete`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompletionResponse {
    pub trigger_prefix: String,
    pub context: CursorContext,
    pub items: Vec<CompletionItem>,
}

/// Dedicated 4-mode IDTM Autocomplete & Prose-Disguise Engine.
#[derive(Debug, Clone)]
pub struct CompletionEngine {
    default_carrier: char,
    max_items: usize,
}

impl Default for CompletionEngine {
    fn default() -> Self {
        Self {
            default_carrier: SHORT_CARRIER,
            max_items: 14,
        }
    }
}

impl CompletionEngine {
    pub fn new(default_carrier: char) -> Self {
        Self {
            default_carrier: if is_base_tengwa(default_carrier) {
                default_carrier
            } else {
                SHORT_CARRIER
            },
            max_items: 14,
        }
    }

    pub fn set_default_carrier(&mut self, carrier: char) {
        if is_base_tengwa(carrier) {
            self.default_carrier = carrier;
        }
    }

    pub const fn default_carrier(&self) -> char {
        self.default_carrier
    }

    /// Computes ranked Tengwar completions at `cursor_byte` (`explicit` = `true` when invoked via `Ctrl+Space`).
    pub fn complete(&self, source: &str, cursor_byte: usize, explicit: bool) -> CompletionResponse {
        let clamped_cursor = clamp_to_char_boundary(source, cursor_byte);
        let prefix_slice = &source[..clamped_cursor];
        let ctx = analyze_context(prefix_slice);

        let (trigger_start, raw_trigger) = extract_ascii_trigger(prefix_slice);

        let mut items = Vec::new();

        if let Some(slash_query) = raw_trigger
            .strip_prefix('/')
            .or_else(|| raw_trigger.strip_prefix('\\'))
        {
            // Mode 1: Slash / Backslash Mnemonic Instruction & Idiom Completion
            self.populate_slash_completions(
                slash_query,
                trigger_start,
                clamped_cursor,
                ctx,
                &mut items,
            );
        } else if let Some(prose_query) = raw_trigger.strip_prefix('@') {
            // Mode 4 (Explicit @prose trigger): Elvish Prose-Disguise Lexicon & Transliterator
            self.populate_prose_completions(prose_query, trigger_start, clamped_cursor, &mut items);
        } else if !raw_trigger.is_empty() {
            // Mode 2: Roman Phonetic Tengwar Lookup, `tengwa:op` Chord Composition & Prose Words
            self.populate_roman_completions(
                raw_trigger,
                trigger_start,
                clamped_cursor,
                ctx,
                &mut items,
            );
        } else if let Some(bare_base) = ctx.preceding_bare_tengwa {
            // Mode 3: Context-Aware Combining Tehta Completion on preceding bare Tengwa
            if explicit || ctx.open_loop_depth > 0 {
                self.populate_tehta_modifiers(bare_base, clamped_cursor, ctx, &mut items);
            }
        } else if explicit {
            // Explicit Ctrl+Space anywhere else: offer full context-ranked instruction & idiom menu
            self.populate_slash_completions("", clamped_cursor, clamped_cursor, ctx, &mut items);
        }

        items.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.label.cmp(&b.label)));
        items.truncate(self.max_items);

        CompletionResponse {
            trigger_prefix: raw_trigger.to_string(),
            context: ctx,
            items,
        }
    }

    /// Hosts a sequence of IDTM instructions onto an Elvish word skeleton (wrapping/repeating carriers if needed)
    /// so executable logic disguises cleanly as readable Tengwar prose.
    pub fn disguise_instructions_as_prose(
        &self,
        instructions: &[InstructionKind],
        roman_phrase: &str,
    ) -> String {
        let skeleton: Vec<char> = {
            let chars: Vec<char> = transliterate_roman_skeleton(roman_phrase).chars().collect();
            if chars.is_empty() {
                vec![self.default_carrier]
            } else {
                chars
            }
        };

        let mut out = String::new();
        for (idx, kind) in instructions.iter().enumerate() {
            let carrier = skeleton[idx % skeleton.len()];
            out.push_str(&kind.encode_on_carrier(carrier));
        }
        out
    }

    fn populate_slash_completions(
        &self,
        query: &str,
        replace_start: usize,
        replace_end: usize,
        ctx: CursorContext,
        items: &mut Vec<CompletionItem>,
    ) {
        let q = query.to_ascii_lowercase();

        for kind in InstructionKind::ALL {
            let trigger_body = kind.slash_trigger().trim_start_matches('/');
            let mnemonic = kind.mnemonic().to_ascii_lowercase();
            let title_lower = kind.title().to_ascii_lowercase();

            let base_score = if q.is_empty() {
                100
            } else if trigger_body == q || mnemonic == q {
                260
            } else if trigger_body.starts_with(&q) || mnemonic.starts_with(&q) {
                210
            } else if title_lower.contains(&q) || trigger_body.contains(&q) {
                150
            } else {
                continue;
            };

            let (ctx_bonus, ctx_note) = context_adjustment(kind, ctx);
            let encoded = kind.encode_on_carrier(self.default_carrier);

            items.push(CompletionItem {
                kind: CompletionKind::Instruction,
                glyph_preview: encoded.clone(),
                insert_text: encoded,
                label: format!("{} — {}", kind.slash_trigger(), kind.title()),
                detail: format_instruction_detail(kind, ctx_note.as_deref()),
                replace_start,
                replace_end,
                cursor_backtrack_bytes: 0,
                score: base_score + ctx_bonus,
            });
        }

        // Verified multi-glyph IDTM idioms / snippets
        let loop_open = InstructionKind::LoopStart.encode_on_carrier(self.default_carrier);
        let loop_close = InstructionKind::LoopEnd.encode_on_carrier(self.default_carrier);
        let pair_text = format!("{loop_open}{loop_close}");
        if q.is_empty() || "loop-pair".contains(&q) || "block".contains(&q) {
            items.push(CompletionItem {
                kind: CompletionKind::Snippet,
                glyph_preview: pair_text.clone(),
                cursor_backtrack_bytes: loop_close.len(),
                insert_text: pair_text,
                label: "/loop-pair — Matched Loop Skeleton (ˀ … ˁ)".to_string(),
                detail: "Inserts entropy-immune loop delimiters and places cursor inside body"
                    .to_string(),
                replace_start,
                replace_end,
                score: if q.starts_with("loop") { 245 } else { 115 },
            });
        }

        let dim_hop = format!(
            "{}{}",
            InstructionKind::IncrementDimension.encode_on_carrier(self.default_carrier),
            InstructionKind::MoveForward.encode_on_carrier(self.default_carrier),
        );
        if q.is_empty() || "dim-step".contains(&q) || "axis".contains(&q) {
            items.push(CompletionItem {
                kind: CompletionKind::Snippet,
                glyph_preview: dim_hop.clone(),
                insert_text: dim_hop,
                label: "/dim-step — Shift Next Dimension & Advance (^ ..)".to_string(),
                detail:
                    "Increments active dimension index and moves 1 cell forward along that axis"
                        .to_string(),
                replace_start,
                replace_end,
                cursor_backtrack_bytes: 0,
                score: if q.starts_with("dim") { 195 } else { 95 },
            });
        }

        let read_echo = format!(
            "{}{}",
            InstructionKind::Input.encode_on_carrier(self.default_carrier),
            InstructionKind::Output.encode_on_carrier(self.default_carrier),
        );
        if q.is_empty() || "cat".contains(&q) || "echo".contains(&q) || "io".contains(&q) {
            items.push(CompletionItem {
                kind: CompletionKind::Snippet,
                glyph_preview: read_echo.clone(),
                insert_text: read_echo,
                label: "/echo — Input & Immediate Output (ԑ з)".to_string(),
                detail: "Reads one integer or character into current cell and outputs it"
                    .to_string(),
                replace_start,
                replace_end,
                cursor_backtrack_bytes: 0,
                score: if q.starts_with("ec") || q == "cat" {
                    240
                } else {
                    90
                },
            });
        }
    }

    fn populate_roman_completions(
        &self,
        raw_trigger: &str,
        replace_start: usize,
        replace_end: usize,
        ctx: CursorContext,
        items: &mut Vec<CompletionItem>,
    ) {
        let lower = raw_trigger.to_ascii_lowercase();

        // Check `carrier:op` chord syntax (e.g. `tinco:int+`, `t:out`, `parma:fwd`)
        if let Some((carrier_q, op_q)) = lower.split_once(':') {
            let matching_carriers: Vec<_> = TENGWAR_LETTERS
                .iter()
                .filter(|t| t.slug.starts_with(carrier_q) || t.aliases.contains(&carrier_q))
                .take(4)
                .collect();

            for tengwa in matching_carriers {
                for kind in InstructionKind::ALL {
                    let trig = kind.slash_trigger().trim_start_matches('/');
                    let mnem = kind.mnemonic().to_ascii_lowercase();
                    if op_q.is_empty() || trig.starts_with(op_q) || mnem.starts_with(op_q) {
                        let (bonus, note) = context_adjustment(kind, ctx);
                        let glyph = kind.encode_on_carrier(tengwa.codepoint);
                        items.push(CompletionItem {
                            kind: CompletionKind::Instruction,
                            glyph_preview: glyph.clone(),
                            insert_text: glyph,
                            label: format!(
                                "{}:{} — {} on {}",
                                tengwa.slug,
                                trig,
                                kind.title(),
                                tengwa.name
                            ),
                            detail: format_instruction_detail(kind, note.as_deref()),
                            replace_start,
                            replace_end,
                            cursor_backtrack_bytes: 0,
                            score: 250 + bonus,
                        });
                    }
                }
            }
            return;
        }

        // Match Base Tengwar by slug, name, or phonetic alias
        for tengwa in TENGWAR_LETTERS {
            let exact_slug = tengwa.slug == lower;
            let exact_alias = tengwa.aliases.contains(&lower.as_str());
            let prefix_slug = tengwa.slug.starts_with(&lower);
            let name_match = tengwa.name.to_ascii_lowercase().contains(&lower);

            let score = if exact_slug {
                260
            } else if exact_alias {
                245
            } else if prefix_slug {
                205
            } else if name_match {
                155
            } else {
                continue;
            };

            let glyph = tengwa.codepoint.to_string();
            items.push(CompletionItem {
                kind: CompletionKind::BaseTengwa,
                glyph_preview: glyph.clone(),
                insert_text: glyph,
                label: format!("{} ({})", tengwa.name, tengwa.phonetic_hint),
                detail: format!(
                    "U+{:04X} · {} · Unmarked NOP carrier (tip: type '{}:op' to attach tehta)",
                    tengwa.codepoint as u32,
                    tengwa.series.title(),
                    tengwa.slug
                ),
                replace_start,
                replace_end,
                cursor_backtrack_bytes: 0,
                score,
            });
        }

        // Also offer curated Elvish prose words & live Roman-to-Tengwar prose skeleton transliteration
        self.populate_prose_completions(&lower, replace_start, replace_end, items);
    }

    fn populate_prose_completions(
        &self,
        query: &str,
        replace_start: usize,
        replace_end: usize,
        items: &mut Vec<CompletionItem>,
    ) {
        let q = query.to_ascii_lowercase();
        for word in ELVISH_PROSE_LEXICON {
            let ascii_roman = word
                .roman
                .replace('í', "i")
                .replace('ú', "u")
                .replace('á', "a")
                .replace('ë', "e");
            if q.is_empty()
                || ascii_roman.starts_with(&q)
                || word.gloss.to_ascii_lowercase().contains(&q)
            {
                let skeleton: String = word.tengwar_skeleton.iter().collect();
                items.push(CompletionItem {
                    kind: CompletionKind::ProseDisguise,
                    glyph_preview: skeleton.clone(),
                    insert_text: skeleton,
                    label: format!("@{} — {}", word.roman, word.gloss),
                    detail: format!(
                        "{} base tengwar carriers (NOP commentary or ready for tehtar attachment)",
                        word.tengwar_skeleton.len()
                    ),
                    replace_start,
                    replace_end,
                    cursor_backtrack_bytes: 0,
                    score: if ascii_roman == q { 255 } else { 175 },
                });
            }
        }

        if q.len() >= 2 && q.chars().all(|c| c.is_ascii_alphabetic()) {
            let translit = transliterate_roman_skeleton(&q);
            if !translit.is_empty() {
                items.push(CompletionItem {
                    kind: CompletionKind::ProseDisguise,
                    glyph_preview: translit.clone(),
                    insert_text: translit,
                    label: format!("Transliterate \"{q}\" → Tengwar prose carriers"),
                    detail: "Converts Roman letters into unmarked CSUR Tengwar commentary carriers"
                        .to_string(),
                    replace_start,
                    replace_end,
                    cursor_backtrack_bytes: 0,
                    score: 145,
                });
            }
        }
    }

    fn populate_tehta_modifiers(
        &self,
        bare_base: char,
        cursor_byte: usize,
        ctx: CursorContext,
        items: &mut Vec<CompletionItem>,
    ) {
        let base_name = lookup_tengwa(bare_base)
            .map(|t| t.name)
            .unwrap_or("Preceding Tengwa");

        for kind in InstructionKind::ALL {
            let Some(tehta) = kind.tehta_kind() else {
                continue;
            };
            let (ctx_bonus, ctx_note) = context_adjustment(kind, ctx);
            let preview = kind.encode_on_carrier(bare_base);

            items.push(CompletionItem {
                kind: CompletionKind::TehtaModifier,
                glyph_preview: preview,
                insert_text: tehta.canonical_csur().to_string(),
                label: format!("Attach {} → {}", tehta.tengwar_name(), kind.title()),
                detail: format!(
                    "Modifies {base_name} · {}",
                    format_instruction_detail(kind, ctx_note.as_deref())
                ),
                replace_start: cursor_byte,
                replace_end: cursor_byte,
                cursor_backtrack_bytes: 0,
                score: 180 + ctx_bonus,
            });
        }
    }
}

fn clamp_to_char_boundary(s: &str, mut idx: usize) -> usize {
    idx = idx.min(s.len());
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

fn extract_ascii_trigger(prefix: &str) -> (usize, &str) {
    let mut start = prefix.len();
    for (byte_idx, ch) in prefix.char_indices().rev() {
        if ch.is_ascii_alphanumeric() || matches!(ch, '/' | '\\' | '@' | '+' | '-' | '_' | ':') {
            start = byte_idx;
            if matches!(ch, '/' | '\\' | '@') {
                break;
            }
        } else {
            break;
        }
    }
    (start, &prefix[start..])
}

fn analyze_context(prefix: &str) -> CursorContext {
    let parsed = parse_program(prefix);
    let mut open_loop_depth = 0usize;
    let mut active_cell_domain = CellDomainHint::Neutral;

    for ins in &parsed.instructions {
        match ins.kind {
            InstructionKind::LoopStart => open_loop_depth += 1,
            InstructionKind::LoopEnd => open_loop_depth = open_loop_depth.saturating_sub(1),
            InstructionKind::IncrementInt | InstructionKind::DecrementInt => {
                active_cell_domain = CellDomainHint::Integer;
            }
            InstructionKind::IncrementChar | InstructionKind::DecrementChar => {
                active_cell_domain = CellDomainHint::Character;
            }
            InstructionKind::MoveForward
            | InstructionKind::MoveBackward
            | InstructionKind::IncrementDimension
            | InstructionKind::DecrementDimension
            | InstructionKind::Input => {
                active_cell_domain = CellDomainHint::Neutral;
            }
            _ => {}
        }
    }

    let preceding_bare_tengwa = parsed.tokens.last().and_then(|tok| match tok.kind {
        TokenKind::TengwaCluster {
            base,
            tehta: None,
            ref extra_marks,
            ..
        } if extra_marks.is_empty() => Some(base),
        _ => None,
    });

    CursorContext {
        open_loop_depth,
        active_cell_domain,
        preceding_bare_tengwa,
    }
}

fn context_adjustment(kind: InstructionKind, ctx: CursorContext) -> (i32, Option<String>) {
    let mut bonus = 0;
    let mut notes = Vec::new();

    if ctx.open_loop_depth > 0 {
        if kind == InstructionKind::LoopEnd {
            bonus += 90;
            notes.push(format!("Closes open loop (depth {})", ctx.open_loop_depth));
        } else if kind.is_entropy_mutable() {
            notes.push("Entropy-mutable inside open loop".to_string());
        }
    } else if kind == InstructionKind::LoopEnd {
        bonus -= 45;
        notes.push("No open loop before cursor".to_string());
    }

    match (ctx.active_cell_domain, kind) {
        (
            CellDomainHint::Integer,
            InstructionKind::IncrementInt | InstructionKind::DecrementInt | InstructionKind::Output,
        ) => {
            bonus += 20;
        }
        (
            CellDomainHint::Integer,
            InstructionKind::IncrementChar | InstructionKind::DecrementChar,
        ) => {
            notes.push("Wipes current int cell to 0!".to_string());
        }
        (
            CellDomainHint::Character,
            InstructionKind::IncrementChar
            | InstructionKind::DecrementChar
            | InstructionKind::Output,
        ) => {
            bonus += 20;
        }
        (
            CellDomainHint::Character,
            InstructionKind::IncrementInt | InstructionKind::DecrementInt,
        ) => {
            notes.push("Wipes current char cell to (empty)!".to_string());
        }
        _ => {}
    }

    let joined = if notes.is_empty() {
        None
    } else {
        Some(notes.join(" · "))
    };
    (bonus, joined)
}

fn format_instruction_detail(kind: InstructionKind, extra_note: Option<&str>) -> String {
    let hex = kind
        .tehta_kind()
        .map_or("Unmarked Base Tengwa", |t| t.hex_codepoints());
    let entropy = if kind.is_entropy_mutable() {
        "Mutable"
    } else {
        "Entropy-Immune"
    };
    match extra_note {
        Some(note) => format!(
            "{} · {} · {} · {}",
            kind.wiki_notation(),
            hex,
            entropy,
            note
        ),
        None => format!("{} · {} · {}", kind.wiki_notation(), hex, entropy),
    }
}
