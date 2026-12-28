# Contributing to `smog`

Thank you for your interest in contributing to `smog`. Bug fixes, documentation and new features are welcome.

This guide explains how to set up a development environment, the project layout, and the workflow for changes and releases.

Contributions are licensed under GPL-3.0-only, the license of the project. By submitting a contribution, you agree to license it under that license.

## 1. Development environment

`smog` is written in Rust. The toolchain is pinned in `rust-toolchain.toml`:

- Rust 1.94.1, with `rustfmt` and `clippy`. Install [rustup](https://rustup.rs/) and the toolchain is installed on the first build.
- `git`.
- Linux. `smog` targets POSIX systems, and only Linux is supported for releases.

Optional tools:

- A Wayland or X11 session, to test the window (`SMOG_USE_GUI=1`). The window is built in (Iced). It needs the client libraries listed in the README.
- `pandoc`, to generate the man page (`make man`).
- `shellcheck` and `actionlint`, for `make lint-scripts`.
- `cargo-audit` and `cargo-deny`, for `make audit` and `make deny`.
- `docker` or `podman`, for the package checks.

## 2. Project layout

```text
smog/             Rust crate: src/ (the program) and tests/ (integration tests)
docs/man/         Man page source (smog.md) and the generated page (dist/smog.1)
docs/site/        Documentation published on orbitbits.com, one folder per version
docs/tutorials/   Notes for maintainers
packaging/        Debian and RPM packaging: build.sh, check.sh, smoke.sh and package files
tools/linux.sh    Installer script published at orbitbits.com/smog/linux.sh
tools/scripts/    Helper scripts used by the Makefile and the CI
hooks/            Git hooks (pre-commit and commit-msg)
.github/          GitHub workflows, templates and the logo
.gitlab/          GitLab CI jobs for the release mirror
```

Generated files are `CHANGELOG.md`, `LICENSE-THIRD-PARTY.md` and `docs/man/dist/`. Do not edit them by hand. Regenerate them with `make`.

## 3. Make targets

Run `make` without arguments to list the targets.

| Target | What it does |
|---|---|
| `make build` | Build the debug binary |
| `make release` | Build the optimized binary in `target/release/smog` |
| `make check` | Check the format, run Clippy with warnings as errors, and run the tests |
| `make fmt` | Format the code |
| `make test` | Run the tests |
| `make lint-scripts` | Run `shellcheck` and `actionlint` |
| `make audit` | Look for known vulnerabilities (`cargo-audit`) |
| `make deny` | Check licenses, sources and advisories (`cargo-deny`) |
| `make hooks` | Enable the Git hooks of the project in your clone |
| `make man` | Generate `docs/man/dist/smog.1` (needs `pandoc`) |
| `make docs-version` | Create or update `docs/site/<version>` |
| `make docs-version-check` | Check `docs/site/<version>` |
| `make third-party` | Generate `LICENSE-THIRD-PARTY.md` |
| `make changelog` | Generate `CHANGELOG.md` with `git-cliff` |
| `make generated-check` | Fail when a generated file is outdated |
| `make dist` | Copy the release binary to `dist/` and write `SHA256SUMS` |
| `make deb` | Build the Debian package in `dist/` |
| `make rpm` | Build the RPM package in `dist/` |
| `make lint-packages` | Run `lintian` and `rpmlint` in containers |
| `make test-packages` | Install, run and remove the packages in containers |
| `make clean` | Remove `target/` and `dist/` |

Enable the Git hooks once per clone:

```sh
make hooks
```

The `pre-commit` hook runs `make check`. The `commit-msg` hook rejects messages that are not Conventional Commits.

## 4. Tests

Run the tests with:

```sh
make test
```

The tests use temporary directories. They never use real block devices or personal files. Do not add a test that writes to a device, to your home directory or to a path outside a temporary directory.

## 5. Commit messages

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), for example `feat(cli): add a flag` or `fix: keep the file size with --keep`.

The changelog is generated from the commit messages with `make changelog`. Do not edit `CHANGELOG.md` by hand. It is regenerated at release time.

## 6. Documentation

When your change affects the behavior, the options, the environment variables or the install steps, update the documentation in the same change:

- The man page source: `docs/man/smog.md`. Run `make man` and commit the generated `docs/man/dist/smog.1` when it changes.
- The website pages: `docs/site/<version>/`. The folder of the current version is kept up to date. A new release gets a new folder, created with `make docs-version`. Published versions are not changed.
- `README.md`, when it is out of date.

`make docs-version-check` and `make generated-check` run in the CI.

## 7. Packages

Build the packages from the release binary:

```sh
make deb
make rpm
```

`make deb` and `make rpm` build the release binary with `make dist` first. A package carries exactly the binary in `dist/`. The packaging script uses a container when `dpkg-deb` or `rpmbuild` is not installed.

Check the packages:

```sh
make lint-packages
make test-packages
```

Both run in containers (`docker` or `podman`). The container is started by `packaging/check.sh`, so nothing is installed on your system.

## 8. Releases

A release is made from `main`. The steps are:

1. Choose the new version, for example `0.4.1`, and run:

   ```sh
   make bump VERSION=0.4.1
   ```

   This sets the version in `Cargo.toml` and `Cargo.lock`, creates `docs/site/0.4.1`, and regenerates the man page and the changelog. Review the changes.

2. Commit the changes and merge them into `main`.

3. The `release.yml` workflow runs on the push to `main`. When the version has no tag yet, it runs the checks, builds the binary, signs `SHA256SUMS`, creates the tag `v<version>` and the GitHub release. It then asks the packaging repository to publish the DEB and RPM packages.

A version that already has a tag is not released again.

For the GitLab mirror, run `make sync-release` on `main` after the GitHub release exists. It pushes `main` and the tag to the other remotes.

### CI secrets

The workflows use these secrets. Set them in the repository settings. Never print them or commit them.

- `GPG_PRIVATE_KEY`, `GPG_PASSPHRASE`, `GPG_KEY_ID`: sign `SHA256SUMS` in the release job.
- `ORBITBITS_PACKAGING_TOKEN`: asks the packaging repository to publish the DEB and RPM packages.
- `ORBITBITS_SITE_TOKEN` (optional): asks the website to rebuild when `docs/site/` changes.
- `GIST_TOKEN` (optional): updates the CI and version badges.

## 9. Submitting a pull request

1. Create a branch from `main`.
2. Make your change and run `make check`.
3. Update the documentation, as described in section 6.
4. Push your branch and open a pull request against `main`. Fill in the pull request template.

Thank you for your contribution.
