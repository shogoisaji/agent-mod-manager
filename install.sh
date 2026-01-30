#!/bin/sh
set -e

REPO="shogoisaji/agent-mod-manager"
BINARY_NAME="amm"

# Detect OS and Arch
OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
    Linux)
        ASSET_OS="linux"
        ;;
    Darwin)
        ASSET_OS="macos"
        ;;
    *)
        echo "Unsupported OS: $OS"
        exit 1
        ;;
esac

case "$ARCH" in
    x86_64)
        ASSET_ARCH="amd64"
        ;;
    arm64|aarch64)
        if [ "$OS" = "Darwin" ]; then
            ASSET_ARCH="arm64"
        else
            # Assuming we only build x86_64 for Linux for now based on release.yml
            # If you add linux-arm64/aarch64 later, update this.
             echo "Unsupported Architecture on Linux: $ARCH"
             exit 1
        fi
        ;;
    *)
        echo "Unsupported Architecture: $ARCH"
        exit 1
        ;;
esac

ASSET_NAME="amm-${ASSET_OS}-${ASSET_ARCH}"

# Determine install directory
INSTALL_DIR="$HOME/.local/bin"
if [ -n "$CARGO_HOME" ]; then
    INSTALL_DIR="$CARGO_HOME/bin"
fi

# Check if INSTALL_DIR is in PATH, if not warn user
case ":$PATH:" in
    *":$INSTALL_DIR:"*) ;;
    *) echo "Warning: $INSTALL_DIR is not in your PATH." ;;
esac

mkdir -p "$INSTALL_DIR"

echo "Downloading $ASSET_NAME from latest release..."
LATEST_URL="https://github.com/$REPO/releases/latest/download/$ASSET_NAME"

TEMP_FILE=$(mktemp)
curl -fsSL "$LATEST_URL" -o "$TEMP_FILE"

chmod +x "$TEMP_FILE"
mv "$TEMP_FILE" "$INSTALL_DIR/$BINARY_NAME"

echo "Successfully installed $BINARY_NAME to $INSTALL_DIR/$BINARY_NAME"
echo "Run '$BINARY_NAME' to start."
