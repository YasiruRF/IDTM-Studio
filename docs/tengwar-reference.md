# Tengwar Unicode & CSUR Character Reference

Tolkien's **Tengwar** writing system is not yet assigned an official block by the Unicode Consortium. Modern digital Tengwar implementations standardize on the **ConScript Unicode Registry (CSUR) / UCSUR** Private Use Area range **`U+E000–U+E07F`**.

IDTM Studio bundles **Alcarin Tengwar** (`Regular` and `Bold`, SIL Open Font License 1.1, designed by Toshi Omagari) and shapes every grapheme cluster using **HarfRust** (`cosmic-text` `Shaping::Advanced`), guaranteeing accurate OpenType `GSUB` ligatures and `GPOS` mark-to-base anchor placement across Windows, macOS, and Linux.

---

## 1. Base Tengwar Carriers (`U+E000–U+E03D`)

All base *tengwar* are semantically equivalent in IDTM: without an attached *tehta* they act as `NOP` comments; with an attached *tehta* they host that instruction.

### Carriers
| Codepoint | Name | Autocomplete Slug / Aliases | Role |
| :---: | :--- | :--- | :--- |
| `U+E02E` | *Telco* (Short Carrier) | `telco`, `carrier`, `short-carrier` | Default neutral stem for standalone *tehtar* |
| `U+E02C` | *Ára* (Long Carrier) | `ara`, `long-carrier` | Extended carrier stem |
| `U+E034` | Ligating Short Carrier | `ligating-carrier` | Connecting short carrier |

### Classical Primary Matrix (*Téma I–IV* × *Tyeller 1–6*)
| Grade (*Tyelle*) | Téma I (*Tincotéma*) | Téma II (*Parmatéma*) | Téma III (*Calmatéma*) | Téma IV (*Quessetéma*) |
| :--- | :--- | :--- | :--- | :--- |
| **1. Voiceless Stops** | `U+E000` *Tinco* (`tinco`) | `U+E001` *Parma* (`parma`) | `U+E002` *Calma* (`calma`) | `U+E003` *Quesse* (`quesse`) |
| **2. Voiced / Nasalized** | `U+E004` *Ando* (`ando`) | `U+E005` *Umbar* (`umbar`) | `U+E006` *Anga* (`anga`) | `U+E007` *Ungwe* (`ungwe`) |
| **3. Voiceless Fricatives** | `U+E008` *Thúle* (`thule`) | `U+E009` *Formen* (`formen`) | `U+E00A` *Harma* (`harma`) | `U+E00B` *Hwesta* (`hwesta`) |
| **4. Voiced Fricatives / NT** | `U+E00C` *Anto* (`anto`) | `U+E00D` *Ampa* (`ampa`) | `U+E00E` *Anca* (`anca`) | `U+E00F` *Unque* (`unque`) |
| **5. Nasals** | `U+E010` *Númen* (`numen`) | `U+E011` *Malta* (`malta`) | `U+E012` *Noldo* (`noldo`) | `U+E013` *Nwalme* (`nwalme`) |
| **6. Approximants** | `U+E014` *Óre* (`ore`) | `U+E015` *Vala* (`vala`) | `U+E016` *Anna* (`anna`) | `U+E017` *Vilya* (`vilya`) |

### Additional & Extended Letters
- **Extended Grades (`U+E018–U+E01F`):** `ext-tinco` (`U+E018`) through `ext-ungwe` (`U+E01F`).
- **Additional Letters (`U+E020–U+E02D`):**
  - `U+E020` *Rómen* (`romen`), `U+E021` *Arda* (`arda`), `U+E022` *Lambe* (`lambe`), `U+E023` *Alda* (`alda`)
  - `U+E024` *Silme* (`silme`), `U+E025` *Silme Nuquerna* (`silme-nuquerna`), `U+E026` *Áre / Esse* (`esse`), `U+E027` *Esse Nuquerna* (`esse-nuquerna`)
  - `U+E028` *Hyarmen* (`hyarmen`), `U+E029` *Hwesta Sindarinwa* (`hwesta-sindarinwa`), `U+E02A` *Yanta* (`yanta`), `U+E02B` *Úre* (`ure`), `U+E02D` *Halla* (`halla`)
- **Tengwar Punctuation (`U+E060–U+E06F`):** *Pusta* (`U+E060`), *Double Pusta* (`U+E061`), *Triple Pusta* (`U+E062`), etc. Treated by IDTM Studio as non-executing punctuation tokens.

---

## 2. Font Engineering Notes & Cross-Font Compatibility

During architecture verification, three major CSUR font incompatibilities were identified and solved in `idtm-core`:

1. **Distinct Chevron (`^`) vs. Three-Dots (`...`) Codepoints:**
   - In standard Elvish typography, three dots above and a circumflex/chevron above are often stylistic alternates of the same `/a/` *tehta*. IDTM requires both simultaneously (`^` = `DIM+`, `...` = `DIM-`).
   - IDTM Studio encodes `...` as `U+E040` (`THREE DOTS ABOVE`) and `^` as `U+E055` (`YANTA ABOVE`, whose outline in *Alcarin Tengwar* is a true chevron apex above the stem).
2. **Verified Left vs. Right Curl Orientation (`ˀ` vs `ˁ`):**
   - Verified directly against SVG outlines in *Alcarin Tengwar*: `U+E04C` curls leftward (`ˀ`, `LoopStart`) and `U+E04A` curls rightward (`ˁ`, `LoopEnd`).
3. **Doubled Curls (`з` Output and `ԑ` Input):**
   - In *Alcarin Tengwar*, `U+E04E` and `U+E04F` are reassigned to *Ring* and *Wave*, while doubled curls are shaped via OpenType `GSUB` ligatures **`U+E04C U+E04C`** (`leftcurl_leftcurl-teng`, `з`) and **`U+E04A U+E04A`** (`rightcurl_rightcurl-teng`, `ԑ`).
   - For interoperability with external FreeTengwar CSUR files (*Tengwar Telcontar*, *FreeMonoTengwar*), `idtm-core`'s lexer transparently accepts **both** the two-mark ligature sequences (`U+E04C U+E04C` / `U+E04A U+E04A`) **and** FreeTengwar's single-codepoint `U+E04F` / `U+E04E` encodings, as well as doubled single dots (`U+E044 U+E044`) and doubled single acutes (`U+E046 U+E046`).
