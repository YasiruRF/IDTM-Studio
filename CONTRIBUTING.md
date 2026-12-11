# Contributing to IDTM Studio

Thanks for helping. Bug reports, example programs, docs fixes and code are all welcome.

## Getting set up

You need a recent stable Rust toolchain (the workspace uses edition 2024).

```sh
cargo test --workspace          # compiler, VM, autocomplete, editor and example tests
cargo run -p idtm-studio --release
```

## Before you open a pull request

CI runs exactly these, on Windows and macOS. Run them locally first:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

- Keep pull requests focused: one fix or feature per PR.
- Add or update a test when you change behaviour in `idtm-core`, `idtm-vm`, `idtm-complete` or `idtm-editor`.
- New example programs go in `examples/` and must pass the verified-example test in `crates/idtm-studio/src/examples.rs`.
- UI changes: include a screenshot or short clip in the PR. The visual language is described in `DESIGN.md`.

## Where things live

| Path | What |
| :--- | :--- |
| `crates/idtm-core` | Tengwar registry, lexer, parser, diagnostics |
| `crates/idtm-vm` | Interpreter, memory tensor, entropy |
| `crates/idtm-complete` | Autocomplete engine |
| `crates/idtm-editor` | Rope buffer, undo/redo, search |
| `crates/idtm-studio` | The desktop app (`scroll.rs` holds the parchment window and ember transitions) |
| `docs/` | Language and internals documentation |

## Spec questions

IDTM's original description leaves some behaviour open. Decisions this project made are recorded in `docs/known-limitations.md`. If you think one is wrong, open an issue with a small `.idtm` program that shows the difference.

## License

By contributing you agree that your contributions are licensed under the MIT License (see `LICENSE`).
