#!/usr/bin/env bash
# Official Linux/macOS build: tests + release binary + packages in dist/<os>/<arch>/.
# Debian: .deb, .run (self-extracting) and .zip. macOS: .tar.gz (untested, see README-BUILD.txt).
# Usage (through the root wrappers): scripts/build_unix.sh debian amd64 | scripts/build_unix.sh macos arm64
# Exit codes: 0 ok, 1 build/test/scan failure, 2 wrong machine/folder or dirty tree, 3 missing tool.
set -euo pipefail
os=$1
arch=$2
cd "$(dirname "$0")/.."
root=$PWD
slug=nmr5-rtu-bitbyte-rust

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

# A non-login shell (wsl.exe -e bash -c) does not have the rustup folder in PATH.
cargo_home=${CARGO_HOME:-$HOME/.cargo}
rustup_home=${RUSTUP_HOME:-$HOME/.rustup}
[ ! -d "$cargo_home/bin" ] || PATH="$cargo_home/bin:$PATH"
command -v git >/dev/null || fail 3 "git nao encontrado"
command -v cargo >/dev/null || fail 3 "cargo nao encontrado: instale o Rust com rustup (https://rustup.rs)"
rustc_version=$(rustc --version | cut -d' ' -f2)
# gpui 0.2.2 uses let chains: Rust 1.88 or newer.
[ "$(printf '%s\n1.88.0\n' "$rustc_version" | sort -V | head -n1)" = 1.88.0 ] ||
    fail 3 "rustc $rustc_version e antigo (gpui 0.2.2 pede 1.88+): instale com rustup (https://rustup.rs) ou rode rustup update stable"
if [ "$os" = debian ]; then
    missing=""
    for p in build-essential pkg-config libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libfontconfig-dev \
        libvulkan1 dpkg-dev zip; do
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

# Neutral paths in the binary (the last matching prefix wins, so the most specific ones come last).
export RUSTFLAGS="--remap-path-prefix=$HOME=~ --remap-path-prefix=$cargo_home=cargo --remap-path-prefix=$rustup_home=rustup --remap-path-prefix=$root=$slug"
export CARGO_TARGET_DIR="$root/target/$os-$arch"
cargo test --release --lib || fail 1 "testes falharam"
cargo build --release --locked || fail 1 "cargo build falhou"
built="$CARGO_TARGET_DIR/release/$slug"
# Personal data gate: no home folder and no "/<user>/" path in the binary.
if grep -a -q -F -e "$HOME" -e "/$(id -un)/" "$built"; then
    fail 1 "o binario contem $HOME ou /$(id -un)/ (dado pessoal)"
fi
echo "Varredura: 0 caminhos de usuario no binario"

name="$slug-$version-$os-$arch"
stage="$root/dist/.stage"
rm -rf "${stage:?}"
mkdir -p "$stage/$name"
if [ "$os" = debian ]; then
    # App folder (the same in the .zip and inside the .run): binary, README.md, LICENSE.
    install -m 755 "$built" "$stage/$name/$slug"
    install -m 644 README.md LICENSE "$stage/$name/"
    (cd "$stage" && zip -q -r -X "$name.zip" "$name")

    # .run: scripts/run_header.sh + tar.gz of the app folder and its manifest (same scheme as the C++ version;
    # extracts to ~/.cache/nmr5_rtu/<slug>-<version>-<hash>/ and runs the binary).
    (cd "$stage" && find "$name" -type f -printf '%s %p\n' | LC_ALL=C sort) >"$stage/.nmr5-manifest"
    tar --owner=0 --group=0 --numeric-owner -czf "$stage/payload.tgz" -C "$stage" "$name" .nmr5-manifest
    sha=$(sha256sum "$stage/payload.tgz" | cut -c1-12)
    sed -e "s|@ID@|$slug-$version-$sha|" -e "s|@EXE_REL@|$name/$slug|" scripts/run_header.sh >"$stage/$name.run"
    cat "$stage/payload.tgz" >>"$stage/$name.run"
    chmod 755 "$stage/$name.run"
    rm -rf "${stage:?}/$name" "$stage/payload.tgz" "$stage/.nmr5-manifest"

    # .deb: command in /usr/bin, menu entry and icon; Depends from the libraries the binary links
    # (dpkg-shlibdeps) plus libvulkan1, which GPUI loads at run time.
    pkg="$stage/deb"
    install -D -m 755 "$built" "$pkg/usr/bin/$slug"
    install -D -m 644 "assets/linux/$slug.desktop" "$pkg/usr/share/applications/$slug.desktop"
    install -D -m 644 "assets/linux/$slug.png" "$pkg/usr/share/pixmaps/$slug.png"
    install -D -m 644 README.md "$pkg/usr/share/doc/$slug/README.md"
    install -D -m 644 LICENSE "$pkg/usr/share/doc/$slug/LICENSE"
    printf '%s\n' "Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/" \
        "Upstream-Name: $slug" "Source: https://github.com/mauriciomenon/NMR5_RTU_BitByte_Rust" "" \
        "Files: *" "Copyright: 2026 Mauricio Menon" "License: GPL-2.0-or-later" \
        " Full text: /usr/share/doc/$slug/LICENSE (GPL v2; or any later version)." \
        >"$pkg/usr/share/doc/$slug/copyright"
    mkdir -p "$stage/shlibs/debian" "$pkg/DEBIAN"
    printf 'Source: %s\n\nPackage: %s\nArchitecture: any\n' "$slug" "$slug" >"$stage/shlibs/debian/control"
    depends=$(cd "$stage/shlibs" && dpkg-shlibdeps -O "$pkg/usr/bin/$slug" | sed -n 's/^shlibs:Depends=//p')
    [ -n "$depends" ] || fail 1 "dpkg-shlibdeps nao achou as dependencias do binario"
    {
        echo "Package: $slug"
        echo "Version: $version"
        echo "Architecture: $arch"
        echo "Maintainer: Mauricio Menon <54405514+mauriciomenon@users.noreply.github.com>"
        echo "Section: utils"
        echo "Priority: optional"
        echo "Installed-Size: $(du -sk --exclude=DEBIAN "$pkg" | cut -f1)"
        echo "Depends: $depends, libvulkan1"
        echo "Homepage: https://github.com/mauriciomenon/NMR5_RTU_BitByte_Rust"
        echo "Description: NMR5 RTU BitByte (Rust): BITBYT/PNTNO conversion, analog calculator and RTU/cable tables of the NMR5 SCADA"
    } >"$pkg/DEBIAN/control"
    dpkg-deb --root-owner-group --build "$pkg" "$stage/$name.deb" >/dev/null
    rm -rf "${stage:?}/deb" "${stage:?}/shlibs"
else
    cp "$built" "$stage/$name/$name"
    cp README.md LICENSE "$stage/$name/"
    tar -C "$stage" -czf "$stage/$name.tar.gz" "$name"
    rm -rf "${stage:?}/$name"
fi
(cd "$stage" && if command -v sha256sum >/dev/null; then sha256sum -- "$slug"-*; else shasum -a 256 -- "$slug"-*; fi >SHA256SUMS.txt)
out="$root/dist/$os/$arch"
rm -rf "${out:?}"
mkdir -p "$(dirname "$out")"
mv "$stage" "$out"
cat "$out/SHA256SUMS.txt"
echo "Source: $source_id"
