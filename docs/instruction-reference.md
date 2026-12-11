# IDTM Verified Instruction Reference

Primary Language Specification: **Infinite Dimensional Tengwar Meltdown** by Tom Price-Nicholson (2014) — `https://esolangs.org/wiki/IDTM`.

---

## 1. Fundamental Syntax Rule

In IDTM, **base Tengwar letters carry zero operational meaning**. Any base *tengwa* (*tinco*, *parma*, *lambe*, *silme*, *telco*, etc.) acts purely as a carrier glyph, allowing programs to include comments or disguise executable algorithms as readable Tengwar prose.

Executable instructions are determined exclusively by the **tehta** (diacritical mark) attached above or below each base *tengwa*. There are **12 active tehtar** plus the **unmarked base tengwa**, yielding **13 syntactic forms**.

---

## 2. Complete 13-Form Instruction Table

| Mnemonic | Autocomplete Trigger | Esolangs Wiki Notation | Placement | CSUR Hex (`Alcarin Tengwar`) | Tengwar Diacritic Name | Verified Specification Behaviour | Dual-Type Wiping Side Effect | Entropy Mutable? |
| :--- | :--- | :---: | :---: | :--- | :--- | :--- | :--- | :---: |
| `NOP` | `/nop` | *(no tehtar)* | None | *(Base only)* | Unmarked *Tengwa* | No operation. Serves as inline commentary or prose disguise. | None | **Immune** |
| `PTR+` | `/fwd` | `..` *(under)* | Below | `U+E043` | *Unutixe 2* (Two Dots Below) | Increment pointer position by `1` cell in the active dimension. | None | Mutable |
| `PTR-` | `/back` | `_` *(under)* | Below | `U+E051` | *Doubler* (Horizontal Bar Below) | Decrement pointer position by `1` cell in the active dimension. | None | Mutable |
| `DIM+` | `/dim+` | `^` *(above)* | Above | `U+E055` | *Yanta-tehta* (Chevron Above) | Increment active dimension index (`d ← d + 1`). | None | Mutable |
| `DIM-` | `/dim-` | `...` *(above)* | Above | `U+E040` | *Amatixe 3* (Three Dots Above) | Decrement active dimension index (`d ← d - 1`). | None | Mutable |
| `CHR+` | `/char+` | `.` *(above)* | Above | `U+E044` | *Amatixe 1* (Single Dot Above) | Set `int` to `0`, then advance `char` 1 step forward in the 90-state character ring. | **Resets `int` to `0`** | Mutable |
| `CHR-` | `/char-` | `/` *(above)* | Above | `U+E046` | *Tecco / Andaith* (Acute Above) | Set `int` to `0`, then step `char` 1 position backward in the 90-state character ring. | **Resets `int` to `0`** | Mutable |
| `INT+` | `/int+` | `..` *(above)* | Above | `U+E042` | *Amatixe 2* (Two Dots Above) | Set `char` to `(empty)`, then increment `int` by `1`. | **Wipes `char` to `(empty)`** | Mutable |
| `INT-` | `/int-` | `//` *(above)* | Above | `U+E048` | *Double Tecco* (Double Acute Above) | Set `char` to `(empty)`, then decrement `int` by `1`. | **Wipes `char` to `(empty)`** | Mutable |
| `LOOP[` | `/loop` | `ˀ` *(above)* | Above | `U+E04C` | *Ú-tehta* (Left Curl Above) | Begin loop. If `char == (empty)` AND `int == 0`, jump to instruction after matching `ˁ`; else enter loop. | None | **Immune** |
| `]LOOP` | `/end` | `ˁ` *(above)* | Above | `U+E04A` | *Ó-tehta* (Right Curl Above) | End loop. Jump backward to matching `ˀ` to re-test loop condition. | None | **Immune** |
| `OUT` | `/out` | `з` *(above)* | Above | `U+E04C U+E04C` *(or `U+E04F`)* | Doubled Left Curl Above | If `char == (empty)`, output cell's `int` value; otherwise output cell's `char` value. | None | Mutable |
| `IN` | `/in` | `ԑ` *(above)* | Above | `U+E04A U+E04A` *(or `U+E04E`)* | Doubled Right Curl Above | Empty the cell (`char = (empty), int = 0`), prompt for input, and store first `char` or `int` provided. | **Empties cell first** | Mutable |

---

## 3. Dual-Type Cell Model & 90-State Character Cycling Ring

Every cell in IDTM's infinite-dimensional array begins at `char = (empty)` and `int = 0`. A cell cannot hold both a non-empty character and a non-zero integer simultaneously.

### Exact Character Cycling Order (`0..=89`)
Incrementing (`.` above) moves right; decrementing (`/` above) moves left, wrapping circularly between `(empty)` (`0`) and `'¦'` (`89`):

| Ring Indices | Characters |
| :--- | :--- |
| `0` | `(empty)` |
| `1 ..= 26` | `a b c d e f g h i j k l m n o p q r s t u v w x y z` |
| `27` | `' '` *(ASCII space, `U+0020`)* |
| `28 ..= 53` | `A B C D E F G H I J K L M N O P Q R S T U V W X Y Z` |
| `54 ..= 71` | `. , ! ? ( ) [ ] { } = + - * / \ % "` |
| `72 ..= 89` | `£ $ € ^ & _ : ; @ ' ~ # < > \| ¬ ` ¦` |

> **Important Specification Detail:** ASCII digits `'0'..'9'` are **not** present in the character cycling ring. Digits are output by storing integer values in a cell (`..` / `//` or integer input via `ԑ`) and invoking `OUT` (`з`) while `char` is `(empty)`.

---

## 4. Runtime Entropy ("Meltdown") Rules

1. Immediately **after** any mutable instruction executes, its runtime slot mutates into a uniformly chosen instruction from the **10 mutable instructions** (`PTR+`, `PTR-`, `DIM+`, `DIM-`, `CHR+`, `CHR-`, `INT+`, `INT-`, `OUT`, `IN`).
2. An instruction **may** mutate into itself (`1/10` probability).
3. Unmarked base *tengwar* (`NOP`), `ˀ` (`LOOP[`), and `ˁ` (`]LOOP`) **never mutate**, and mutable instructions **never mutate into them**.
4. Because mutation happens *after* execution, **loop-free programs are 100% immune to entropy** and produce identical output on every run.
5. Loops that execute repeatedly rapidly decay ("melt down") inside runtime memory while leaving the `.idtm` source file untouched.
