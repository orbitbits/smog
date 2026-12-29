<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->

<p align="center">
  <img style="border-radius: 5px;" src="https://raw.githubusercontent.com/orbitbits/smog/refs/heads/main/.github/logo/smog-git.svg" alt="smog" width="180"/>
</p>

<h1 align="center">Turn data into unreadable noise.</h1>

[![CI](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-ci.json)](https://github.com/orbitbits/smog/actions)
[![Version](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-version.json)](https://github.com/orbitbits/smog/releases)
![Target](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-target.json)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Lint](https://img.shields.io/badge/lint-clippy-blue)
[![Installer](https://img.shields.io/badge/installer-script-blue)](https://orbitbits.com/smog/#install)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue)](LICENSE)
<!-- ![AUR version](https://img.shields.io/aur/version/smog-bin) -->
<!-- ![Size](https://img.shields.io/badge/size-2.1MB-blue) -->

## Introduction

`Smog` is a data sanitization utility designed to **saturate files, directories, and entire volumes**, transforming them into a dense and unreadable digital fog.

While conventional deletion only removes pointers, smog attacks the physical structure of the information. It injects "particles" of random noise through layers of deliberate overwriting, so the original content is replaced before the file is removed. The result is not just an empty file, but a cloud of entropy in place of the data. Recovery becomes impractical on most storage, but the real outcome depends on the filesystem and the device (see [Limits](#limits)).

Built to be more thorough than traditional utilities, smog treats data destruction like an industrial pollution event: a precise, low-visibility operation.

With `smog`, you can:

- **Smother Information:** Overwrite sensitive data with random and patterned data before removing it.
- **Dissipate Evidence:** Clean free space and entire devices, and remove the traces of data that was deleted before.
- **Zero Visibility:** Make the original content unreadable to ordinary tools and most recovery software.
- **Controlled Pollution:** Choose the exact number of passes. The pattern sequence is fixed and always ends with random data.
- **Leave nothing behind:** Remove the overwritten files and their names, or keep the files with `--keep`.

`Smog` doesn't just erase the past. It **replaces the content before the name is removed**.

## Overview

`smog` is a command‑line utility for controlled data overwriting across files, directories, free space, and entire storage devices.

While common deletion mechanisms remove only filesystem references, `smog` operates at the data layer by performing repeated overwrite passes intended to eliminate recoverable remnants from the underlying storage medium. Its purpose is to reduce the feasibility of practical forensic recovery through deterministic, operator‑controlled overwrite procedures.

The tool is designed around explicit execution and observable behavior. Each operation targets specific paths or devices, applies a defined number of overwrite passes, and provides progress feedback so the operator can verify that the destruction process has been completed as intended. `--dry-run` shows what would be done before anything changes, and `--verify` reads the last pass back to check it.

`smog` supports:

- Secure overwriting of individual files and directory trees
- Free space wiping to remove traces of previously deleted data
- Full device wiping using the same overwrite methodology
- An exact, configurable number of passes to match different sensitivity requirements
- Terminal‑based progress output, optional GUI feedback, or a JSON report for scripts

`smog` is intended for environments where sensitive data must be removed with stronger protection than standard deletion provides, without relying on implicit behavior or opaque utilities.

The objective is not file removal, but data neutralization through entropy‑driven overwriting.

## Requirements

`smog` needs no external program. Its window (`SMOG_USE_GUI=1`) is built in, and it needs a Wayland or X11 session. These client libraries must be available at run time:

- `libxkbcommon` (both sessions)
- `wayland-client` (Wayland)
- `libX11`, `libX11-xcb`, `libXcursor`, `libXi` and `libxkbcommon-x11` (X11)

The terminal mode does not need them.

## Install

### Installer script (any Linux distribution)

The script installs `/usr/local/bin/smog` and the man page `/usr/local/share/man/man1/smog.1`. It runs on `x86_64` only.

```sh
curl -fsSL https://orbitbits.com/smog/linux.sh | sh
```

Install a specific version, or list the available versions:

```sh
curl -fsSL https://orbitbits.com/smog/linux.sh | sh -s -- 0.4.0
curl -fsSL https://orbitbits.com/smog/linux.sh | sh -s -- --versions
```

The script downloads the binary from the [GitHub releases](https://github.com/orbitbits/smog/releases) and checks its SHA256 against `SHA256SUMS`. If the checksum does not match, nothing is installed.

### Debian and Ubuntu (APT)

```sh
# Import GPG key
curl -fsSL https://packages.orbitbits.com/keys/orbitbits.gpg \
  | sudo gpg --dearmor -o /usr/share/keyrings/orbitbits.gpg

# Add repository
echo "deb [signed-by=/usr/share/keyrings/orbitbits.gpg] https://packages.orbitbits.com/deb stable main" \
  | sudo tee /etc/apt/sources.list.d/orbitbits.list

# Install
sudo apt update && sudo apt install smog
```

### Fedora and RPM-based distributions (DNF)

```sh
# Import GPG key
sudo rpm --import https://packages.orbitbits.com/keys/orbitbits.gpg

# Add repository
sudo dnf config-manager addrepo \
  --from-repofile=https://packages.orbitbits.com/rpm/orbitbits.repo

# Install
sudo dnf install smog
```

### Arch Linux (pacman)

```sh
# Import GPG key
curl -fsSL https://packages.orbitbits.com/keys/orbitbits.gpg -o /tmp/orbitbits.gpg
sudo pacman-key --add /tmp/orbitbits.gpg
sudo pacman-key --lsign-key DE28149E82A46E5182C42E716FC4906130203368

# Add repository
curl -fsSL https://packages.orbitbits.com/arch/orbitbits.conf | sudo tee -a /etc/pacman.conf

# Install
sudo pacman -Syu
sudo pacman -S smog
```

The package is also available in the AUR as `smog-bin`:

```sh
yay -S smog-bin
```

### Building from source

Building uses the Rust toolchain pinned in `rust-toolchain.toml` (1.94.1):

```sh
git clone https://github.com/orbitbits/smog.git
cd smog
make release
```

The binary is written to `target/release/smog`.

## Usage

You can use the built-in CLI options to target specific files, change the number of passes, or wipe free space. Run `smog` as your regular user: root is only accepted to wipe block devices.

```text
smog [OPTIONS] [TARGETS]...
smog [OPTIONS] --trash
smog [OPTIONS] --free-space <DIR>
```

### Options

- `[TARGETS]...`: files, folders, block devices or glob patterns (for example `*.txt` or `my/folder/*.txt`). Symbolic links are removed; they are never followed. `*` does not match hidden files.
- `--trash`: empty your trash and the trash of each mounted volume. Cannot be combined with targets.
- `--free-space <DIR>`: overwrite the free space of the filesystem that contains `DIR`
- `--confirm`: ask for confirmation before starting
- `--dry-run`: show what would be done without changing anything
- `-n, --iterations <N>`: exact number of overwrite passes, from `1` to `100` (`3` by default for files and folders, `1` for block devices and free space)
- `--verify`: read the last pass back and compare it before removing the file
- `--force`: also destroy read-only files, adding owner read and write permission first
- `--keep`: overwrite the content but keep the files, with the same size (long form only). Cannot be combined with `--trash` or `--free-space`
- `--mode <MODE>`: block device mode (`overwrite` or `discard`). Only applies to block devices. Without it, an SSD that supports discard is discarded and any other device is overwritten (see [Block Device Wipe](#block-device-wipe))
- `--json`: write a JSON report to stdout and send messages to stderr
- `-k, --kill`: close the terminal after everything succeeds (terminal only)
- `--completions <SHELL>`: print a shell completion script (for example `bash`, `zsh` or `fish`)
- `-c, --credits`: show credits
- `-V, --version`: display the version

### Pass Sequence

The passes follow a fixed sequence: `0x55`, `0xAA` and random data, repeated in that order. The last pass is always random, so the final content never shows a fixed pattern. For example, `-n 3` writes `0x55`, `0xAA` and random data, and `-n 5` writes `0x55`, `0xAA`, random, `0x55` and random.

### Exit Status

- `0`: everything was done
- `1`: something failed, was skipped or was canceled
- `2`: invalid usage

### Examples

```sh
# Remove file without confirmation
smog file.txt

# Show what would be destroyed, without changing anything
smog my_folder --dry-run

# Remove folder with confirmation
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

# Empty trash without confirmation
smog --trash

# Empty trash with confirmation
smog --trash --confirm

# Overwrite the free space of the filesystem that contains your home (no root)
smog --free-space ~
smog --free-space ~ -n 2

# Write a JSON report for scripts (messages go to stderr)
smog --json file.txt > report.json

# Print a shell completion script
smog --completions bash > smog.bash

# Wipe block device (root only, mode chosen by the device type)
sudo smog /dev/sdX

# Force device wipe mode
sudo smog /dev/sdX --mode overwrite
sudo smog /dev/sdX --mode discard

# Wipe block device with the window (see Environment Variables)
# Wayland:
sudo SMOG_USE_GUI=1 XDG_RUNTIME_DIR="$XDG_RUNTIME_DIR" WAYLAND_DISPLAY="$WAYLAND_DISPLAY" smog /dev/sdX
# X11:
sudo SMOG_USE_GUI=1 DISPLAY="$DISPLAY" XAUTHORITY="$XAUTHORITY" smog /dev/sdX
```

`sudo` removes the variables of your session, so the window examples pass the ones it needs. Whether root can open the window depends on your `sudo` policy and on the session.

### Limits

`smog` can only overwrite the blocks that the storage asks it to write. Some storage keeps data that overwriting does not reach:

- **Copy-on-write and log-structured filesystems** (such as btrfs, zfs, bcachefs and f2fs) write new data to other blocks instead of replacing the old ones. Old blocks may remain until they are reused, and snapshots or other copies made by the filesystem can keep the data. `smog` warns when a file is on one of these filesystems.
- **SSDs and flash storage** may remap writes and keep spare blocks that overwriting cannot reach. `smog` warns when a file is on an SSD.
- **Hard links**: the content is overwritten for every name of the file, but only the name you gave is removed.
- **Free space** wiping does not reach blocks reserved for root, filesystem metadata, unused space inside existing files, or SSD spare blocks. The filesystem stays full until the operation ends, so other programs may fail to write meanwhile.
- **`--verify`** reads back only the last pass, after asking the kernel to drop the cached pages of the file.
- **Devices** in `discard` mode depend on the drive: the drive decides if and when the data is erased.

### Block Device Wipe

When the target is a block device, `smog` runs in disk-wipe mode with strict safeguards:

- Requires root privileges to wipe. Dry runs do not need root.
- Refuses devices that are in use:
  - mounted devices
  - active swap devices
  - devices below an in-use layer such as LUKS, LVM or RAID (for example, the disk under an encrypted `/home`)
  - devices on the disk that holds `/`
- Refuses devices that are read-only or empty (no medium or no capacity).
- Opens the device exclusively, so the kernel refuses it if another driver holds it, and it cannot be mounted during the wipe.
- Detects the device type (HDD or SSD) and picks the mode when `--mode` is not given:
  - `discard` for an SSD that supports discard, unless `-n` or `--verify` is given
  - `overwrite` for any other device
- Defaults to `1` pass in overwrite mode. `-n` and `--verify` only apply to overwrite mode, so they cannot be combined with `--mode discard`.
- Shows the device, its type, model, size, partitions and the selected mode before asking.
- Asks for a typed phrase before wiping. `--confirm` is not needed:
  - `Type "WIPE /dev/sdX" to continue`
  - With `SMOG_USE_GUI=1`, the phrase is typed in the window.
- Prints a warning for discard, because support may vary depending on the device:
  - `Warning: discard support may vary depending on device.`
  - `Discard tells the drive that the data is unused; the drive decides if and when it is erased.`
- After a discard, `smog` reads samples of the device again and compares them with the data it read before:
  - If the old data is still there, the wipe fails and suggests `--mode overwrite`.
  - If only part of the old data remains, `smog` prints a warning.
  - This is a sample check, not a proof of physical erasure.
- When overwriting an SSD, prints a warning that its spare blocks cannot be reached by overwriting.

### Exit Status and Safety Checks

- `smog` never follows a symbolic link: only the link itself is removed.
- Mount points inside a folder are skipped and reported as skipped (exit status `1`).
- `/`, your home directory and any directory that contains your home directory are refused.
- `--trash`, `--free-space`, and file targets are refused when run as root. Root is only accepted to wipe block devices.
- Files are overwritten before they are removed. If a file was replaced after it was scanned, it is not touched.

### Environment Variables

`smog` supports the following environment variables to control its user interface and processing:

- `SMOG_USE_GUI=1`: Use a built-in window for confirmation, progress and result (GUI mode). It needs a Wayland or X11 session. Without one, `smog` prints an error, exits with status `1` and does not touch anything
- `SMOG_USE_PROGRESSBAR=1`: Use only one terminal progress bar from `indicatif`, based on the total number of files
- `SMOG_THREADS=N`: Number of files processed at the same time (default: the number of CPUs)
- `NO_COLOR=1`: Disable colors

If `SMOG_USE_PROGRESSBAR=1` is set, it takes precedence over `SMOG_USE_GUI=1`.

In the window:

- Closing it at the question cancels the operation.
- Closing it while files are processed stops before the next file.
- Closing it during a device or free space wipe stops it midway. The report says it is incomplete.
- The result stays open until you close it.
Without `SMOG_USE_PROGRESSBAR=1`, the default terminal progress remains:

```text
smog: file.txt ▓▓▓▓▓▓▓▓▓▓  100%
```

### Example Usage

```sh
SMOG_USE_GUI=1 smog ~/my_folder
SMOG_USE_PROGRESSBAR=1 smog ~/my_folder
SMOG_THREADS=2 NO_COLOR=1 smog ~/my_folder
```

These variables are optional and can be set for a better user experience. See `smog --help` for more details.

## Verifying binary integrity

Each release is on [GitHub releases](https://github.com/orbitbits/smog/releases). A release has the binary, `SHA256SUMS`, and `SHA256SUMS.sig`, the signature of `SHA256SUMS`.

```sh
# Example for version 0.4.0
curl -fsSLO https://github.com/orbitbits/smog/releases/download/v0.4.0/smog-0.4.0-linux-x86_64
curl -fsSLO https://github.com/orbitbits/smog/releases/download/v0.4.0/SHA256SUMS
curl -fsSLO https://github.com/orbitbits/smog/releases/download/v0.4.0/SHA256SUMS.sig

# Check the signature of the checksums, then the binary
gpg --verify SHA256SUMS.sig SHA256SUMS
sha256sum -c SHA256SUMS
```

The release key has the fingerprint `DE28149E82A46E5182C42E716FC4906130203368`. See [SECURITY.md](SECURITY.md) for how to import it.

## Uninstall

Use the method that installed `smog`:

```sh
# Installer script
curl -fsSL https://orbitbits.com/smog/linux.sh | sh -s -- --uninstall

# Debian and Ubuntu
sudo apt remove smog

# Fedora and RPM-based distributions
sudo dnf remove smog

# Arch Linux
sudo pacman -R smog

# Arch Linux (AUR package)
sudo pacman -R smog-bin
```

## Contributing and policies

- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Trademark Policy](TRADEMARK_POLICY.md)

## License

`smog` is free software. It is licensed under the GNU General Public License, version 3 only (GPL-3.0-only). See [LICENSE](LICENSE). The program comes with no warranty.

The name `smog` and the logo are reserved. The license does not grant rights to them. See [TRADEMARK_POLICY.md](TRADEMARK_POLICY.md) and [.github/logo/LICENSE](.github/logo/LICENSE).

Third-party licenses are listed in [LICENSE-THIRD-PARTY.md](LICENSE-THIRD-PARTY.md).

---

Copyright © 2026 [OrbitBits](https://orbitbits.com)
