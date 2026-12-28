#!/usr/bin/env bash
# Signs dist/SHA256SUMS into dist/SHA256SUMS.sig. Used only by the release jobs.
# The key comes from GPG_PRIVATE_KEY, GPG_PASSPHRASE and GPG_KEY_ID and is imported
# into a temporary keyring, which disappears with the CI machine.
set -euo pipefail

if [ -z "${CI:-}" ]; then
  echo "Releases are signed only in CI" >&2
  exit 1
fi

cd "$(dirname -- "$0")/../../dist"
: "${GPG_PRIVATE_KEY:?is not set}" "${GPG_PASSPHRASE:?is not set}" "${GPG_KEY_ID:?is not set}"

umask 077
GNUPGHOME=$(mktemp -d)
export GNUPGHOME

printf '%s\n' "$GPG_PRIVATE_KEY" | gpg --batch --quiet --import
printf '%s\n' "$GPG_PASSPHRASE" | gpg --batch --yes --pinentry-mode loopback \
  --passphrase-fd 0 --local-user "$GPG_KEY_ID" --output SHA256SUMS.sig --detach-sign SHA256SUMS
chmod 644 SHA256SUMS.sig

gpg --batch --verify SHA256SUMS.sig SHA256SUMS
sha256sum --check SHA256SUMS
