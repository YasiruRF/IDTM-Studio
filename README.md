# IDTM Studio

**A dedicated, 100% pure-Rust standalone IDE and reference toolchain for Infinite Dimensional Tengwar Meltdown (IDTM).**

IDTM is an esoteric programming language designed by Tom Price-Nicholson (2014) written directly in J.R.R. Tolkien's **Tengwar** script. Base letters (*tengwar*) act as carriers and readable prose commentary, while diacritical marks (*tehtar*) placed above or below them encode pointer movement across a countably infinite-dimensional memory tensor, mutually exclusive character/integer cell mutations, conditional loops, I/O, and self-modifying runtime **Entropy ("Meltdown")**.

## Workspace Architecture

| Crate | Responsibility |
| :--- | :--- |
| `crates/idtm-core` | Verified CSUR/UCSUR (`U+E000–U+E07F`) Tengwar & Tehtar tables, grapheme-cluster lexer, lossless CST parser, and static diagnostics. |
| `crates/idtm-vm` | Modular IDTM interpreter: instruction decoder, sparse infinite-dimensional memory tensor, pointer controller, dual-type cell wiping & 90-state character ring, steppable execution engine, I/O channels, and seeded/live ChaCha8 entropy mutator. |
| `crates/idtm-complete` | Dedicated 4-mode autocomplete engine: mnemonic `/command` triggers, phonetic Tengwar lookup, structural loop/context *tehta* predictor, and prose-disguise carrier word suggester. |
| `crates/idtm-editor` | Cluster-safe UTF-8 `ropey` text engine, undo/redo transaction log, Unicode & instruction-class find/replace, and editor state management. |
| `crates/idtm-studio` | Native desktop IDE built with `iced`, `wgpu`, and `cosmic-text` (HarfRust OpenType `GSUB`/`GPOS` shaping) bundling SIL OFL 1.1 *Alcarin Tengwar* fonts. |

## Documentation

Full language, font, and IDE documentation lives in `docs/`:
- `docs/getting-started.md`
- `docs/instruction-reference.md`
- `docs/tengwar-reference.md`
- `docs/writing-programs.md`
- `docs/interpreter-internals.md`
- `docs/known-limitations.md`

## License

MIT License (code) + SIL Open Font License 1.1 (`assets/fonts/AlcarinTengwar-*.ttf` by Toshi Omagari).
