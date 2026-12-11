# Specification Ambiguities & Known Limitations

Tom Price-Nicholson's 2014 specification (`https://esolangs.org/wiki/IDTM`) was historically unimplemented and leaves several edge cases underspecified. Rather than silently inventing language rules, IDTM Studio documents every ambiguity explicitly and exposes configurable execution profiles where appropriate.

---

## 1. Documented Specification Ambiguities & How IDTM Studio Resolves Them

| # | Ambiguity in 2014 Wiki Specification | Default Behaviour in IDTM Studio | Configurable Alternative |
| :- | :--- | :--- | :--- |
| 1 | **Multi-Dimensional Array Topology:** Does `^` (`DIM+`) move along an axis of a true infinite-dimensional tensor $(c_0, c_1, c_2, \dots)$, or switch to an unrelated 1D tape `(d, pos)`? | **True Infinite-Dimensional Tensor (`SparseCoord`)**, matching IDTM's name and its parent language *Dimensions*. Origin `(0, 0, …)` is shared across all axes. | N/A (canonical tensor model) |
| 2 | **Lower-Bound Underflow (`< 0`):** Dimensions and cells are labeled `0 to ∞`. What happens when executing `_` (`PTR-`) at coordinate `0` or `...` (`DIM-`) at dimension `0`? | **`StrictNonNegative`:** Halts cleanly with `PointerError::CoordinateUnderflow` or `DimensionUnderflow`. | Toggleable in the Inspector panel to **`ClampAtZero`** or **`SignedUnbounded` (`-∞..∞`)**. |
| 3 | **Nested Loops (`ˀ` and `ˁ`):** The wiki prose says *"next `ˁ`"* and *"most recent `ˀ`"*, which if taken literally precludes nested loops. | **`LoopMatchMode::Balanced`:** Standard balanced bracket matching supporting nested loops. | `LoopMatchMode::FlatNearest` is implemented in `idtm-core` for literal non-nesting comparisons. |
| 4 | **Multiple Tehtar Stacked on One Base Tengwa:** Natural Tengwar allows an above-mark and a below-mark on one letter, whereas IDTM defines 13 discrete variations per *tengwa*. | Decodes the primary *tehta* and emits static warning **`W002`** identifying any extra stacked mark(s). | Use one *tehta* per base *tengwa* for unambiguous IDTM code. |
| 5 | **Input Parsing (`ԑ`):** *"input the first char or int value given"*. How are integers distinguished from characters? | Signed integer strings (`"42"`, `"-7"`, `"0"`) parse as `int` (note digits `'0'..'9'` are absent from IDTM's 90-state char ring!). Non-numeric characters in the 89-char table parse as `char`. | Characters outside the spec's 89-character ring return a clear `InputParseError::UnsupportedCharacter`. |
| 6 | **Entropy Distribution & Intro vs. Spec Section:** The article intro mentions *"data decays over time"*, while the normative **Entropy** section specifies **post-execution instruction mutation** (`NoOp`, `ˀ`, `ˁ` immune; self-mutation allowed). | Implements the normative **Entropy** section strictly using uniform `1/10` discrete selection over the 10 mutable instructions via `ChaCha8Rng`. | **Seeded** (`u64`) and **Frozen** modes available in the Inspector for deterministic debugging. |

---

## 2. Current IDE & Font Limitations

1. **Unicode Private Use Area (`U+E000–U+E07F`) Portability:**
   - `.idtm` files are saved as standard BOM-free UTF-8 using CSUR codepoints. Viewing `.idtm` files in external text editors (such as Notepad or VS Code) will display placeholder boxes unless a CSUR-compliant Tengwar font (*Alcarin Tengwar*, *FreeMonoTengwar*, *Tengwar Telcontar*, or *Fairfax HD*) is configured in that external editor.
2. **Doubled-Curl CSUR Dialect Variance:**
   - *Alcarin Tengwar* encodes doubled curls via OpenType ligatures (`U+E04C U+E04C` and `U+E04A U+E04A`), whereas older *FreeTengwar* fonts also assign `U+E04F` and `U+E04E`. IDTM Studio **parses both** seamlessly and **writes canonical `U+E04C U+E04C` / `U+E04A U+E04A`** so bundled OpenType shaping renders properly out of the box.
3. **Integer Precision:**
   - Cell integers and axis coordinates use signed 128-bit integers (`i128`, range $\approx \pm 1.7 \times 10^{38}$) with saturating arithmetic at `i128::MIN`/`MAX` rather than heap-allocated big integers, keeping single-step execution allocation-free and fast.
