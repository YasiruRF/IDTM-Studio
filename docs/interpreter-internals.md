# IDTM Studio — Interpreter & Toolchain Internals

IDTM Studio's toolchain is structured as a multi-crate pure-Rust workspace with strict separation between syntax, runtime semantics, autocomplete intelligence, editor buffer management, and `wgpu` UI rendering.

---

## 1. Seven-Module Virtual Machine (`crates/idtm-vm`)

Per architectural specification, `idtm-vm` is partitioned into seven isolated subsystems:

1. **`parser_bridge`** — Invokes `idtm_core::parse_program_with_mode`, enforcing zero static `Error` diagnostics (`E001`/`E002` unmatched loop curls) prior to execution.
2. **`decoder`** — Lowers `ParsedProgram` into `Vec<RuntimeInstruction>`. Every slot preserves `base_tengwa`, `original_kind`, `current_kind`, `mutation_count`, `matching_loop_peer`, and UTF-8 `Span` so the IDE can render live runtime "Meltdown" diffs without mutating the editor's source rope.
3. **`memory`** —
   - `Cell`: Enforces strict mutual exclusion (`char_slot: CellChar`, `int_slot: i128`) and the verbatim 90-state character cycling ring.
   - `InfiniteMemory`: Backed by `HashMap<SparseCoord, Cell>`, where `SparseCoord` wraps a canonical `BTreeMap<i128, i128>` that strips zero-valued axes. Unvisited or zeroed coordinates consume zero memory, supporting arbitrary dimension indices (`d0`, `d1`, `d5000`, …) up to a configurable non-zero cell cap (`65,536` by default).
4. **`pointer`** — Tracks `active_dimension: i128` and `coord: SparseCoord`, enforcing the active `BoundsPolicy` (`StrictNonNegative`, `ClampAtZero`, or `SignedUnbounded`).
5. **`engine`** — Steppable state machine (`VirtualMachine`) supporting single-stepping (`step`), frame-budgeted non-blocking GUI execution (`run_slice(512)`), synchronous batch execution (`run_to_completion`), configurable `max_steps` (`250,000` default) against infinite loops, and a bounded `VecDeque<StepRecord>` execution trace.
6. **`io`** — `IoBus` and `InputValue::parse_prompt_entry`. When execution reaches `ԑ` (`Input`) with an empty queue, the VM transitions cleanly into `VmStatus::AwaitingInput` without advancing `IP` or triggering premature entropy until the user submits input in the console.
7. **`entropy`** — `EntropyEngine` backed by `ChaCha8Rng`. Supports `EntropyMode::Random` (canonical spec behavior), `EntropyMode::Seeded(u64)` (reproducible test & debug runs), and `EntropyMode::Frozen` (temporary debug override). Strictly enforces immunity for `NoOp`, `LoopStart` (`ˀ`), and `LoopEnd` (`ˁ`).

---

## 2. Editor & OpenType Shaping Pipeline (`crates/idtm-editor`, `crates/idtm-studio`)

- **Backing Store:** `ropey::Rope` UTF-8 text rope paired with a multi-level `UndoSnapshot` transaction ring (`256` states).
- **Cluster Segmentation (`EditorVisualGrid`):** Segments lines into `VisualCell` units where `1 base tengwa + N combining tehtar = 1 fixed-width visual cell`. Cursor movement (`Left`/`Right`/`Up`/`Down`/`Home`/`End`), mouse hit-testing, and selection snapping never split a multi-codepoint CSUR grapheme cluster.
- **HarfRust Shaping:** Every Tengwar glyph cell is drawn with `iced::widget::text::Shaping::Advanced` (`cosmic-text` + `rustybuzz`/`HarfRust`) against the embedded `Alcarin Tengwar` font so OpenType `GSUB` ligatures (`U+E04C U+E04C` → Doubled Left Curl, `U+E04A U+E04A` → Doubled Right Curl) and `GPOS` top/bottom anchors render accurately inside a disciplined monospaced grid.
