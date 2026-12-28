# Smog - Agent Instructions

Smog is a Linux command line tool, written in Rust, that destroys data: it
overwrites and removes files, folders, the trash, free space and block devices.
A mistake here deletes something that nobody can recover. Correctness and safety
come before speed, elegance and new features.

License: GPL-3.0-only. The name and the logo are reserved (`TRADEMARK_POLICY.md`).

## Before any change

1. Read the code you are about to change and find every caller.
2. Load the skills of the table below.
3. Check `git status`. Changes that you did not make stay untouched.

| Change | Skill in `.agents/skills/` |
|---|---|
| Any change to existing code | `safe-change` |
| Any Rust code | `rust-idiomatic`, `clean-code` |
| Files, folders, links, trash, free space or devices | `destructive-operations` |
| `unsafe`, `libc`, ioctl, buffers, threads | `memory-safety` |
| New behavior or a bug fix | `testing` |
| Shell scripts or the Makefile | `clean-code` |
| Version, changelog, packages, workflows | `release-packaging` |

The roles in `.agents/*.md` (architect, backend, UX, reviewer) say how to act when
the user asks for one of them. `.agents/structure.md` and `.agents/stack.md`
describe the code and the tools; `.agents/memory.md` lists the decisions in force.

## Rules that never change

- **Never test on real data.** Use temporary folders created by the test. Never run
  Smog on a real device, on HOME, on the real trash or as root on this machine.
- **Never follow a symbolic link** and never reach data that the user did not ask
  for.
- **Never report success that did not happen.** What failed or was skipped is in
  the report, and the exit status is `1`.
- **Never weaken a refusal or a confirmation** (system disk, device in use, `/`,
  HOME, `WIPE /dev/sdX`) unless the user asks for exactly that.
- No `unwrap`, `expect`, `panic!` or unchecked indexing on external data outside
  tests. Clippy rejects the first two.
- Every `unsafe` block has a `SAFETY:` comment.
- No network access, telemetry or log files.

## Public contracts

Scripts depend on these. Changing one is a breaking change (`feat!:` or `fix!:`):

- options, their defaults and conflicts (`smog/src/cli.rs`);
- exit status: `0` everything done, `1` failure, skipped or canceled, `2` usage;
- fields of the `--json` report (`smog/src/report.rs`);
- environment variables (`ENVIRONMENT.md`);
- names of the release files and packages.

## Checks

```sh
make check            # format, Clippy with warnings as errors, tests
make lint-scripts     # when a script or a workflow changed
make generated-check  # when the version, the man page or a dependency changed
```

Run them before saying that a change is done, and report what ran and what did
not. A check that did not run did not pass.

## Documentation

A change in behavior updates, in the same task:

- `README.md` and `ENVIRONMENT.md`;
- `docs/site/<version>/*.md`, only the folder of the version in `Cargo.toml`. The
  folders of released versions are history;
- `docs/man/smog.md`, then `make man`.

Generated files are never edited by hand: `CHANGELOG.md`,
`LICENSE-THIRD-PARTY.md`, `docs/man/dist/smog.1`.

## Git

- Commit, push, tag or release only when the user asks for it.
- Conventional Commits in English. The changelog is generated from them, so the
  subject and the body of `feat`, `fix`, `perf` and `refactor` are written for the
  users of Smog.
- No attribution trailers (`Co-Authored-By:` and similar).
- Never discard work: no hard reset, clean, forced checkout or forced push.
- Merging a new version into `main` publishes it. See `release-packaging`.
