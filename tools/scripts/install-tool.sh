#!/usr/bin/env bash
# Installs a pinned tool for CI, after checking its SHA256.
# Usage: install-tool.sh <pandoc|git-cliff> <directory>
set -euo pipefail

tool="${1:-}"
dir="${2:-}"
if [ -z "$dir" ]; then
  echo "Usage: $0 <pandoc|git-cliff> <directory>" >&2
  exit 2
fi

case "$tool" in
pandoc)
  version=3.11
  sha256=37edb3bbcf722f921a009941bf5874e2e0c09263226c9b4a2d980788cb062ab6
  url="https://github.com/jgm/pandoc/releases/download/${version}/pandoc-${version}-linux-amd64.tar.gz"
  member="pandoc-${version}/bin/pandoc"
  ;;
git-cliff)
  version=2.14.2
  sha256=fa21e2fc70046fcfd0e43e5e4613873ab799aff3d9dc8559c00d31b270e417d0
  url="https://github.com/orhun/git-cliff/releases/download/v${version}/git-cliff-${version}-x86_64-unknown-linux-musl.tar.gz"
  member="git-cliff-${version}/git-cliff"
  ;;
*)
  echo "Unknown tool: $tool" >&2
  exit 2
  ;;
esac

work=$(mktemp -d)
curl --fail --location --show-error --silent --retry 5 --retry-all-errors \
  --output "$work/archive.tar.gz" "$url"
echo "$sha256  $work/archive.tar.gz" | sha256sum --check --quiet
tar -xzf "$work/archive.tar.gz" -C "$work" "$member"
mkdir -p "$dir"
install -m755 "$work/$member" "$dir/$tool"
"$dir/$tool" --version | head -n 1
