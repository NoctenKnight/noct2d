#!/usr/bin/env sh
set -eu

REPO="noctenknight/noct2d"
INSTALL_DIR="${NOCT2D_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Darwin)
    case "$ARCH" in
      arm64|aarch64) TARGET="aarch64-apple-darwin" ;;
      x86_64)        TARGET="x86_64-apple-darwin" ;;
      *) echo "Unsupported macOS architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Linux)
    case "$ARCH" in
      x86_64|amd64)  TARGET="x86_64-unknown-linux-gnu" ;;
      arm64|aarch64) TARGET="aarch64-unknown-linux-gnu" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS (use Windows release zip or 'cargo install noct2d')" >&2
    exit 1
    ;;
esac

URL="https://github.com/$REPO/releases/latest/download/noct2d-$TARGET.tar.gz"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading noct2d ($TARGET)..."
curl -fsSL "$URL" -o "$TMP_DIR/noct2d.tar.gz"
tar -xzf "$TMP_DIR/noct2d.tar.gz" -C "$TMP_DIR"

mkdir -p "$INSTALL_DIR"
mv "$TMP_DIR/noct2d" "$INSTALL_DIR/noct2d"
chmod +x "$INSTALL_DIR/noct2d"

echo "Installed noct2d to $INSTALL_DIR/noct2d"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add $INSTALL_DIR to your PATH: export PATH=\"$INSTALL_DIR:\$PATH\"" ;;
esac
