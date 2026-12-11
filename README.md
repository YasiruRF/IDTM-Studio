# IDTM Studio

[![CI](https://github.com/YasiruRF/IDTM-Studio/actions/workflows/ci.yml/badge.svg)](https://github.com/YasiruRF/IDTM-Studio/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/YasiruRF/IDTM-Studio)](https://github.com/YasiruRF/IDTM-Studio/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-8B241C)](LICENSE)

![IDTM Studio: the parchment scroll IDE with the symbol palette and autocomplete open](docs/images/scroll.png)

**A dedicated, 100% pure-Rust standalone IDE, compiler frontend, and visual virtual machine for Infinite Dimensional Tengwar Meltdown (IDTM).**

IDTM is an esoteric programming language created by Tom Price-Nicholson (2014) (`https://esolangs.org/wiki/IDTM`) written directly in J.R.R. Tolkien's **Tengwar** writing system. Base letters (*tengwar*) carry no operational weight—serving as inline commentary or disguising executable logic as readable Elvish prose—while diacritical marks (*tehtar*) placed above or below them encode:
- Pointer navigation across a **countably infinite-dimensional memory tensor** (`0..∞` dimensions × `0..∞` cells)
- Mutually exclusive **dual-type (`char` / `int`) cell operations** with strict type-wiping semantics and a 90-state circular character ring
- Entropy-immune conditional loop delimiters (`ˀ` and `ˁ`)
- Dual-type Input (`ԑ`) and Output (`з`)
- Post-execution runtime **Entropy ("Meltdown")** that mutates executed instructions inside loops over time

---

## The scroll

The window is a scroll, not a box. It has no OS frame: a torn, stained parchment sheet hangs between two wooden rollers with gilt finials.

- **Opening:** the rollers part and the sheet unrolls, then the writing burns in.
- **Moving the window:** drag either roller. Double-click a roller to maximise. Minimise and close are the gilt knobs on the top roller.
- **Panels and popups** (Guide, Symbols, Advanced, Find, the autocomplete list) assemble from embers and crumble to ash. Anything that a layout change moves dissolves where it stands, then re-inks in its new place.
- **Closing:** the ink crumbles away and the scroll rolls shut.

![Panels burning in as the symbol palette opens](docs/images/ink-burn.png)

## Download

Windows x86_64 builds are on the [Releases page](https://github.com/YasiruRF/IDTM-Studio/releases/latest). Unzip and run `idtm-studio.exe`; no installer or runtime is needed. On other platforms, build from source (see Quick Start).

---

## Features

- **100% Pure-Rust Native Stack:** Built with `iced`, `wgpu`, `cosmic-text` (**HarfRust** OpenType `GSUB`/`GPOS` shaping), and `ropey` — zero Electron, zero Tauri/WebView, zero JavaScript or Python dependencies.
- **Bundled CSUR OpenType Typography:** Embeds *Alcarin Tengwar* (`Regular` & `Bold`, SIL OFL 1.1) directly into the binary with verified `U+E000–U+E07F` Private Use Area codepoints and mark-to-base anchor positioning.
- **Monospace-Cell Tengwar Code Editor:** Cluster-safe cursor movement, `Alt+Backspace` *tehta*-peeling, syntax highlighting by verified IDTM instruction class, multi-level undo/redo, clipboard support, and both UTF-8 literal and carrier-preserving instruction Find/Replace.
- **Dedicated 4-Mode Autocomplete Engine (`idtm-complete`):**
  1. **Slash Mnemonics:** `/int+`, `/int-`, `/char+`, `/char-`, `/fwd`, `/back`, `/dim+`, `/dim-`, `/loop`, `/end`, `/loop-pair`, `/out`, `/in`, `/echo`
  2. **Carrier + Operation Chords:** `tinco:int+`, `parma:out`, `lambe:fwd`, `silme:char+`
  3. **Context-Aware Tehta Predictor:** Prioritizes `ˁ` loop closures when inside open `ˀ` blocks and warns before dual-type cell wipes
  4. **Elvish Prose-Disguise Composer:** `@elen`, `@namarie`, `@alcarin`, `@mithrandir`, plus live Roman-to-Tengwar prose carrier transliteration
- **Categorized Tengwar & Tehtar Symbol Palette:** Browse all 13 instruction forms and 48+ CSUR base *tengwar* organized by category and *téma*, with one-click cluster insertion or *tehta* attachment.
- **7-Module Virtual Machine & Execution Visualiser (`idtm-vm`):**
  - Run (`F5`), Pause, Single-Step (`F10`), Stop, and Reset
  - Interactive 2D plane slice viewer (`dX × dY`) across the sparse infinite-dimensional memory tensor
  - Live **Entropy Meltdown** badges showing runtime *tehta* mutations directly on editor cells and in the execution trace
  - Configurable execution profiles (`Live` / `Seeded` / `Frozen` Entropy; `Strict 0..∞` / `Clamped` / `Signed` Bounds)

---

## Crate Architecture

| Crate | Description |
| :--- | :--- |
| `crates/idtm-core` | CSUR/UCSUR (`U+E000–U+E07F`) Tengwar & Tehtar registry, 90-state character ring, grapheme lexer, lossless CST parser, and static diagnostics (`E001`/`E002`, `W001`–`W003`, `I001`). |
| `crates/idtm-vm` | 7-module interpreter: `parser_bridge`, `decoder`, `memory` (sparse infinite-D tensor + dual-type cell), `pointer`, `engine`, `io`, and `entropy` (`ChaCha8Rng`). |
| `crates/idtm-complete` | Dedicated 4-mode Tengwar autocomplete, chord composer, loop-context predictor, and Elvish prose-disguise engine. |
| `crates/idtm-editor` | Cluster-safe UTF-8 `ropey::Rope` document buffer, fixed-cell visual grid, undo/redo history, and carrier-preserving search/replace. |
| `crates/idtm-studio` | Native desktop IDE, custom `wgpu` Tengwar editor canvas, floating autocomplete overlay, symbol palette, and dimensional visualiser. |

---

## Quick Start

```powershell
# Run all compiler, VM, autocomplete, editor, and verified-example tests
cargo test --workspace

# Launch IDTM Studio
cargo run -p idtm-studio --release
```

---

## Documentation

- [Getting Started Guide](docs/getting-started.md)
- [Verified IDTM Instruction Reference](docs/instruction-reference.md)
- [Tengwar CSUR Character & Font Reference](docs/tengwar-reference.md)
- [How to Write an IDTM Program](docs/writing-programs.md)
- [Interpreter & Editor Internals](docs/interpreter-internals.md)
- [Specification Ambiguities & Known Limitations](docs/known-limitations.md)

## Verified Example Programs

Bundled in the IDE and written to `examples/`:
- `examples/01_star_greeting.idtm` — Linear entropy-immune `"Hi!"` greeting disguised on Quenya prose carriers
- `examples/02_dimensional_tensor.idtm` — 3D axis navigation (`d0 → d1 → d2 → origin`) outputting `"X73X"`
- `examples/03_type_wiping.idtm` — Dual-type integer/character mutual exclusion proof outputting `"4b1"`
- `examples/04_interactive_io.idtm` — Interactive `ԑ` input & arithmetic echo
- `examples/05_entropy_meltdown.idtm` — Loop countdown (`ˀ … ˁ`) showcasing post-instruction runtime *tehta* decay

---

## Contributing

Issues and pull requests are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md), the [Code of Conduct](CODE_OF_CONDUCT.md) and the [security policy](SECURITY.md). Changes are listed in the [CHANGELOG](CHANGELOG.md).

## License

- Source code: [MIT License](LICENSE). Third-party notices: [NOTICE](NOTICE).
- Bundled Tengwar fonts (`assets/fonts/AlcarinTengwar-*.ttf`): Designed by Toshi Omagari under the [SIL Open Font License 1.1](assets/fonts/OFL.txt)
