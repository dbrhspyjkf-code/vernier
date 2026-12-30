#!/usr/bin/env bash
# Build and package the Linux x86_64 release.
# Usage: scripts/build_linux.sh [output-dir]   (default: release)
set -euo pipefail

cd "$(dirname "$0")/.."
OUT_DIR="${1:-release}"
TARGET_DIR="${CARGO_TARGET_DIR:-target}"
PKG_NAME="atw-linux-x64"
ARCHIVE_NAME="atw-portable-linux-x64.tar.gz"

cargo build --release -p atw

rm -rf "${OUT_DIR:?}/${PKG_NAME}"
mkdir -p "${OUT_DIR}/${PKG_NAME}" "${OUT_DIR}/zips"
install -m 0755 "${TARGET_DIR}/release/atw" "${OUT_DIR}/${PKG_NAME}/atw"
cp LICENSE README.md README.zh-CN.md "${OUT_DIR}/${PKG_NAME}/"
if [[ -n "${ATW_BUNDLE_DB:-}" && -f "${ATW_BUNDLE_DB}" ]]; then
    mkdir -p "${OUT_DIR}/${PKG_NAME}/data"
    cp "${ATW_BUNDLE_DB}" "${OUT_DIR}/${PKG_NAME}/data/atw.db"
fi

(
    cd "${OUT_DIR}/${PKG_NAME}"
    if [[ -f data/atw.db ]]; then
        sha256sum atw data/atw.db > SHA256SUMS.txt
    else
        sha256sum atw > SHA256SUMS.txt
    fi
    cat SHA256SUMS.txt
)
tar -C "${OUT_DIR}" -czf "${OUT_DIR}/zips/${ARCHIVE_NAME}" "${PKG_NAME}"
