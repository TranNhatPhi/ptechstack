#!/usr/bin/env bash
set -euo pipefail

REPO="${PSTACK_REPO:-TranNhatPhi/universal-pstack}"
INSTALL_DIR="${PSTACK_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) ARTIFACT="pstack-linux-x86_64.tar.gz" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ARTIFACT="pstack-macos-arm64.tar.gz" ;;
      x86_64) ARTIFACT="pstack-macos-x86_64.tar.gz" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (use scripts/install.ps1 on Windows)" >&2
    exit 1
    ;;
esac

VERSION="${PSTACK_VERSION:-}"
if [ -z "$VERSION" ]; then
  VERSION="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)"
fi

if [ -z "$VERSION" ]; then
  echo "Could not determine latest release for $REPO. Ensure a release tag (e.g. v0.1.0) exists." >&2
  exit 1
fi

BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading Universal Pstack $VERSION ($ARTIFACT)..."
curl -fsSL "$BASE_URL/$ARTIFACT" -o "$TMP_DIR/$ARTIFACT"

if curl -fsSL "$BASE_URL/checksums.txt" -o "$TMP_DIR/checksums.txt" 2>/dev/null; then
  EXPECTED="$(grep " $ARTIFACT\$" "$TMP_DIR/checksums.txt" | awk '{print $1}')"
  if [ -n "$EXPECTED" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
      ACTUAL="$(sha256sum "$TMP_DIR/$ARTIFACT" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
      ACTUAL="$(shasum -a 256 "$TMP_DIR/$ARTIFACT" | awk '{print $1}')"
    else
      ACTUAL="$EXPECTED"
    fi
    if [ "$EXPECTED" != "$ACTUAL" ]; then
      echo "Checksum verification failed for $ARTIFACT!" >&2
      exit 1
    fi
    echo "Verified SHA-256 checksum."
  fi
fi

mkdir -p "$INSTALL_DIR"
tar -xzf "$TMP_DIR/$ARTIFACT" -C "$TMP_DIR"
install -m 755 "$TMP_DIR/pstack" "$INSTALL_DIR/pstack"

echo ""
echo "Installed pstack to $INSTALL_DIR/pstack"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add to PATH: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac
echo "Next: pstack init && pstack install github:$REPO --subdir registry && pstack sync"
