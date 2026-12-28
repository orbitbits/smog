---
name: testing
description: What to test in Smog and how - unit tests beside the code, tests of the real binary, safety tests and checks of packages. Use when adding behavior, fixing a bug or reviewing tests.
---

# Testing

| Where | What |
|---|---|
| `#[cfg(test)]` in the module | Rules in isolation: parsing, patterns, topology, refusals |
| `smog/tests/integration.rs` | The binary: files, folders, options |
| `smog/tests/safety.rs` | What must survive, failures, exit status, closed output, JSON |
| `smog/tests/test_env_vars.rs` | Environment variables |
| `packaging/check.sh` | Packages in clean containers |

Use the helpers in `smog/tests/common/mod.rs` to run the binary.

## Rules

- Each test creates its own `tempfile::tempdir()`. No fixed path, no HOME, no real
  trash, no device.
- Never run the binary with `--trash`: it reaches the trash of every volume mounted on
  the machine. Refusals of `/` and HOME are unit tests that destroy nothing.
- Test the result that matters: what is on disk, the exit status and the report. Not
  the text of a message that may change.
- A safety test puts something beside the target and proves that it is intact.
- Test the failure too: no permission, missing file, closed output, canceled.
- No `sleep` to wait for something. No dependence on order, time or number of CPUs.
- The name says the rule: `symlink_destinations_survive`.

## Bug fix

1. Reproduce it with a test and see it fail for the right reason.
2. Fix.
3. See it pass, then run `make check`.

One good test for each rule is better than ten variations of the same case.
