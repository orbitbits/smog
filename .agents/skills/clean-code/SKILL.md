---
name: clean-code
description: Readable and simple code for Smog, in Rust and in shell scripts - names, functions, comments, duplication and simplicity. Use when writing or reviewing code, scripts or the Makefile.
---

# Clean code

Write for the person who will change this in a year, in a hurry.

## Names

- Say what it is or does in the domain: `passes`, `mount_point`, `is_read_only`.
- Avoid `data`, `info`, `tmp2`, `process2` and abbreviations.
- The name of a function that destroys something says so.

## Functions

- One job, one level of detail. If the description needs "and", consider two.
- The normal path stays at the left margin; errors leave early.
- Many parameters are a sign that a struct with names is missing.
- Deciding and acting are separate: compute what to destroy, show it, destroy it.
- Do not split a function only because of its size. Split when the part has a good
  name.

## Comments

- Explain why: a kernel behavior, a race, a limit. The code already says what.
- Update or remove a comment together with the code it describes.
- No commented code, banners or history. Git keeps the history.

## Simplicity

- Solve today's problem. No option, layer or configuration "for the future".
- Two similar lines are fine. Remove duplication when it is the same rule and would
  have to change together.
- The standard library first, then what the project already uses.
- Prefer deleting code to adding code.

## Shell scripts

- `#!/usr/bin/env sh` with `set -eu`, or `bash` with `set -euo pipefail`.
- Quote every variable. Use `mktemp` for temporary files.
- `tools/linux.sh` is piped into `sh`: POSIX only, everything inside functions, and
  `main "$@"` on the last line. The website downloads it from `main` at build time,
  so a change is published without a release.
- Logic lives in `tools/scripts/` or `packaging/`; the Makefile and the workflows
  call it, so that it also runs locally.
- `make lint-scripts` must pass.
