---
layout: doc
part: 4
section: Requirements
menu: smog
version: "0.4.0"
doc_product: smog
logo: https://raw.githubusercontent.com/orbitbits/smog/refs/heads/main/.github/logo/compact/smog-bg-black.svg
title: What your machine needs
description: Turn data into unreadable noise.
date: 2026-04-16 19:50:02 -0300
tags: [Rust, CLI, Data Destruction, Security, Privacy, Entropy, Secure Deletion]
permalink: /smog/documentation/0.4.0/requirements/
---

<!-- markdownlint-disable MD025 -->

# Requirements

`Smog` runs on Linux. It needs no external program: the window (`SMOG_USE_GUI=1`) is built in.

The window needs a Wayland or X11 session, and these client libraries at run time:

- `libxkbcommon` (both sessions)
- `wayland-client` (Wayland)
- `libX11`, `libX11-xcb`, `libXcursor`, `libXi` and `libxkbcommon-x11` (X11)

The terminal mode does not need them.

> Note: versions before 0.4.0 used `zenity` for the window (`SMOG_USE_ZENITY=1`). `zenity` is no longer used. Use `SMOG_USE_GUI=1` instead.
