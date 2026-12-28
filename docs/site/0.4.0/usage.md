---
layout: doc
part: 3
section: Usage
menu: smog
version: "0.4.0"
doc_product: smog
logo: https://raw.githubusercontent.com/orbitbits/smog/refs/heads/main/.github/logo/compact/smog-bg-black.svg
title: Usage options
description: Turn data into unreadable noise.
date: 2026-04-16 19:50:02 -0300
tags: [Rust, CLI, Data Destruction, Security, Privacy, Entropy, Secure Deletion]
permalink: /smog/documentation/0.4.0/usage/
---

<!-- markdownlint-disable MD025 -->

## Verifying binary integrity

Each release is published on [GitHub releases](https://github.com/orbitbits/smog/releases). A release has the binary, `SHA256SUMS` and `SHA256SUMS.sig`, the signature of `SHA256SUMS`.

```sh
# Example for version {% include version name="smog" %}
curl -fsSLO https://github.com/orbitbits/smog/releases/download/v{% include version name="smog" %}/smog-{% include version name="smog" %}-linux-x86_64
curl -fsSLO https://github.com/orbitbits/smog/releases/download/v{% include version name="smog" %}/SHA256SUMS
curl -fsSLO https://github.com/orbitbits/smog/releases/download/v{% include version name="smog" %}/SHA256SUMS.sig

# Check the signature of the checksums, then the binary
gpg --verify SHA256SUMS.sig SHA256SUMS
sha256sum -c SHA256SUMS
```

The key that signs the releases has the fingerprint `DE28149E82A46E5182C42E716FC4906130203368`. See [SECURITY.md](https://github.com/orbitbits/smog/blob/main/SECURITY.md) for how to import it.

## CLI

Use the CLI options to target files, folders or block devices, to change the number of passes, or to empty the trash or the free space.

```text
smog [OPTIONS] [TARGETS]...
smog [OPTIONS] --trash
smog [OPTIONS] --free-space <DIR>
smog --completions <SHELL>
smog --credits
```

Run `smog` as your regular user. Root is accepted only to wipe block devices.

## Options

- `[TARGETS]...`: files, folders, block devices or glob patterns (for example `*.txt` or `my/folder/*.txt`). Symbolic links are removed; they are never followed. `*` does not match hidden files. Cannot be combined with `--trash`, `--free-space`, `--completions` or `--credits`.
- `--trash`: empty your trash and the trash of each mounted volume. Cannot be combined with targets, `--keep`, `--mode` or `--free-space`.
- `--free-space <DIR>`: overwrite the free space of the filesystem that contains `DIR`. The default is 1 pass. Cannot be combined with targets, `--trash`, `--keep`, `--mode`, `--verify` or `--force`.
- `--confirm`: ask for a `[y/N]` answer before starting. Without a terminal, the operation is canceled. With `SMOG_USE_GUI=1`, the window asks.
- `--dry-run`: show what would be done without changing anything. Cannot be combined with `--kill`.
- `-n, --iterations <N>`: exact number of overwrite passes, from `1` to `100`. The default is `3` for files and folders, and `1` for block devices and free space.
- `--verify`: read the last pass back and compare it before removing the file. Cannot be combined with `--free-space`.
- `--force`: also destroy read-only files. `smog` adds owner read and write permission to the file first. Cannot be combined with `--free-space`.
- `--keep`: overwrite the content but keep the file, with the same size and permissions. Long form only. Cannot be combined with `--trash`, `--free-space` or `--mode`.
- `--mode <MODE>`: block device mode, `overwrite` or `discard`. Only applies to block devices. Without it, an SSD that supports discard is discarded, unless `-n` or `--verify` is given. Any other device is overwritten. See [Block devices](#block-devices).
- `--json`: write a JSON report to stdout after the operation. Messages go to stderr.
- `-k, --kill`: close the terminal after everything succeeds. Only works in a terminal. Cannot be combined with `--dry-run`.
- `--completions <SHELL>`: print a shell completion script to stdout, for example for `bash`, `zsh` or `fish`.
- `-c, --credits`: show the credits, the license and the project page.
- `-h, --help`: show the help.
- `-V, --version`: show the version.

## Pass sequence

The passes follow a fixed sequence: `0x55`, `0xAA` and random data, repeated in that order. The last pass is always random, so the final content never shows a fixed pattern. For example, `-n 3` writes `0x55`, `0xAA` and random data. `-n 5` writes `0x55`, `0xAA`, random, `0x55` and random.

## Exit status

- `0`: everything was done.
- `1`: something failed, was skipped or was canceled.
- `2`: invalid usage.

## Examples

```sh
# Remove a file without confirmation
smog file.txt

# Show what would be destroyed, without changing anything
smog my_folder --dry-run

# Remove a folder after a confirmation
smog my_folder --confirm

# Remove files in batch using glob patterns
smog '*.txt'
smog 'my/folder/*.txt'

# Five passes, then read the last pass back before removing the file
smog secret.txt -n 5 --verify

# Overwrite the content but keep the file, with the same size
smog secret.txt --keep

# Destroy a read-only file that you own
smog --force readonly.txt

# Empty the trash without confirmation
smog --trash

# Empty the trash after a confirmation
smog --trash --confirm

# Overwrite the free space of the filesystem that contains your home (no root)
smog --free-space ~
smog --free-space ~ -n 2

# Write a JSON report for scripts (messages go to stderr)
smog --json file.txt > report.json

# Print a shell completion script
smog --completions bash > smog.bash
```

## Block devices

Block devices use a separate mode with strict safety checks. Wiping a disk is irreversible.

- Wiping needs root. Dry runs do not need root.
- `smog` refuses devices that are in use: mounted devices, active swap, devices below LUKS, LVM or RAID layers, and the disk that holds `/`.
- `smog` refuses devices that are read-only, or have no medium or no capacity.
- The device is opened exclusively. It cannot be mounted during the wipe.
- Before the wipe, `smog` shows the device, its type, model, size, partitions and the selected mode.
- `smog` asks for a typed phrase before it wipes. The `--confirm` option is not needed:

  ```text
  Type "WIPE /dev/sdX" to continue
  ```

- Discard prints a warning, because support depends on the device: `Warning: discard support may vary depending on device.` The drive decides if and when the data is erased.
- After a discard, `smog` reads samples of the device and compares them with the data read before. If the old data can still be read, the wipe fails and suggests `--mode overwrite`. This is a sample check, not a proof of physical erasure.
- Overwriting an SSD prints a warning: its spare blocks cannot be reached by overwriting.
- `--keep` and `--force` do not apply to block devices. `--verify` and `-n` require `--mode overwrite`.

```sh
# Wipe a block device (root only, mode chosen by the device type)
sudo smog /dev/sdX

# Force the wipe mode
sudo smog /dev/sdX --mode overwrite
sudo smog /dev/sdX --mode discard
```

## Limits

`Smog` can only overwrite the blocks that the storage asks it to write. Some storage keeps data that overwriting does not reach:

- **Copy-on-write and log-structured filesystems** (such as btrfs, zfs, bcachefs and f2fs) write new data to other blocks. Old blocks may remain until they are reused, and snapshots can keep the data. `smog` warns when a file is on one of these filesystems.
- **SSDs and flash storage** may remap writes and keep spare blocks. `smog` warns when a file is on an SSD.
- **Hard links:** the content is overwritten for every name, but only the name you gave is removed.
- **Free space** wiping does not reach blocks reserved for root, filesystem metadata, unused space inside existing files, or SSD spare blocks.
- **`--verify`** reads back only the last pass.
- **Devices in discard mode** depend on the drive.

## Environment variables

- `SMOG_USE_GUI=1`: use a built-in window for confirmation, progress and result. It needs a Wayland or X11 session. Without one, `smog` prints an error, exits with status `1` and does not touch anything.
- `SMOG_USE_PROGRESSBAR=1`: use one terminal progress bar, based on the total number of files. It takes precedence over `SMOG_USE_GUI=1`.
- `SMOG_THREADS=N`: number of files processed at the same time. The default is the number of CPUs. Values that are not a positive number are ignored.
- `NO_COLOR=1`: disable colors. Any non-empty value disables them.

Without `SMOG_USE_PROGRESSBAR=1`, the default terminal progress is shown:

```text
smog: file.txt ▓▓▓▓▓▓▓▓▓▓  100%
```

In the window, closing it at the question cancels the operation. Closing it while files are processed stops before the next file. Closing it during a device or free space wipe stops it midway, and the report says it is incomplete.

```sh
SMOG_USE_GUI=1 smog ~/my_folder
SMOG_USE_PROGRESSBAR=1 smog ~/my_folder
SMOG_THREADS=2 NO_COLOR=1 smog ~/my_folder
```

These variables are optional. See `smog --help` for more details.
