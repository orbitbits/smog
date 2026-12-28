# Changelog

All notable milestones of this project will be documented in this file.

## [0.4.0] - Unreleased

### Breaking changes

- `-n, --iterations` is now the exact number of passes (1 to 100; other values are rejected). Files and folders default to 3 passes, which is now the total: before, the default was 7 (4 fixed passes plus 3 random ones).
- The pass sequence cycles `0x55`, `0xAA` and random data, and always ends with random data. Block devices and free space default to 1 pass.
- Exit status: `0` when everything was done, `1` when something failed, was skipped or was canceled, `2` for invalid usage. Before, the exit status was `0` even on failure.
- Symbolic links are never followed: only the link itself is removed.
- Mount points inside a folder are skipped and reported.
- `/`, the home directory and the directories that contain the home directory are refused.
- `*` no longer matches hidden files.
- `--trash` cannot be combined with targets.
- `--mode` only applies to block devices.
- `--kill` closes the terminal only when everything succeeds.
- `SMOG_USE_ZENITY=1` is replaced by `SMOG_USE_GUI=1`. Zenity is no longer used or required.

### Features

- `SMOG_USE_GUI=1` shows a built-in window for confirmation, progress and result. No external program is needed.
- Block device wipe is no longer experimental. It shows the device type, model, size, partitions and selected mode before asking to type `WIPE /dev/sdX`, refuses read-only and empty devices, and checks samples after a discard.

- `--dry-run` shows what would be destroyed without changing anything.
- `--verify` reads the last pass back, after asking the kernel to drop the cached pages of the file, before removing it.
- `--force` destroys read-only files, adding owner read and write permission first.
- `--keep` overwrites the content and keeps the files, with the same size (long form only).
- `--free-space <DIR>` overwrites the free space of the filesystem that contains `DIR`.
- `--json` writes a JSON report to stdout and sends messages to stderr.
- `--completions <SHELL>` prints a shell completion script.
- `SMOG_THREADS` sets the number of files processed at the same time.
- `NO_COLOR` disables colors.
- The installer checks the SHA256 of the downloaded binary against the published `SHA256SUMS`.

### Bug Fixes

- A random rename could overwrite an unrelated file in the same directory. The rename now never replaces an existing entry.
- Symbolic link targets could be destroyed. Links are now removed without touching what they point to.
- Empty directories outside the processed tree could be removed through symbolic links.
- The disk guard now refuses any device in use: mounted, active swap, or below LUKS, LVM or RAID layers. It opens the device exclusively.
- Trash entries were processed twice, and `info/*.trashinfo` files and the trash of mounted volumes were left behind.
- Paths that are not valid UTF-8 no longer break the output; glob patterns must be valid UTF-8.
- A panic when the output was closed has been fixed.
- Closing the progress window stops before the next file.

### Performance

- Far fewer syncs per file: one rename per file instead of one per character of the name.
- A user-space random generator produces the random passes.
- Release builds use link-time optimization (thin LTO).
- The binary no longer requires AVX2.
