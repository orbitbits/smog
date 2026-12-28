#!/usr/bin/env sh
# smog Installer (Linux)
# Author: William C. Canin <https://williamcanin.github.io>
#
# --- Usage:
# Install the latest version
# curl -fsSL https://orbitbits.com/smog/linux.sh | sh
#
# Install a specific version
# curl -fsSL https://orbitbits.com/smog/linux.sh | sh -s -- 0.3.1
#
# List versions
# curl -fsSL https://orbitbits.com/smog/linux.sh | sh -s -- --versions
#
# Uninstall
# curl -fsSL https://orbitbits.com/smog/linux.sh | sh -s -- --uninstall
#
set -eu

# ===== Config =====
NAME="smog"
REPO="orbitbits/smog"
RELEASES_URL="https://github.com/${REPO}/releases"
INSTALL_DIR="/usr/local/bin"
MAN_DIR="/usr/local/share/man/man1"
ARCH="x86_64"
BINARY_SUFFIX="linux-${ARCH}"
SUDO=""
TMP_DIR=""

# ===== UI =====
title()   { printf '\033[0;35m[ %s ]\033[0m\n' "$1"; }
info()    { printf '\033[0;36m-> %s\033[0m\n' "$1"; }
warn()    { printf '\033[0;33m! %s\033[0m\n' "$1"; }
error()   { printf '\033[0;31mx %s\033[0m\n' "$1" >&2; }
success() { printf '\033[0;32m* %s\033[0m\n' "$1"; }

cleanup() {
  if [ -n "$TMP_DIR" ]; then rm -rf "$TMP_DIR"; fi
}

# ===== Checks =====
check_environment() {
  if [ "$(uname -s)" != "Linux" ]; then
    error "Linux only"
    exit 1
  fi
  if [ "$(uname -m)" != "$ARCH" ]; then
    error "Only ${ARCH} supported"
    exit 1
  fi
  for tool in curl sha256sum; do
    if ! command -v "$tool" >/dev/null 2>&1; then
      error "$tool is required"
      exit 1
    fi
  done
}

# ===== Root handling =====
# sudo and doas ask for the password on the terminal, not on stdin, so this
# also works when the script is piped into sh.
require_root() {
  if [ "$(id -u)" -eq 0 ]; then
    SUDO=""
  elif command -v sudo >/dev/null 2>&1; then
    SUDO="sudo"
  elif command -v doas >/dev/null 2>&1; then
    SUDO="doas"
  else
    error "Root privileges required (sudo/doas not found)"
    exit 1
  fi
}

# ===== List versions =====
# The only step that uses api.github.com, which allows 60 unauthenticated
# requests per hour per IP.
list_versions() {
  title "Available versions"

  VERSIONS=$(curl -fsSL "https://api.github.com/repos/${REPO}/releases?per_page=100" \
    | sed -n 's/^ *"tag_name": *"v\([^"]*\)".*/\1/p' \
    | sort -V) || VERSIONS=""

  if [ -z "$VERSIONS" ]; then
    error "Could not list the versions (the GitHub API limit may have been reached)"
    error "See them at: ${RELEASES_URL}"
    exit 1
  fi

  printf '%s\n' "$VERSIONS"
}

# ===== Uninstall =====
uninstall() {
  title "Uninstalling $NAME"

  if [ -f "${INSTALL_DIR}/${NAME}" ]; then
    require_root
    $SUDO rm -f "${INSTALL_DIR}/${NAME}" "${MAN_DIR}/${NAME}.1"
    success "Removed from ${INSTALL_DIR}"
  else
    warn "Not installed"
  fi
}

# ===== Install =====
# The address of the latest release ends with its tag: .../releases/tag/v0.4.0
latest_version() {
  curl -fsSL --retry 3 -o /dev/null -w '%{url_effective}' "${RELEASES_URL}/latest" \
    | sed -n 's#.*/tag/v##p'
}

# The man page is optional: versions before 0.4.0 do not have one.
install_man_page() {
  MAN_URL="https://raw.githubusercontent.com/${REPO}/v${VERSION}/docs/man/dist/${NAME}.1"
  if curl -fsSL --retry 3 "$MAN_URL" -o "${TMP_DIR}/${NAME}.1" 2>/dev/null; then
    $SUDO install -Dm644 "${TMP_DIR}/${NAME}.1" "${MAN_DIR}/${NAME}.1"
    success "Man page installed"
  else
    warn "This version has no man page"
  fi
}

# $1: version to install, with or without the leading "v" (default: latest)
install_binary() {
  title "$NAME Installer"

  VERSION="${1:-}"
  VERSION="${VERSION#v}"
  if [ -z "$VERSION" ]; then
    VERSION=$(latest_version) || VERSION=""
  fi
  case "$VERSION" in
    "" | *[!0-9.]*)
      error "Failed to resolve version"
      exit 1
      ;;
  esac

  BIN_NAME="${NAME}-${VERSION}-${BINARY_SUFFIX}"
  DOWNLOAD_URL="${RELEASES_URL}/download/v${VERSION}"
  TMP_DIR=$(mktemp -d)

  info "Version: $VERSION"
  info "Download: ${DOWNLOAD_URL}/${BIN_NAME}"

  if ! curl -fL --retry 3 --progress-bar "${DOWNLOAD_URL}/${BIN_NAME}" -o "${TMP_DIR}/${BIN_NAME}" \
    || ! curl -fsSL --retry 3 "${DOWNLOAD_URL}/SHA256SUMS" -o "${TMP_DIR}/SHA256SUMS"; then
    error "Download failed"
    exit 1
  fi

  EXPECTED=$(awk -v name="$BIN_NAME" '$2 == name || $2 == "*" name { print $1 }' "${TMP_DIR}/SHA256SUMS")
  ACTUAL=$(sha256sum "${TMP_DIR}/${BIN_NAME}" | cut -d ' ' -f 1)
  if [ -z "$EXPECTED" ] || [ "$EXPECTED" != "$ACTUAL" ]; then
    error "The SHA256 of the binary does not match SHA256SUMS. Nothing was installed."
    exit 1
  fi
  success "SHA256 verified: $ACTUAL"

  title "Installing to ${INSTALL_DIR}"
  require_root
  $SUDO install -Dm755 "${TMP_DIR}/${BIN_NAME}" "${INSTALL_DIR}/${NAME}"
  install_man_page

  success "Installation complete!"
  info "Run: ${NAME}"
}

# Everything runs from main, called on the last line, so a download of this
# script that is cut short does not execute half of it.
main() {
  trap cleanup EXIT
  trap 'exit 1' HUP INT TERM
  check_environment

  case "${1:-}" in
    --versions) list_versions ;;
    --uninstall) uninstall ;;
    -*)
      error "Unknown option: $1"
      exit 1
      ;;
    *) install_binary "${1:-}" ;;
  esac
}

main "$@"
