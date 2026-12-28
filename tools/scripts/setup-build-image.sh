#!/usr/bin/env bash
# Prepares the rockylinux:9 container that builds the release binary. Its glibc
# (2.34) makes the binary run on every supported Debian, Ubuntu, Fedora and
# RHEL-like distribution.
# Usage: setup-build-image.sh, as root, inside the container
set -euo pipefail

dnf --quiet --assumeyes install gcc git gzip make tar
curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs |
  sh -s -- -y --quiet --profile minimal --default-toolchain none
