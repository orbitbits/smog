---
layout: doc
part: 4
section: Install
menu: smog
version: "0.3.2"
doc_product: smog
logo: https://raw.githubusercontent.com/orbitbits/smog/refs/heads/main/.github/logo/compact/smog-bg-black.svg
title: How to install
description: Turn data into unreadable noise.
date: 2026-04-16 19:50:02 -0300
tags: [Rust, CLI, Data Destruction, Security, Privacy, Entropy, Secure Deletion]
permalink: /smog/documentation/0.3.2/install/
---

## Automatic Installation (Any Linux Distribution)

You can install without downloading anything by running the script directly from the official repository:

```sh
curl -fsSL {{ site.url }}/smog/linux.sh | sh
```

## Listing all versions and installing a specific version:

List versions:

```sh
curl -fsSL {{ site.url }}/smog/linux.sh | sh -s -- --versions
```

Install a specific version:

```sh
curl -fsSL {{ site.url }}/smog/linux.sh | sh -s -- 0.3.1 
```

## Arch Linux Installation (AUR)

You can install it on Arch Linux using a package manager from the AUR. In this example, using `yay`:

```sh
yay -S smog-bin
```

> Note: We only provide the binary in `AUR`; if you find another one, it's not part of the orbitbits project.

The installer downloads binaries from the public distribution branch `binaries` in `orbitbits/smog`.
