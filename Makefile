# ----- Smog Makefile -----
# `make` lists the targets. The version comes from Cargo.toml.

VERSION_NOW := $(shell tools/scripts/version.sh)
BINARY := dist/smog-$(VERSION_NOW)-linux-x86_64
BRANCH := $(shell git branch --show-current 2>/dev/null)
REMOTES := $(shell git remote 2>/dev/null)

.DEFAULT_GOAL := help

.PHONY: help version build release check fmt fmt-check clippy test tests lint-scripts \
	audit deny man docs-version docs-version-check third-party changelog generated-check \
	dist deb rpm arch packages lint-packages test-packages bump hooks clean \
	sync-release push push-lease

help: ## Show this help
	@echo "Smog $(VERSION_NOW)"
	@awk 'BEGIN { FS = ":.*## " } \
		/^##@/ { printf "\n%s\n", substr($$0, 5) } \
		/^[a-z-]+:.*## / { printf "  make %-20s %s\n", $$1, $$2 }' $(MAKEFILE_LIST)

version: ## Print the version
	@echo $(VERSION_NOW)

##@ Development

build: ## Build the debug binary
	cargo build --locked

release: ## Build the optimized binary
	cargo build --release --locked

check: fmt-check clippy test ## Check format, lints and tests

fmt: ## Format the code
	cargo fmt --all

fmt-check:
	cargo fmt --all -- --check

clippy: ## Run Clippy, with warnings as errors
	cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

test: ## Run the tests
	cargo test --workspace --locked

tests: test

lint-scripts: ## Check the shell scripts and the workflows
	shellcheck tools/*.sh tools/scripts/*.sh packaging/*.sh hooks/*
	actionlint

audit: ## Look for known vulnerabilities (cargo-audit)
	cargo audit

deny: ## Check licenses, sources and advisories (cargo-deny)
	cargo deny check

hooks: ## Enable the Git hooks of the project in this clone
	git config core.hooksPath hooks

##@ Generated files

man: ## Generate the man page (pandoc)
	tools/scripts/man.sh

docs-version: ## Create or update docs/site/<version>
	tools/scripts/sync-docs-version.sh update

docs-version-check: ## Check docs/site/<version>
	tools/scripts/sync-docs-version.sh check

third-party: ## Generate LICENSE-THIRD-PARTY.md
	tools/scripts/third-party.sh

changelog: ## Generate CHANGELOG.md (git-cliff)
	tools/scripts/changelog.sh

generated-check: docs-version-check man third-party ## Fail when a generated file is outdated
	git diff --exit-code -- docs/man/dist LICENSE-THIRD-PARTY.md

##@ Packages (in dist/)

dist: release ## Copy the release binary and write SHA256SUMS
	install -Dm755 target/release/smog $(BINARY)
	cd dist && sha256sum $(notdir $(BINARY)) > SHA256SUMS

deb: dist ## Build the Debian package
	packaging/build.sh deb

rpm: dist ## Build the RPM package
	packaging/build.sh rpm

arch: dist ## Build the Arch Linux package
	packaging/build.sh arch

packages: deb rpm arch ## Build the three packages

lint-packages: ## Run lintian, rpmlint and namcap (container)
	packaging/check.sh lint deb
	packaging/check.sh lint rpm
	packaging/check.sh lint arch

test-packages: ## Install, run and remove the packages (container)
	packaging/check.sh test deb
	packaging/check.sh test rpm
	packaging/check.sh test arch

clean: ## Remove target/ and dist/
	cargo clean
	rm -rf dist

##@ Release

bump: ## Set a new version: make bump VERSION=X.Y.Z
	@tools/scripts/bump.sh "$(VERSION)"

sync-release: ## Bring the GitHub release to main and send it to the other remotes
	@test "$(BRANCH)" = main || { echo "Switch to main first" >&2; exit 1; }
	git pull --ff-only --tags origin main
	@tag="v$$(tools/scripts/version.sh)"; \
	git rev-parse -q --verify "refs/tags/$$tag" >/dev/null || { echo "$$tag was not released yet" >&2; exit 1; }; \
	for remote in $(filter-out origin,$(REMOTES)); do \
		echo "  pushing main and $$tag to $$remote..."; \
		git push $$remote main "$$tag" || exit 1; \
	done

push: ## Push the current branch to every remote
	@echo "Push normal → branch: $(BRANCH)"
	@for remote in $(REMOTES); do \
		echo "  pushing to $$remote..."; \
		git push $$remote $(BRANCH); \
	done

push-lease: ## Push with --force-with-lease to every remote
	@echo "Push --force-with-lease → branch: $(BRANCH)"
	@for remote in $(REMOTES); do \
		echo "  pushing to $$remote..."; \
		git push --force-with-lease $$remote $(BRANCH); \
	done
