#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
script/bundle-linux --channel stable "$@"
# Renamed here rather than in script/bundle-linux because .github/workflows/release.yml uploads target/release/woho-linux-<arch>.tar.gz.
archive="${CARGO_TARGET_DIR:-target}/release/woho-linux-$(uname -m)"
mv -f "$archive.tar.gz" "$archive-stable.tar.gz"
