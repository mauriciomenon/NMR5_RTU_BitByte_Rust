#!/usr/bin/env bash
# Official Linux/macOS build: tests + release binary + tar.gz in dist/<os>/<arch>/.
# Usage (through the root wrappers): scripts/build_unix.sh debian amd64 | scripts/build_unix.sh macos arm64
# Exit codes: 0 ok, 1 build/test/scan failure, 2 wrong machine/folder or dirty tree, 3 missing tool.
set -euo pipefail
os=$1
arch=$2
cd "$(dirname "$0")/.."
root=$PWD

fail() {
    echo "ERRO: $2" >&2
    exit "$1"
}

case "$(uname -m)" in
    x86_64) machine=amd64 ;;
    aarch64 | arm64) machine=arm64 ;;
    *) machine=$(uname -m) ;;
esac
[ "$machine" = "$arch" ] || fail 2 "esta maquina e $machine, o comando e para $arch (sem build cruzado)"
case "$root" in
    /mnt/*) fail 2 "rode num clone no disco do Linux (ex.: ~/src/NMR5_RTU_BitByte_Rust), nao em $root" ;;
esac

command -v git >/dev/null || fail 3 "git nao encontrado"
command -v cargo >/dev/null || fail 3 "cargo nao encontrado: instale o Rust com rustup (https://rustup.rs)"
rustc_version=$(rustc --version | cut -d' ' -f2)
# gpui 0.2.2 uses let chains: Rust 1.88 or newer.
[ "$(printf '%s\n1.88.0\n' "$rustc_version" | sort -V | head -n1)" = 1.88.0 ] ||
    fail 3 "rustc $rustc_version e antigo (gpui 0.2.2 pede 1.88+): instale com rustup (https://rustup.rs) ou rode rustup update stable"
if [ "$os" = debian ]; then
    missing=""
    for p in build-essential pkg-config libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev libvulkan1; do
        dpkg -s "$p" >/dev/null 2>&1 || missing="$missing $p"
    done
    [ -z "$missing" ] || fail 3 "faltam pacotes: sudo apt install$missing"
else
    xcrun -f metal >/dev/null 2>&1 || fail 3 "metal nao encontrado: instale o Xcode (xcode-select --install nao basta)"
fi

if [ -n "$(git status --porcelain)" ]; then
    git status --short
    fail 2 "arvore com alteracoes nao commitadas; commite antes do build"
fi
source_id=$(git describe --tags --always --long 2>/dev/null || git rev-parse --short HEAD)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)
NMR5_BUILD_NUMBER=$(git rev-list --count HEAD)
NMR5_BUILD_DATE=$(date -u +%F)
NMR5_RUSTC_VERSION=$rustc_version
export NMR5_BUILD_NUMBER NMR5_BUILD_DATE NMR5_RUSTC_VERSION
echo "Source: $source_id  versao $version  build $NMR5_BUILD_NUMBER ($NMR5_BUILD_DATE)  rustc $rustc_version"

# Neutral paths in the binary.
export RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$root=nmr5-rtu-bitbyte-rust"
export CARGO_TARGET_DIR="$root/target/$os-$arch"
cargo test --release --lib || fail 1 "testes falharam"
cargo build --release --locked || fail 1 "cargo build falhou"
built="$CARGO_TARGET_DIR/release/nmr5-rtu-bitbyte-rust"
if grep -a -q -F "$HOME" "$built"; then
    fail 1 "o binario contem $HOME (dado pessoal)"
fi
echo "Varredura: 0 caminhos de usuario no binario"

name="nmr5-rtu-bitbyte-rust-$version-$os-$arch"
stage="$root/dist/.stage"
rm -rf "${stage:?}"
mkdir -p "$stage/$name"
cp "$built" "$stage/$name/$name"
cp README.md LICENSE "$stage/$name/"
tar -C "$stage" -czf "$stage/$name.tar.gz" "$name"
rm -rf "${stage:?}/$name"
out="$root/dist/$os/$arch"
rm -rf "${out:?}"
mkdir -p "$(dirname "$out")"
mv "$stage" "$out"
cd "$out"
if command -v sha256sum >/dev/null; then sha256sum ./*; else shasum -a 256 ./*; fi
cd "$root"
echo "Source: $source_id"
