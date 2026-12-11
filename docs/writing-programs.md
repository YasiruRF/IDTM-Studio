# How to Write an IDTM Program

Writing an IDTM program combines multi-dimensional array programming with Tengwar calligraphy and careful management of runtime **Entropy**.

---

## 1. Inputting Tengwar Without an OS Keyboard Layout

IDTM Studio provides **four fast ways** to write pure CSUR Tengwar UTF-8 source code:

1. **Slash Mnemonic Autocomplete (`/command`):**
   - Type `/` followed by an instruction mnemonic directly in the editor:
     - `/int+`, `/int-` — Increment / decrement cell integer
     - `/char+`, `/char-` — Cycle cell character along the 90-state ring
     - `/fwd`, `/back` — Move pointer forward / backward along the active dimension
     - `/dim+`, `/dim-` — Shift active movement dimension up / down
     - `/loop`, `/end`, `/loop-pair` — Insert loop delimiters (or a matched `ˀ … ˁ` pair with caret placed inside!)
     - `/out`, `/in`, `/echo` — Output, Input, or Read-and-Echo idiom
   - Press `Tab` or `Enter` to splice the pure Tengwar glyph into the buffer.
2. **Carrier + Operation Chords (`tengwa:op`):**
   - Want your instruction hosted on a specific Tengwar consonant rather than *Telco*? Type `tinco:int+`, `parma:out`, `lambe:fwd`, or `silme:char+` and press `Tab`/`Enter`!
3. **Elvish Prose Disguise (`@word` or Roman Transliteration):**
   - Type `@elen`, `@namarie`, `@alcarin`, `@mithrandir`, or any Roman word to insert unmarked Tengwar prose skeletons (`NOP` comments), then move your cursor after any letter and press `Ctrl+Space` (or click **Apply Tehta to Prev** in the left Symbol Palette) to attach executable *tehtar* onto those letters!
4. **Visual Symbol Palette:**
   - Browse the left sidebar's **Tehtar Ops** and **Tengwar** tabs to inspect and insert any glyph with a single click.

---

## 2. Programming Idioms & Patterns

### Pattern A: Synthesizing Characters Shortest-Path Around the 90-State Ring
Because the character ring is circular (`0..=89`), high-index punctuation is faster to reach by **decrementing** (`/` above, `/char-`) from `(empty)` (`0`) than incrementing from `0`:
- `'a'` (index `1`): `1 × /char+`
- `' '` (space, index `27`): `27 × /char+`
- `'A'` (index `28`): `28 × /char+`
- `'!'` (index `56`): Only `90 - 56 = 34 × /char-` (versus `56 × /char+`)!
- `'¦'` (index `89`): Only `1 × /char-`!

### Pattern B: Switching a Cell Between Character and Integer Modes
Remember IDTM's **Dual-Type Wiping Rule**:
- If a cell currently holds `'a'` and you execute `/int+` (`..` above), `'a'` is immediately wiped to `(empty)` and `int` becomes `1`.
- If a cell holds `int 42` and you execute `/char+` (`.` above), `42` is immediately wiped to `0` and `char` becomes `'a'`.
- Therefore, to reset a non-empty character cell back to integer `0` without moving the pointer, execute `/int+` followed by `/int-` (`..` then `//` above).

### Pattern C: Navigating the Infinite-Dimensional Tensor
- At startup, the pointer sits at the infinite origin `(0, 0, 0, …)` moving along **Dimension `0`** (`d0`).
- `/dim+` (`^` above) changes the *axis of motion* to `d1` **without changing the pointer's current position**—you are still at `(0, 0, 0, …)` until you execute `/fwd` (`..` under), which steps to `[d1:1]`!
- Use the **Dimensional Memory Slice** viewer on the right panel (`dX-`/`dX+`, `dY-`/`dY+`) to inspect any 2D plane through your infinite tensor.

### Pattern D: Designing Around Entropy ("Meltdown")
- **Deterministic Algorithms:** Unroll critical calculations into straight-line (loop-free) Tengwar prose! Because post-instruction mutation occurs *after* each instruction runs once, straight-line code never re-executes a mutated slot and is **100% deterministic**.
- **Controlled Meltdown Loops:** Any instruction inside `ˀ … ˁ` (except unmarked `NOP` carriers and inner `ˀ`/`ˁ` markers) mutates into a random mutable operation after every pass. To debug loop logic before enabling live entropy, switch the right-panel Entropy Profile to **Frozen (Debug Override)** or **Seeded (Deterministic)**.
