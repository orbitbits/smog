---
name: rust-idiomatic
description: Idiomatic Rust for Smog - ownership, error handling, types that prevent invalid states, iterators, modules and lints. Use when writing, reviewing or refactoring any .rs file.
---

# Idiomatic Rust

Edition 2024, Rust 1.94.1, 2 spaces. `cargo fmt` decides the format and Clippy
warnings are errors.

## Ownership

- Borrow in parameters: `&Path`, `&str`, `&[T]`. Take ownership only to keep the
  value.
- `clone()` is a decision, not a way to calm the compiler. Reorganize first.
- Paths are `Path` and `OsStr`, never `String`: file names may not be UTF-8. Convert
  only to show them (`printable`).
- Prefer returning a value to filling a `&mut` parameter. The `Report` is the
  exception.

## Errors

- `Result` with `?`. Say what failed and with what:
  `format!("cannot read the mount table: {err}")`.
- No `unwrap` or `expect` outside tests. When a value cannot be missing, let the type
  say it, or handle it with `let ... else`.
- `let _ = ...` on a `Result` only when the failure does not matter, with a comment
  that explains why.
- One bad file does not stop the others: record it in the report and go on.

## Types

- Enums instead of `bool` pairs or text: `WipeMode::Discard`, not `discard: true`.
- `match` without `_ =>` on our own enums, so that a new variant shows every place to
  review.
- Validate once and keep the result in a type, instead of repeating the check.
- `Option` for absence, never `0`, `-1` or an empty text.

## Flow

- `let ... else` and early return instead of nested `if`.
- Iterators when they read well; a `for` when there are side effects or `?` in the
  middle.
- `collect` only when the whole list is needed.

## Modules

- Private by default. `pub` needs a use in another module.
- `//!` at the top says what the module is for. `///` on functions whose contract is
  not obvious from the signature.
- No generic, trait, macro or lifetime parameter without a second real use.
- Constants with a name instead of loose numbers.

## Output

Always `println_safe!` and `eprintln_safe!`. `println!` panics when the reader
closes, which would stop in the middle of a wipe (`smog/src/output.rs`).
