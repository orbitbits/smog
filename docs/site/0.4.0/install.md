---
layout: doc
part: 4
section: Install
menu: smog
version: "0.4.0"
doc_product: smog
logo: https://raw.githubusercontent.com/orbitbits/smog/refs/heads/main/.github/logo/compact/smog-bg-black.svg
title: How to install
description: Turn data into unreadable noise.
date: 2026-04-16 19:50:02 -0300
tags: [Rust, CLI, Data Destruction, Security, Privacy, Entropy, Secure Deletion]
permalink: /smog/documentation/0.4.0/install/
---

## Installer script (any Linux distribution)

The script installs the binary to `/usr/local/bin/smog` and the man page to `/usr/local/share/man/man1/smog.1`. It runs on `x86_64` only.

```sh
curl -fsSL {{ site.url }}/smog/linux.sh | sh
```

The script downloads the binary from the [GitHub releases](https://github.com/orbitbits/smog/releases) and checks its SHA256 against `SHA256SUMS`. It installs nothing when the checksum does not match. It needs `curl`, `sha256sum` and `sudo` or `doas`, unless you run it as root.

## Listing versions and installing a specific version

List the versions:

```sh
curl -fsSL {{ site.url }}/smog/linux.sh | sh -s -- --versions
```

Install a specific version:

```sh
curl -fsSL {{ site.url }}/smog/linux.sh | sh -s -- 0.4.0
```

## Debian and Ubuntu (APT)

The DEB package is published in the OrbitBits package repository.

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

## Fedora and RPM-based distributions (DNF)

The RPM package is published in the same package repository.

```sh
# Import GPG key
sudo rpm --import https://packages.orbitbits.com/keys/orbitbits.gpg

# Add repository
sudo dnf config-manager addrepo \
  --from-repofile=https://packages.orbitbits.com/rpm/orbitbits.repo

# Install
sudo dnf install smog
```

## Arch Linux (pacman)

The pacman package is published in the OrbitBits package repository.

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

## Arch Linux (AUR)

The AUR package `smog-bin` installs the release binary. In this example, using `yay`:

```sh
yay -S smog-bin
```

> Note: the official packages are `smog` in the OrbitBits repository and `smog-bin` in the AUR. Only one of them can be installed at a time. Other packages with the same name are not part of the OrbitBits project.

## Building from source

Building needs the Rust toolchain pinned in `rust-toolchain.toml` (1.94.1). Then run:

```sh
git clone https://github.com/orbitbits/smog.git
cd smog
make release
```

The binary is written to `target/release/smog`.
