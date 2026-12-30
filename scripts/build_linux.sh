#!/usr/bin/env bash
# Build and package the Linux x86_64 release.
# Usage: scripts/build_linux.sh [output-dir]   (default: release)
set -euo pipefail

cd "$(dirname "$0")/.."
OUT_DIR="${1:-release}"
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
PKG_NAME="vernier-linux-x64"
ARCHIVE_NAME="vernier-portable-linux-x64.tar.gz"

cargo build --release -p vernier

rm -rf "${OUT_DIR:?}/${PKG_NAME}"
mkdir -p "${OUT_DIR}/${PKG_NAME}" "${OUT_DIR}/zips"
install -m 0755 "${TARGET_DIR}/release/vernier" "${OUT_DIR}/${PKG_NAME}/vernier"
cp LICENSE README.md README.zh-CN.md "${OUT_DIR}/${PKG_NAME}/"
if [[ -n "${VERNIER_BUNDLE_DB:-}" && -f "${VERNIER_BUNDLE_DB}" ]]; then
    mkdir -p "${OUT_DIR}/${PKG_NAME}/data"
    cp "${VERNIER_BUNDLE_DB}" "${OUT_DIR}/${PKG_NAME}/data/vernier.db"
    fi

(
    cd "${OUT_DIR}/${PKG_NAME}"
    if [[ -f data/vernier.db ]]; then
        sha256sum vernier data/vernier.db > SHA256SUMS.txt
    else
        sha256sum vernier > SHA256SUMS.txt
    fi
    cat SHA256SUMS.txt
)
tar -C "${OUT_DIR}" -czf "${OUT_DIR}/zips/${ARCHIVE_NAME}" "${PKG_NAME}"
