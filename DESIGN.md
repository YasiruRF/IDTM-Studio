# Design System — IDTM Studio (Full-Window Aged Vellum Scroll)

## 1. Visual World & Physical Metaphor
The OS window **is the scroll**: a borderless, transparent window (`decorations(false)`, `transparent(true)`) on which `scroll.rs::ScrollFrame` paints a torn, foxed, coffee-stained parchment sheet (`PARCH #E9D7AE`) strung between two turned-wood rollers with gilt finials. The top roller carries the engraved title and the gilt minimise/close knobs; dragging either roller moves the window, double-clicking maximises.

### Motion (scroll.rs)
- **Unroll on open:** rollers start touching at mid-window and part over 1.25 s (timeline starts on the first rendered frame), grain lines turn with the travel.
- **Ink burns in:** the whole body, and every panel (guide, symbols drawer, inspector, output, find bar), is stacked under a `Veil`: a noise-ordered ember front with a charred rim, smoky feathered cover and golden motes that swirl in and ignite (appear) or rise as ash (vanish). Panels stay mounted until their vanish finishes (`Fade`); reversing mid-way continues from the current reveal.
- **Close:** ink crumbles (0.8 s), the scroll rolls shut (0.9 s), then the window closes. OS close requests take the same path.
- All of it is stateless per frame; `window::frames()` is only subscribed while something animates.

## 2. Color Palette (`crates/idtm-studio/src/theme.rs`)
- **Continuous Vellum Surface:**
  - `BG_EDITOR`: `#F4EAD2` (unified aged vellum across header, guide, editor, and output)
  - `BG_GUTTER`: `#EDE1C5` (aged left line-number margin with double-ruled crimson rubrication)
  - `BG_PANEL`: `#EFE3C8` (subtle recessed vellum for collapsible drawers)
- **Ink & Accents:**
  - `TEXT_PRIMARY`: `#251B13` (iron-gall sepia ink)
  - `TEXT_SECONDARY`: `#544232` (warm umber)
  - `TEXT_DIM`: `#7E6954` (faded ink)
  - `ACCENT_WAX`: `#8B2A20` (crimson wax-seal `▶ Run` button & section headings)
  - `ACCENT_GOLD`: `#744D16` (antique gold)
  - `BORDER_SUBTLE`: `#C4B08B` / `BORDER_BRONZE`: `#94713F`
- **Manuscript Syntax Ink (`syntax_color`):**
  - Control Flow: `#8B2A20` (Rubric Crimson)
  - Dimensional Shift: `#245076` (Lapis Ink)
  - Pointer Motion: `#2B623E` (Forest Verdigris)
  - Integer Op: `#8A411A` (Burnt Sienna)
  - Character Op: `#603173` (Tyrian Purple)
  - Input/Output: `#1B6165` (Sea-Teal)
  - Commentary (`NoOp`): `#463628` (Iron-Gall Ink)

## 3. Layout & Progressive Disclosure
- **Full-Window Scroll (`Length::Fill`):** The OS window itself is the vellum sheet from edge to edge.
- **Single-Line Ink Header:** `IDTM` Tengwar mark, ink-link file actions (`New`, `Open…`, `Save`), crimson wax-seal **`▶ Run`** + `↺ Reset`, and `Guide` / `Symbols` / `Advanced` toggles.
- **Plain-English Guide (`view_guide_scroll`):** Unboxed editorial prose directly on the vellum, an inline colored-ink key, and 5 one-click example links.
- **Under-Cursor Marginalia & Unboxed Output:** Plain-English under-cursor explanation and unboxed `Output` section at the bottom of the scroll.
- **`Advanced` Toggle:** Reveals Undo/Redo/Find, the 3-tab Symbol/Carrier/File sidebar, the 3-card VM/2D-Tensor Inspector, and the 3-tab Diagnostics/Execution History console.
