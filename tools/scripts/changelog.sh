#!/usr/bin/env sh
# Generates the changelog from the commits with git-cliff.
# Usage: changelog.sh [full|notes]
#   full   writes CHANGELOG.md (default)
#   notes  prints only the section of the current version
set -eu

cd "$(dirname -- "$0")/../.."

if ! command -v git-cliff >/dev/null 2>&1; then
  echo "git-cliff not found. Install it: https://git-cliff.org/docs/installation" >&2
  exit 1
fi

tag="v$(tools/scripts/version.sh)"
if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
  released=true
else
  released=false
fi

case "${1:-full}" in
full)
  if "$released"; then
    git-cliff --offline --config cliff.toml --output CHANGELOG.md
  else
    git-cliff --offline --config cliff.toml --tag "$tag" --output CHANGELOG.md
  fi
  ;;
notes)
  if "$released"; then
    git-cliff --offline --config cliff.toml --latest --strip header
  else
    git-cliff --offline --config cliff.toml --unreleased --tag "$tag" --strip header
  fi
  ;;
*)
  echo "Usage: $0 [full|notes]" >&2
  exit 2
  ;;
esac
