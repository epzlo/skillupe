#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="${ROOT_DIR}/dist"
IMAGE_NAME="skillupe-appimage-builder:ubuntu22.04"

# Prefere podman rootless; usa docker como fallback
if command -v podman >/dev/null 2>&1; then
  ENGINE="podman"
elif command -v docker >/dev/null 2>&1; then
  ENGINE="docker"
else
  echo "Erro: nem podman nem docker encontrado no PATH." >&2
  echo "No CachyOS (fish), instale podman rootless com:" >&2
  echo "  sudo pacman -S --needed podman slirp4netns fuse-overlayfs" >&2
  exit 1
fi

mkdir -p "${DIST_DIR}"
echo "[1/3] Construindo imagem de build Ubuntu 22.04 (${ENGINE})..."
"${ENGINE}" build -f "${ROOT_DIR}/Containerfile.appimage" -t "${IMAGE_NAME}" "${ROOT_DIR}"

echo "[2/3] Executando cargo test --release e empacotando .AppImage no container..."
"${ENGINE}" run --rm \
  -v "${ROOT_DIR}:/workspace:Z" \
  -w /workspace \
  -e APPIMAGE_EXTRACT_AND_RUN=1 \
  "${IMAGE_NAME}" \
  bash -lc '
    set -euo pipefail
    cargo test --release --manifest-path src-tauri/Cargo.toml
    cargo build --release --manifest-path src-tauri/Cargo.toml
    cargo tauri build --bundles appimage
    mkdir -p /workspace/dist
    cp -f src-tauri/target/release/bundle/appimage/*.AppImage /workspace/dist/
    cp -f THIRD_PARTY_LICENSES.md NOTICE LICENSE /workspace/dist/
  '

echo "[3/3] Gerando SHA256SUMS em dist/..."
cd "${DIST_DIR}"
sha256sum *.AppImage > SHA256SUMS
ls -lh *.AppImage
cat SHA256SUMS
