---
layout: doc
part: 5
section: Uninstall
menu: smog
version: "0.4.0"
doc_product: smog
logo: https://raw.githubusercontent.com/orbitbits/smog/refs/heads/main/.github/logo/compact/smog-bg-black.svg
title: How to uninstall
description: Turn data into unreadable noise.
date: 2026-04-16 19:50:02 -0300
tags: [Rust, CLI, Data Destruction, Security, Privacy, Entropy, Secure Deletion]
permalink: /smog/documentation/0.4.0/uninstall/
---

<!-- markdownlint-disable MD025 -->

# Uninstall

## Installer script

The script removes `/usr/local/bin/smog` and `/usr/local/share/man/man1/smog.1`:

```sh
curl -fsSL {{ site.url }}/smog/linux.sh | sh -s -- --uninstall
```

## Packages

Remove the package with the tool that installed it:

```sh
# Debian and Ubuntu
sudo apt remove smog

# Fedora and RPM-based distributions
sudo dnf remove smog

# Arch Linux
sudo pacman -R smog

# Arch Linux (AUR package)
sudo pacman -R smog-bin
```
