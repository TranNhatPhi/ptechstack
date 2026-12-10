#!/usr/bin/env bash
set -euo pipefail

REPO="${PTECHSTACK_REPO:-TranNhatPhi/ptechstack}"
INSTALL_DIR="${PTECHSTACK_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) ARTIFACT="ptechstack-linux-x86_64.tar.gz" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ARTIFACT="ptechstack-macos-arm64.tar.gz" ;;
      x86_64) ARTIFACT="ptechstack-macos-x86_64.tar.gz" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (use scripts/install.ps1 on Windows)" >&2
    exit 1
    ;;
esac

VERSION="${PTECHSTACK_VERSION:-}"
if [ -z "$VERSION" ]; then
  LATEST_URL="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" 2>/dev/null || true)"
  case "$LATEST_URL" in
    */tag/*) VERSION="${LATEST_URL##*/tag/}" ;;
  esac
fi
if [ -z "$VERSION" ]; then
  VERSION="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n 1)"
fi

if [ -z "$VERSION" ]; then
  echo "No published release found yet for $REPO. Check https://github.com/$REPO/releases" >&2
  exit 1
fi

BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading Ptechstack $VERSION ($ARTIFACT)..."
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
install -m 755 "$TMP_DIR/ptechstack" "$INSTALL_DIR/ptechstack"
if [ -f "$TMP_DIR/ptechstack-api" ]; then
  install -m 755 "$TMP_DIR/ptechstack-api" "$INSTALL_DIR/ptechstack-api"
fi
if [ -f "$TMP_DIR/ptechstack-worker" ]; then
  install -m 755 "$TMP_DIR/ptechstack-worker" "$INSTALL_DIR/ptechstack-worker"
fi

echo ""
echo "Installed ptechstack to $INSTALL_DIR/ptechstack"
if [ -f "$INSTALL_DIR/ptechstack-api" ]; then
  echo "Installed ptechstack-api to $INSTALL_DIR/ptechstack-api"
fi
if [ -f "$INSTALL_DIR/ptechstack-worker" ]; then
  echo "Installed ptechstack-worker to $INSTALL_DIR/ptechstack-worker"
fi
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add to PATH: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac
echo "Next: ptechstack doctor --fix && ptechstack budget"
