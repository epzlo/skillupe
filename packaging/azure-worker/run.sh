#!/usr/bin/env bash
set -euo pipefail
MODE="${1:-daily}"
REPO=/opt/skillupe/repo
BASE=/var/lib/skillupe
export HOME="$BASE"
export GIT_SSH_COMMAND='ssh -i /var/lib/skillupe/.ssh/id_ed25519_github -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new'
export PYTHONDONTWRITEBYTECODE=1
umask 027
mkdir -p "$BASE/state" "$BASE/snapshots" "$BASE/logs"
exec 9>"$BASE/state/worker.lock"
if ! flock -n 9; then
  echo "Worker Skillupe ja esta em execucao; saindo sem duplicar."
  exit 0
fi
echo "[$(date -u +%FT%TZ)] inicio modo=$MODE"
git -C "$REPO" pull --ff-only
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
TOKEN_ARGS=()
if [ -z "${GITHUB_TOKEN:-}" ]; then
  TOKEN_ARGS+=(--no-token)
  echo "GitHub sem token dedicado: coleta anonima e limitada."
fi
case "$MODE" in
  daily)
    SINCE="$(date -u -d '2 days ago' +%F)"
    RAW="$BASE/snapshots/delta-$STAMP"
    FINAL="$BASE/snapshots/delta-final-$STAMP"
    python3 "$REPO/crawler/crawl_github.py" --out "$RAW" --mode broad --limit-repos 25 --max-skills-per-repo 0 --since "$SINCE" --skip-contributors --state-dir "$BASE/state/daily" --min-remaining 5 --wait-rate-limit "${TOKEN_ARGS[@]}"
    ;;
  weekly)
    RAW="$BASE/snapshots/weekly-$STAMP"
    FINAL="$BASE/snapshots/weekly-final-$STAMP"
    # Limita a 250 repos por rodada semanal na VM B2ats v2 (MemoryMax=650M / Supabase Free 500 MB)
    python3 "$REPO/crawler/crawl_github.py" --out "$RAW" --mode broad --limit-repos 250 --max-skills-per-repo 0 --skip-contributors --state-dir "$BASE/state/weekly" --min-remaining 50 --wait-rate-limit "${TOKEN_ARGS[@]}"
    ;;
  test)
    RAW="$REPO/snapshot-bundled"
    FINAL="$BASE/snapshots/test-final-$STAMP"
    ;;
  *)
    echo "Modo invalido: $MODE" >&2
    exit 2
    ;;
esac
cd "$REPO/crawler"
python3 build_bundled_snapshot.py --in-dir "$RAW" --out-dir "$FINAL" --mcp-pages 4 --limit-mods 60
if [ -x "$BASE/translate-venv/bin/python" ]; then
  "$BASE/translate-venv/bin/python" "$REPO/crawler/translator.py" --snapshot-dir "$FINAL" --cache-file "$BASE/state/translation_cache_en_pt.json" --batch-size 64
else
  echo "Aviso: translate-venv ausente em $BASE/translate-venv; mantendo fallback honesto em ingles."
fi
(cd "$FINAL" && sha256sum -c SHA256SUMS)
python3 supabase_sync.py push --snapshot-dir "$FINAL" --batch-size 200
EXPORT="$BASE/snapshots/export-check-$STAMP"
python3 supabase_sync.py export --out-dir "$EXPORT" --page-size 500
(cd "$EXPORT" && sha256sum -c SHA256SUMS)
python3 - "$EXPORT/manifest.json" <<'PY'
import json,sys
with open(sys.argv[1],encoding='utf-8') as f:
    m=json.load(f)
print('EXPORT_VALIDADO', json.dumps(m.get('counts',{}),ensure_ascii=False,sort_keys=True))
PY
find "$BASE/snapshots" -mindepth 1 -maxdepth 1 -type d -mtime +30 -exec rm -rf {} +
echo "[$(date -u +%FT%TZ)] fim modo=$MODE sucesso"
