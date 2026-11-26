#!/usr/bin/env bash
# Debian 13 amd64: tests + binary + .deb, .run and .zip in dist/debian/amd64/ (see README-BUILD.txt).
exec "$(dirname "$0")/scripts/build_unix.sh" debian amd64
