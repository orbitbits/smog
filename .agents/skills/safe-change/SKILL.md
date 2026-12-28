---
name: safe-change
description: Changing existing Smog code without breaking it. Use before any edit, refactor, rename, move, dependency update or bug fix - map the callers, keep the public contracts, cover the behavior with tests and keep the diff small.
---

# Safe change

## 1. Understand

- Read the whole function and its module, not only the line to change.
- Find every use of the name in `smog/`, `tools/`, `packaging/` and `docs/`.
- Read the comments. Many explain a race or a kernel behavior that is not visible
  in the code. Do not remove a check because it "looks redundant".
- Run `make check` first. If something already fails, say so before changing
  anything.

## 2. Protect the behavior

- Bug: write the test that fails, see it fail, then fix.
- Refactor: the tests must exist before. If the behavior has no test, add one that
  passes with the old code.
- Never edit a test only to make it pass. A test changes when the wanted behavior
  changed, and the commit says so.

## 3. Change

- One purpose for each change. No reformatting, renaming or "while I am here"
  cleanup in a fix.
- Small steps that compile. Run the tests between them.
- Let the compiler find the callers: change the signature or the type instead of
  adding a rule that callers must remember.
- Delete what became unused. Leave no commented code or compatibility layer that
  nobody uses.

## 4. Public contracts

Options and defaults, exit status, `--json` fields, environment variables and file
names of a release. Adding is safe; renaming, removing or changing a default is
not. Ask whether the break is wanted. A break needs `!` in the commit, a
`BREAKING CHANGE:` text and documentation.

## 5. Review your own diff

- [ ] `git diff` has only what the task needs
- [ ] No check, refusal, confirmation or error was lost
- [ ] Errors still reach the report and the exit status
- [ ] Root and normal user, terminal and window, `--json` and `--dry-run` still work
- [ ] `make check` passed after the last edit
- [ ] The documentation says what the code does

## Dependencies

Update one at a time, or one group with a reason. Read its changelog, then run
`make check`, `make deny` and `make third-party`.
