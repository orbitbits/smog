<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->

<p align="center">
  <img style="border-radius: 5px;" src="https://raw.githubusercontent.com/evolvbits/smog/refs/heads/main/.github/logo/smog-git.svg" alt="smog" width="180"/>
</p>

<h1 align="center">Turn data into unreadable noise.</h1>

[![CI](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-ci.json)](https://github.com/evolvbits/smog/actions)
[![Version](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-version.json)](https://github.com/evolvbits/smog/tree/binaries)
![Target](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-target.json)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Lint](https://img.shields.io/badge/lint-clippy-blue)
[![Installer](https://img.shields.io/badge/installer-script-blue)](https://github.com/evolvbits/smog/tree/main/installer)
[![License](https://img.shields.io/badge/license-proprietary-red)](LICENSE)
<!-- ![AUR version](https://img.shields.io/aur/version/smog-bin) -->
<!-- ![Size](https://img.shields.io/badge/size-2.1MB-blue) -->

## Introduction

`Smog` is a data sanitization utility designed to **saturate files, directories, and entire volumes**, transforming them into an impenetrable and unrecoverable digital fog.

While conventional deletion only removes pointers, smog attacks the physical structure of the information. It injects "particles" of random noise through layers of deliberate overwriting, ensuring that visibility to forensic tools is reduced to zero. The result is not just an empty file, but a dense cloud of entropy where recovery is statistically impossible.

Built to be more ruthless than traditional utilities, smog treats data destruction like an industrial pollution event: a precise, low-visibility, and absolutely effective operation.

With `smog`, you can:

- **Smother Information:** Overwrite sensitive data with algorithms that guarantee maximum entropy.
- **Dissipate Evidence:** Clean free space and entire devices, eliminating latent traces.
- **Zero Visibility:** Prevent reconstruction by digital forensics and forensic analysis methods.
- **Controlled Pollution:** Apply deterministic or random destruction patterns as needed.
- **Leave nothing behind:** Ensure what remains on disk is pure noise — not recoverable information

`Smog` doesn't just erase the past. It **vaporizes it into a toxic fog for any data recovery specialist**.

## Overview

`smog` is a command‑line utility for controlled data overwriting across files, directories, free space, and entire storage devices.

While common deletion mechanisms remove only filesystem references, `smog` operates at the data layer by performing repeated overwrite passes intended to eliminate recoverable remnants from the underlying storage medium. Its purpose is to reduce the feasibility of practical forensic recovery through deterministic, operator‑controlled overwrite procedures.

The tool is designed around explicit execution and observable behavior. Each operation targets specific paths or devices, applies a defined number of overwrite iterations, and provides progress feedback so the operator can verify that the destruction process has been completed as intended.

`smog` supports:

- Secure overwriting of individual files and directory trees
- Free space wiping to remove traces of previously deleted data
- Full device wiping using the same overwrite methodology
- Configurable iteration counts to match different sensitivity requirements
- Terminal‑based progress output or optional GUI feedback

`smog` is intended for environments where sensitive data must be removed with stronger guarantees than standard deletion provides, without relying on implicit behavior or opaque utilities.

The objective is not file removal, but data neutralization through entropy‑driven overwriting.

## Requirements

`smog` uses `zenity` for window display, so `zenity` is optional and only required when using `SMOG_USE_ZENITY=1`.

## Install

### Automatic Installation (Any Linux Distribution)

You can install without downloading anything by running the script directly from the official repository:

```sh
bash <(curl -fsSL {{ site.url }}/smog/installer/linux.sh)
```

The installer downloads binaries from the public distribution branch `binaries` in `evolvbits/smog`.

## Usage

You can use the built-in CLI options to target specific files, change iterations, or let it auto-clean all trash directories detected:

```text
smog [OPTIONS] [TARGETS]...
```

### Options

- `[TARGETS]...`: one or more files/folders/glob patterns (for example `*.txt` or `my/folder/*.txt`)
- `--trash`: empty the trash securely
- `--confirm`: ask for confirmation before removing
- `-n, --iterations <N>`: overwrite iterations (`3` by default for files/folders and `1` for block devices)
- `--mode <MODE>`: block device mode (`overwrite` or `discard`, default is internal `auto`)
- `-k, --kill`: safely remove and close the terminal (terminal only)
- `-c, --credits`: show credits
- `-V, --version`: display the version

### Examples

```sh
# Remove file without confirmation
smog file.txt

# Remove folder with confirmation
smog my_folder --confirm

# Remove files in batch using glob patterns
smog '*.txt'
smog 'my/folder/*.txt'

# Empty trash without confirmation
smog --trash

# Empty trash with confirmation
smog --trash --confirm

# Wipe block device (root only, mode auto)
sudo smog /dev/sdX

# Force device wipe mode
sudo smog /dev/sdX --mode overwrite
sudo smog /dev/sdX --mode discard
```

### Disk Wiper Safety Model

When the target is a block device, `smog` runs in disk-wipe mode with strict safeguards:

- Requires root privileges for device wipe operations
- Uses `auto` mode internally when `--mode` is not specified:
  - HDD: `overwrite`
  - SSD: `discard` (with fallback to overwrite when discard is unavailable)
- Requires explicit destructive confirmation:
  - `Type "WIPE /dev/sdX" to continue`
- Refuses dangerous targets:
  - refuses `/`
  - refuses devices that appear to back the current root filesystem
- Prints technical warning for discard behavior:
  - `Warning: discard support may vary depending on device.`

### Environment Variables

`smog` supports the following environment variables to control its user interface and progress bar behavior:

- `SMOG_USE_ZENITY=1`: Use Zenity dialogs for confirmation and progress (GUI mode)
- `SMOG_USE_PROGRESSBAR=1`: Use only one terminal progress bar from `indicatif`, based on the total number of files

If `SMOG_USE_PROGRESSBAR=1` is set, it takes precedence over `SMOG_USE_ZENITY=1`.
Without `SMOG_USE_PROGRESSBAR=1`, the default terminal progress remains:

```text
smog: file.txt ▓▓▓▓▓▓▓▓▓▓  100%
```

### Example Usage

```sh
SMOG_USE_ZENITY=1 smog ~/my_folder
SMOG_USE_PROGRESSBAR=1 smog ~/my_folder
```

These variables are optional and can be set for a better user experience. See `smog --help` for more details.

## Building from Source

- [Rust](https://rust-lang.org/learn/get-started/) >= 1.85

```sh
git clone https://github.com/evolvbits/smog.git; cd smog
cargo build --release
```

The binary will be located in `target/release/smog`.

## Verifying Binary Integrity

For each published version, the distribution bundle includes a `SHA256SUMS` file in the public binary channel.

```sh
# Example for version 0.1.0
curl -fsSLO https://raw.githubusercontent.com/evolvbits/smog/binaries/v0.1.0/smog-0.1.0-linux-x86_64
curl -fsSLO https://raw.githubusercontent.com/evolvbits/smog/binaries/v0.1.0/SHA256SUMS

sha256sum -c SHA256SUMS
```

## Uninstall

Uninstalling is as easy as installing, just use the `--uninstall` flag:

```sh
bash <(curl -fsSL {{ site.url }}/smog/installer/linux.sh) --uninstall
```

## Community

- [Contributing](https://github.com/evolvbits/smog/blob/main/CONTRIBUTING.md){:target="_blank"}
- [Trademark Policy](https://github.com/evolvbits/smog/blob/main/TRADEMARK_POLICY.md){:target="_blank"}
- [License](https://github.com/evolvbits/smog/blob/main/LICENSE){:target="_blank"}

---

© [Evolvbits]({{ site.url }}) - All rights reserved.
