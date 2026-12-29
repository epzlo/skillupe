#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${1:-$HOME/.cache/skillupe/snapshot}"
MODE="${2:-controlled}"
STATE_DIR="${3:-$HOME/.cache/skillupe/crawler-state}"

mkdir -p "${OUT_DIR}" "${STATE_DIR}"
echo "Gerando snapshot local (${MODE}) em ${OUT_DIR} (checkpoint em ${STATE_DIR})..."
python3 "${ROOT_DIR}/crawler/crawl_github.py" \
  --out "${OUT_DIR}" \
  --mode "${MODE}" \
  --state-dir "${STATE_DIR}"

cd "${OUT_DIR}"
sha256sum -c SHA256SUMS
echo "Snapshot pronto em ${OUT_DIR} (carregado automaticamente pelo Skillupe, inclusive offline)."
