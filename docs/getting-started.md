# Getting Started with IDTM Studio

**IDTM Studio** is a standalone, 100% pure-Rust desktop IDE and virtual machine for **Infinite Dimensional Tengwar Meltdown (IDTM)**, the 2014 esoteric programming language by Tom Price-Nicholson written in J.R.R. Tolkien's **Tengwar** script.

Unlike themed fantasy editors that merely paint English keywords in a decorative typeface, **IDTM Studio** edits, parses, highlights, inspects, and executes real Unicode **CSUR/UCSUR Tengwar** characters (`U+E000–U+E07F`) and their combining diacritical marks (*tehtar*).

---

## 1. Prerequisites & Building from Source

IDTM Studio is implemented entirely in Rust (Cargo workspace, no Node.js, Electron, Tauri WebView, or Python dependencies). Both *Alcarin Tengwar* OpenType fonts (`Regular` and `Bold`, SIL OFL 1.1) are compiled directly into the binary, so **no OS font installation or keyboard layout setup is required**.

### Build & Run
```powershell
# Run the full workspace unit & VM verification test suite
cargo test --workspace

# Launch the IDTM Studio desktop IDE
cargo run -p idtm-studio --release
```

---

## 2. Tour of the Workspace

When IDTM Studio launches, it opens with a verified example program (`01_star_greeting.idtm`) loaded into a five-zone developer layout:

1. **Top Command Bar**
   - **File Operations:** `New` (`Ctrl+N`), `Open…` (`Ctrl+O`), `Folder…`, `Save` (`Ctrl+S`), `Save As…` (`Ctrl+Shift+S`).
   - **Editor Operations:** `Undo` (`Ctrl+Z`), `Redo` (`Ctrl+Y` / `Ctrl+Shift+Z`), `Find` (`Ctrl+F`), `Complete` (`Ctrl+Space`).
   - **Execution Controls:** `▶ Run` (`F5`), `⏸ Pause`, `⏭ Step` (`F10`), `⏹ Stop`, `↺ Reset`.
   - **Panel Toggles:** Show/hide the Left `Palette`, Right `Inspector`, or Bottom `Console`.
2. **Left Sidebar (`Tehtar Ops` · `Tengwar` · `Files & Examples`)**
   - **Tehtar Ops:** All 13 IDTM syntactic forms grouped by instruction category with large OpenType-shaped glyphs. Click **Insert Cluster** to insert a full `(carrier + tehta)` instruction, or **Apply Tehta to Prev** to modify the base *tengwa* immediately before your cursor.
   - **Tengwar:** Browse all base *tengwar* across *Téma I–IV*, *Carriers*, *Additional*, and *Extended* grades. Insert unmarked comment letters or click **Use Carrier** to pin any letter as your active default carrier.
   - **Files & Examples:** One-click loader for the 5 verified `.idtm` example programs, workspace folder `.idtm` file browser, and persisted recent files.
3. **Center Monospace-Cell Tengwar Editor & Dedicated Autocomplete**
   - Renders every `(base_tengwa + combining_tehta)` cluster inside an exact fixed-width monospace grid cell using HarfRust (`cosmic-text` `Shaping::Advanced`) for genuine OpenType `GSUB`/`GPOS` diacritic placement.
   - Includes a live floating **4-Mode Autocomplete Popup** (`/command` mnemonics, `tengwa:op` chords, `@word` Elvish prose carriers, and post-carrier *tehta* completion).
4. **Right Sidebar (`Instruction Inspector & Dimensional Visualiser`)**
   - **Instruction Inspector:** Displays the exact CSUR carrier name, combining *tehta* codepoints, wiping behavior, entropy immunity, loop jump target, and live runtime mutation status for the glyph under the caret.
   - **Execution & Entropy Profile:** Live step counter, instruction pointer (`IP`), active dimension `d`, sparse coordinate vector, current dual-type cell state, and profile toggles (`Live` / `Seeded` / `Frozen` Entropy; `Strict` / `Clamped` / `Signed` Bounds).
   - **Dimensional Memory Slice:** Interactive 2D plane slice viewer (`dX × dY`) across the infinite-dimensional tensor, plus a live list of all allocated non-zero coordinates across all dimensions.
5. **Bottom Console (`Program Output & Input` · `Execution & Meltdown History` · `Diagnostics`)**
   - Displays program output, provides an interactive prompt whenever execution hits `ԑ` (`Input`), logs step-by-step execution and post-instruction *tehta* meltdowns, and lists clickable static diagnostics (`E001`/`E002`, `W001`–`W003`, `I001`).

---

## 3. Keyboard Shortcuts Quick Reference

| Shortcut | Action |
| :--- | :--- |
| `Ctrl+N` / `Ctrl+O` / `Ctrl+S` | New buffer / Open `.idtm` file / Save UTF-8 `.idtm` file |
| `Ctrl+Shift+S` | Save `.idtm` file as… |
| `Ctrl+Z` / `Ctrl+Y` (`Ctrl+Shift+Z`) | Undo / Redo |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` / `Ctrl+A` | Copy / Cut / Paste / Select All (preserves raw CSUR UTF-8) |
| `Ctrl+F` | Toggle Unicode & Instruction-Aware Find / Replace bar |
| `Ctrl+Space` | Open Dedicated IDTM Autocomplete explicitly |
| `Up` / `Down` / `Tab` or `Enter` / `Esc` | Navigate, accept, or dismiss Autocomplete suggestions |
| `Backspace` | Delete entire `(tengwa + tehta)` cluster before cursor |
| `Alt+Backspace` | **Peel Tehta Only** — removes the *tehta* while preserving the base *tengwa* |
| `F5` / `F10` | Run program / Single-step execution |
