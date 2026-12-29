---
name: release-packaging
description: Versions, changelog, signed releases on GitHub, DEB, RPM and Arch packages, the installer and the workflows of Smog. Use when changing the version, cliff.toml, packaging/, tools/, the Makefile or the .github/ workflows.
---

# Release and packaging

## One source for each thing

| What | Source | Command |
|---|---|---|
| Version | `Cargo.toml` | `make bump VERSION=X.Y.Z` |
| `CHANGELOG.md` | commits and `cliff.toml` | `make changelog` |
| Man page | `docs/man/smog.md` | `make man` |
| Site documentation | `docs/site/<version>/` | `make docs-version` |
| `LICENSE-THIRD-PARTY.md` | `Cargo.lock` | `make third-party` |
| Binary | `smog/` | `make dist` |
| DEB, RPM and Arch | `packaging/` and the binary in `dist/` | `make deb`, `make rpm`, `make arch` |

## What happens on main

`release.yml` runs on every push to `main` and stops when the version already has a
tag. Otherwise: checks, generated files, commit, binary, packages, package tests,
signature, tag, GitHub release and, at the end, the request to
`orbitbits/packaging`, which publishes the packages.

Releases exist only on GitHub. GitLab is a mirror that runs the tests;
`make sync-release` sends it `main` and the tag.

So merging a new version into `main` **is** the release. Do it only when the user
asks.

## Rules

- A published version is never rebuilt, replaced or retagged. Fix with a new one.
- The binary is built on the `ubuntu-22.04` runner because of its glibc (2.35). A newer
  runner would stop it from running on older distributions.
- No `container:` in the workflows: there, writing to `GITHUB_PATH` can remove the
  system folders from `PATH`, and that broke the first 0.4.0 release.
- The packages carry the binary of the release. They do not compile, download or run
  scripts during the installation.
- The DEB uses `xz`: `lintian` rejects the `zstd` that Ubuntu uses by default.
- The window libraries stay optional: Smog works on servers without them.
- A new file in a package goes into `packaging/build.sh`, `packaging/rpm/smog.spec`
  and `packaging/smoke.sh`. `packaging/arch/PKGBUILD.in` copies whatever `build.sh`
  prepared.
- The Arch package `smog` is not the AUR package `smog-bin`, which lives in `smog-aur`.
- Keep the artifact names `smog-deb`, `smog-rpm` and `smog-arch`:
  `orbitbits/packaging` receives them. Its `tools/config/publishers.yml` must list this repository.
- Workflows: minimum `permissions`, no secret in jobs that run on pull requests,
  external values through `env`, never inside the script text.
- Signing happens only in CI. Never ask for, read or print the key.

## Check

```sh
make lint-scripts generated-check
make packages lint-packages test-packages
```

`lint-packages` and `test-packages` need Docker or Podman and install nothing on this
system.
