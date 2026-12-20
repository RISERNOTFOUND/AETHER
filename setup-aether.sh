#!/bin/sh
set -eu

echo "AETHER setup"
echo "This installs Rust if needed, downloads dependencies, and builds AETHER."

if ! command -v cargo >/dev/null 2>&1; then
    if command -v brew >/dev/null 2>&1; then
        echo "Installing Rust with Homebrew..."
        brew install rust
    elif command -v rustup >/dev/null 2>&1; then
        rustup default stable
    else
        echo "Rust is not installed."
        echo "Install it with: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
        exit 1
    fi
fi

echo "Rust: $(cargo --version)"
echo "Building AETHER in release mode..."
cargo build --release

exe="$(cd "$(dirname "$0")" && pwd)/target/release/aether-browser"
if [ ! -x "$exe" ]; then
    echo "The build completed without producing $exe" >&2
    exit 1
fi

echo "AETHER built successfully:"
echo "$exe"
printf "Launch AETHER now? [y/N] "
read -r answer
case "$answer" in
    y|Y|yes|YES)
        "$exe" &
        ;;
esac
