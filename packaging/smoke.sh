#!/bin/sh
# Checks the installed package. Runs inside a disposable container, as root.
# Usage: smoke.sh <version|removed>
set -eu

fail() {
  echo "FAIL: $1" >&2
  exit 1
}

if [ "$1" = removed ]; then
  for path in /usr/bin/smog /usr/share/man/man1/smog.1.gz /usr/share/doc/smog; do
    [ ! -e "$path" ] || fail "$path was left behind"
  done
  echo "OK: removed"
  exit 0
fi

[ "$(smog --version)" = "smog $1" ] || fail "unexpected version"
smog --credits | grep -q 'GPL-3.0-only' || fail "the credits do not show the license"
for path in /usr/share/bash-completion/completions/smog \
  /usr/share/fish/vendor_completions.d/smog.fish; do
  [ -s "$path" ] || fail "$path is missing"
done
# Minimal images are configured to leave the man pages out.
if [ -e /usr/share/man/man1/smog.1.gz ]; then
  gzip -t /usr/share/man/man1/smog.1.gz || fail "the man page is damaged"
fi

# Smog refuses to destroy files as root, so the real run uses another user.
dir=$(mktemp -d)
echo secret >"$dir/file"
if smog "$dir/file" >/dev/null 2>&1; then fail "files must be refused as root"; fi
[ -e "$dir/file" ] || fail "the file was removed as root"
chown -R nobody "$dir"
setpriv --reuid=65534 --clear-groups smog "$dir/file" >/dev/null || fail "smog failed"
[ ! -e "$dir/file" ] || fail "the file still exists"
echo "OK: smog $1"
