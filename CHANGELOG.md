# Changelog

All notable changes to this project are documented in this file.
It is generated from the commits by git-cliff (`make changelog`). Do not edit it.

## [0.4.0] - 2026-12-28

### Features

- **installer:** Install from the GitHub releases ([7474802](https://github.com/orbitbits/smog/commit/7474802f5533c8f89b79377197588712d314cb21))

  The installer refuses a binary that does not match SHA256SUMS and also installs the man page.
- **packaging:** Add Debian and RPM packages ([05f2aa2](https://github.com/orbitbits/smog/commit/05f2aa205fc64f4a7b9c0c2bf4abc7b5fd1d1651))

  The packages carry the binary of the release, the man page and the shell completions. They are
  published in packages.orbitbits.com.

  The Makefile builds and checks everything: make help lists the commands.
- Smog is now free software under the GPL-3.0 ([dd3095a](https://github.com/orbitbits/smog/commit/dd3095ab81d44d806d73ba9d03acfdaf57387f26))

  The source code is public and licensed as GPL-3.0-only. The name and the logo stay reserved.
  smog --credits shows the license.
- **Breaking:** Built-in window and stable block device wipe ([e76ba54](https://github.com/orbitbits/smog/commit/e76ba546c19fad40c3d14e9a0dae9610637ecd8b))

  Window:
  - replace the Zenity dialogs with one Iced window for confirmation,
    progress and result, enabled by SMOG_USE_GUI=1
  - start the work only after the window opens, so a missing display never
    destroys anything
  - closing the window stops the operation and the report says so

  Block devices:
  - leave the experimental state
  - show model, size and partitions before the typed confirmation, in the
    terminal or in the window
  - refuse read-only and empty devices
  - discard in aligned pieces and fail when samples show that the device
    ignored it
  - reread the partition table after wiping a whole disk

  Credits show the new product and author pages. The unreleased --man
  option is removed.

  BREAKING CHANGE: SMOG_USE_ZENITY is replaced by SMOG_USE_GUI.
- **Breaking:** Safe targets, truthful results and new wipe options ([fd22802](https://github.com/orbitbits/smog/commit/fd22802222e4cf8a89fd8ea58f4fc0afbeca4610))

  Safety:
  - never follow symbolic links or replace neighbor files when renaming
  - refuse /, HOME and its ancestors; skip nested mount points
  - refuse block devices in use, including below LUKS, LVM and RAID
  - clean trash metadata and the trash of mounted volumes

  Results:
  - report every failure and return 1 on failure and 2 on invalid usage
  - keep working when the output is closed

  New options: --dry-run, --verify, --force, --keep, --free-space, --json,
  --completions and --man.

  Performance: one rename per file, fewer syncs, a user-space random
  generator and LTO. The binary no longer requires AVX2.

  BREAKING CHANGE: -n is the exact number of passes (default 3 for files),
  the exit status reflects failures and * no longer matches hidden files.

### Bug Fixes

- **deps:** Update dependencies with security advisories ([076f6b8](https://github.com/orbitbits/smog/commit/076f6b8db8b45e1a6bfe26a6edf3cc7316182937))

  serde_json and crossbeam-epoch had published advisories and the chacha20 version in use was yanked.
- **packaging:** Repair the Debian build paths and update the Arch files to 0.4.0 ([12dd862](https://github.com/orbitbits/smog/commit/12dd862fa060461cde5ff7963076b8eb24943144))
- **release:** Never rebuild or replace a published version ([1b72339](https://github.com/orbitbits/smog/commit/1b72339354cab3f64d7fe5116acb57218c12447d))

  The tag is created only after the build and the signature, so a failed run
  can be repeated. The git-cliff download is checked against its checksum.
- **installer:** Verify the binary against the published SHA256SUMS ([dc15836](https://github.com/orbitbits/smog/commit/dc15836ff6981ae15531e4439d2ba75f36909a5c))

## [0.3.0] - 2026-04-26

### Features

- Implement secure block-device wipe engine with auto mode and safeguards ([92f3264](https://github.com/orbitbits/smog/commit/92f3264dbcb0c3d682dea02849118a1daed947ef))

## [0.1.0] - 2026-04-26

### Bug Fixes

- Add permission in release_job: ([d36cc6a](https://github.com/orbitbits/smog/commit/d36cc6a8d2627a610c860f57fd6e4732b0556bb0))
- Change release: to release_job: in ci.yml ([3ba468b](https://github.com/orbitbits/smog/commit/3ba468b933bdadd142fb259f6d41aee9e06546fc))
- **clippy:** Use checked_div for percent calc (clean.rs:248) ([de52b51](https://github.com/orbitbits/smog/commit/de52b51881e271f2ab08c3c45f6f2d511d6c0e27))

  clippy::manual_checked_ops

  replace manual zero-check + division with:
  saturating_mul + checked_div

  avoids division by zero and passes -D warnings

