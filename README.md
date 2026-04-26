<!-- markdownlint-disable MD033 -->
<!-- markdownlint-disable MD041 -->

<p align="center">
  <img style="border-radius: 5px;" src="https://raw.githubusercontent.com/evolvbits/smog/refs/heads/main/.github/logo/smog-git.svg" alt="smog" width="180"/>
</p>

<h1 align="center">Turn data into unreadable noise.</h1>

![CI](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/7063a5c9dcdef72c95ee28b3b80cb3ef/raw/smog-ci.json)
[![CI](https://github.com/evolvbits/smog-src/actions/workflows/ci.yml/badge.svg)](https://github.com/evolvbits/smog-src/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-built-orange)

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

## Requirements

Before configuring and executing `smog`, ensure Rust is installed. `zenity` is optional and only required when using `SMOG_USE_ZENITY=1`.

## Install

### Automatic Installation (Any Linux Distribution)

You can install without downloading anything by running the script directly from the official repository:

```sh
bash <(curl -fsSL https://evolvbits.github.io/smog/linux.sh)
```

## Usage

You can use the built-in CLI options to target specific files, change iterations, or let it auto-clean all trash directories detected:

```sh
smog [OPTIONS] [TARGET]
```

### Options

- `[TARGET]`: file or folder path to remove securely
- `--trash`: empty the trash securely
- `--confirm`: ask for confirmation before removing
- `-n, --iterations <N>`: replaces N times instead of 3, the default [default: 3]
- `-k, --kill`: safely remove and close the terminal (terminal only)
- `-c, --credits`: show credits
- `-V, --version`: display the version

### Examples

```sh
# Remove file without confirmation
smog file.txt

# Remove folder with confirmation
smog my_folder --confirm

# Empty trash without confirmation
smog --trash

# Empty trash with confirmation
smog --trash --confirm
```

### Environment Variables

See [ENVIRONMENT.md](ENVIRONMENT.md) for details on environment variables to control the UI and progress bar.

## Building from Source

- [Rust](https://rust-lang.org/learn/get-started/) >= 1.85

```sh
git clone https://github.com/evolvbits/smog.git; cd smog
cargo build --release
```

The binary will be located in `target/release/smog`.

## Verifying Releases

All binaries are signed and can be verified.
See [SECURITY.md](SECURITY.md) for full verification instructions.

## Uninstall

Uninstalling is as easy as installing, just use the `--uninstall` flag:

```sh
bash <(curl -fsSL https://evolvbits.github.io/smog/linux.sh) --uninstall
```

## Community

- [Changelog](CHANGELOG.md)
- [Contributing](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [License](LICENSE)

---

© [Evolvbits](https://evolvbits.github.io) - All rights reserved.
