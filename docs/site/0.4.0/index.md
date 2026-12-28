---
layout: doc
part: 1
section: Introduction
menu: smog
version: "0.4.0"
doc_product: smog
logo: https://raw.githubusercontent.com/orbitbits/smog/refs/heads/main/.github/logo/compact/smog-bg-black.svg
title: What is Smog?
description: Turn data into unreadable noise.
date: 2026-04-16 19:50:02 -0300
tags: [Rust, CLI, Data Destruction, Security, Privacy, Entropy, Secure Deletion]
permalink: /smog/documentation/0.4.0/
---

[![CI](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-ci.json)](https://github.com/orbitbits/smog/actions)
[![Version](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-version.json)](https://github.com/orbitbits/smog/releases)
![Target](https://img.shields.io/endpoint?url=https://gist.githubusercontent.com/williamcanin/9cd2e99c8f6108b24fb04994bfe37644/raw/smog-target.json)
![Rust](https://img.shields.io/badge/rust-stable-orange)
![Lint](https://img.shields.io/badge/lint-clippy-blue)
[![Installer](https://img.shields.io/badge/installer-script-blue)](https://orbitbits.com/smog/#install)
[![License](https://img.shields.io/badge/license-GPL--3.0-blue)](https://orbitbits.com/smog/license/)
[![AUR version](https://img.shields.io/aur/version/smog-bin)](https://aur.archlinux.org/packages/smog-bin)

## What is Smog?

`Smog` is a command-line utility that overwrites files, folders, free space and entire block devices before it removes them.

Deleting a file only removes its name from the filesystem. `Smog` writes over the content first, so the original data is replaced before the file is removed. Whether the old data can still be recovered depends on the filesystem and the device. See [Limits](#limits).

With `Smog`, you can:

- **Overwrite files and folders:** Write fixed patterns and random data over the content before removing it.
- **Clean free space:** Overwrite the free space of a filesystem, to remove traces of data that was deleted before.
- **Wipe block devices:** Wipe a whole disk, with strict safety checks.
- **Choose the passes:** Set the exact number of overwrite passes, from 1 to 100.
- **Keep the files:** Overwrite the content and keep the file, with the same size.

## Overview

`Smog` supports:

- Overwriting individual files and directory trees
- Overwriting free space
- Wiping block devices, in overwrite or discard mode
- An exact number of passes, with optional verification of the last pass
- Terminal progress output, an optional window, or a JSON report for scripts

`Smog` is licensed under the GNU General Public License, version 3 only (GPL-3.0-only). The name and the logo are reserved. See the [Trademark Policy](https://github.com/orbitbits/smog/blob/main/TRADEMARK_POLICY.md).

## Limits

- **Copy-on-write and log-structured filesystems** (such as btrfs, zfs, bcachefs and f2fs) write new data to other blocks. Old blocks may remain until they are reused. Snapshots can keep the data.
- **SSDs and flash storage** may remap writes and keep spare blocks that overwriting cannot reach.
- **Hard links:** the content is overwritten for every name, but only the name you gave is removed.
- **Free space** wiping does not reach reserved blocks, filesystem metadata or SSD spare blocks.
- **Devices in discard mode** depend on the drive. The drive decides if and when the data is erased.
