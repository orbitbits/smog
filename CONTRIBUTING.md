# Contributing to `smog`

First off, thank you for considering contributing to `smog`! We welcome all contributions, from bug fixes and documentation updates to new features.

This document serves as a guide for developers to set up their environment and follow our development workflow.

## 1. Preparing the Development Environment

`smog` is developed in Rust (`version 1.93.1`) and runs specifically on POSIX systems (Linux/Unix). Before you start, ensure your environment has the following tools installed:

## Required System Dependencies

- **A Wayland or X11 session**: Optional. Needed only if you want to test `SMOG_USE_GUI=1`. The window is built in (Iced) and needs the client libraries listed in the README, such as `libxkbcommon`. No external program is required.

## Required Development Tools

- **Rust Toolchain**: Install Rust via [rustup](https://rustup.rs/). The project builds on the stable channel.
- **Git**: For version control.

## 2. Forking and Cloning

If you plan to fix a bug or add a feature, create a fork of `smog` and clone it locally:

```bash
git clone https://github.com/<your-username>/smog.git
cd smog
```

## 3. Developing and Running Tests

You can navigate to the workspace, modify the `smog` application code, and run tests.

### Build the Project

```bash
cargo build
```

### Run Automated Tests

`smog` comes with integration test suites. To execute them (which will spin up temporary directories and securely shred fake files to validate the logic):

```sh
cargo test
```

## 4. Linting and Formatting

We use standard Rust tooling to enforce code quality. Run the following checks locally before committing to ensure the CI will pass:

```bash
# Check if the code formats correctly
cargo fmt

# Look for common mistakes and unoptimized patterns
cargo clippy -- -D warnings
```

## 5. Generating the Changelog

`smog` uses [`git-cliff`](https://git-cliff.org/) to automatically generate the `CHANGELOG.md` file dynamically using the Conventional Commits specification.

1. Ensure your commits are following [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/) formats (`feat: ...`, `fix: ...`, `chore: ...`).
2. Generate or update the changelog locally using `cargo`:

```bash
# First, ensure you have the generation tool installed

# For Any distro Linux
cd /tmp
wget https://github.com/orhun/git-cliff/releases/download/v1.3.1/git-cliff-1.3.1-x86_64-unknown-linux-musl.tar.gz
tar -xzf git-cliff-1.3.1-x86_64-unknown-linux-musl.tar.gz
sudo mv git-cliff-*/git-cliff /usr/local/bin/
sudo chmod +x /usr/local/bin/git-cliff

# For Arch Linux
sudo pacman -S git-cliff

# Then, run it at the root of the project:
git-cliff --offline -o CHANGELOG.md
```

## 6. Submitting a Pull Request

At this point, you're ready to make your changes public!

1. Commit your changes (e.g. `git commit -m "feat(module): added a new shred feature"`).
2. Push your branch to GitHub.
3. Open a Pull Request from your repository to our `main` branch.
4. Ensure you fill out the pull request template properly, explaining what changed.

We utilize GitHub Actions to automatically check that your code formats correctly, passes the integration tests, and has no `clippy` warnings.

Thank you for your contribution!
