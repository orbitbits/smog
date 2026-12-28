#!/usr/bin/env sh
# Sets a new version and refreshes everything derived from it.
# Usage: bump.sh X.Y.Z
set -eu

cd "$(dirname -- "$0")/../.."
new="${1:-}"

if ! printf '%s\n' "$new" | grep -Eqx '[0-9]+\.[0-9]+\.[0-9]+'; then
  echo "Usage: make bump VERSION=X.Y.Z" >&2
  exit 2
fi

old=$(tools/scripts/version.sh)
if [ "$old" = "$new" ]; then
  echo "The version is already $new" >&2
  exit 1
fi
if git rev-parse -q --verify "refs/tags/v$new" >/dev/null; then
  echo "v$new was already released" >&2
  exit 1
fi

sed -i "/^\[workspace\.package\]/,/^\[/s/^version = \"$old\"\$/version = \"$new\"/" Cargo.toml
cargo update --workspace --offline
make --no-print-directory docs-version man changelog

echo "Version: $old -> $new"
echo "Review the changes, update docs/site/$new and commit."
