# Product

<!-- impeccable:product-schema 1 -->

## Platform

native desktop (Rust / `iced` 0.13 + `wgpu` + `cosmic-text`)

## Users

- **Learners & Explorers:** People curious about IDTM (Infinite Dimensional Tengwar Meltdown) who want to understand what the Tengwar marks do, run examples, and write simple programs without deciphering dense IDE jargon.
- **Esoteric Language Programmers:** Authors writing, disguising, and debugging real CSUR Tengwar IDTM programs with full VM inspection, entropy meltdown tracking, and dimensional memory visualization.

## Product Purpose

IDTM Studio is a standalone desktop IDE and visual virtual machine for **Infinite Dimensional Tengwar Meltdown (IDTM)**—an esoteric programming language written in J.R.R. Tolkien's Tengwar script where base letters (*tengwar*) carry no operational weight and diacritical marks (*tehtar*) encode instructions across an infinite-dimensional memory tensor.

Success means a first-time user can open the app, immediately understand how IDTM works in plain English, run or modify an example scroll within seconds, and—when ready—unlock full VM/tensor inspection tools.

## Positioning

Unlike themed fantasy text editors that paint English keywords in a decorative font, IDTM Studio edits, shapes, highlights, and executes real Unicode CSUR/UCSUR Tengwar (`U+E000–U+E07F`) with bundled *Alcarin Tengwar* OpenType `GSUB`/`GPOS` fonts, a 4-mode Tengwar autocomplete engine, and a 7-module virtual machine with runtime entropy meltdown.

## Operating Context

- Desktop window (`idtm-studio` binary) with zero external runtime dependencies.
- Bundled *Alcarin Tengwar* Regular & Bold fonts (SIL OFL 1.1) and 5 verified `.idtm` example programs.

## Capabilities and Constraints

- **Must preserve:** Cluster-safe UTF-8 Tengwar editing, 4-mode autocomplete (`/command`, `tengwa:op`, `@prose`, post-carrier *tehta*), all 13 IDTM instruction forms, 48+ CSUR base *tengwar*, 7-module VM execution (`Run`, `Pause`, `Step`, `Stop`, `Reset`), interactive `Input`/`Output`, 2D tensor slice viewer, entropy/bounds configuration, Find/Replace, and file open/save.
- **Must simplify:** Default view must be minimal, approachable, and self-explanatory in plain English, tucking advanced VM/carrier/diagnostic panels behind an explicit `Advanced` toggle.

## Brand Commitments

- **Aesthetic:** Tolkien Middle-earth physical scroll — warm aged parchment, iron-gall sepia ink, rubrication/wax-seal crimson, tarnished brass/gold, and turned wooden scroll rollers.
- **Language:** Plain, friendly English for all default controls and the built-in Guide.

## Evidence on Hand

- `crates/idtm-core`, `crates/idtm-vm`, `crates/idtm-complete`, `crates/idtm-editor`, `crates/idtm-studio`
- `assets/fonts/AlcarinTengwar-Regular.ttf`, `assets/fonts/AlcarinTengwar-Bold.ttf`
- `crates/idtm-studio/src/examples.rs` (5 verified examples)

## Product Principles

1. **Clarity before cleverness:** Every default control and instruction hint speaks plain English.
2. **The scroll is the interface:** The workspace looks, feels, and flows like an unrolled parchment scroll on a wooden desk, not a dark-mode corporate IDE.
3. **Progressive disclosure:** Beginners see only Guide, Symbols, Scroll Editor, Run/Reset, and Output; power users can reveal all VM & tensor tools with one click.
4. **Authentic Tengwar craft:** Real CSUR OpenType shaping and prose-disguise ergonomics remain first-class.
