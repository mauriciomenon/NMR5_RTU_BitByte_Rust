#!/usr/bin/env bash
# macOS arm64: tests + binary + tar.gz in dist/macos/arm64/ (see README-BUILD.txt).
exec "$(dirname "$0")/scripts/build_unix.sh" macos arm64
