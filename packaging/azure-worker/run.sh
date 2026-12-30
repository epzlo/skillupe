#!/usr/bin/env bash
set -euo pipefail

MODE="${1:-daily}"
REPO="${SKILLUPE_REPO:-/opt/skillupe/repo}"
BASE="${SKILLUPE_BASE:-/var/lib/skillupe}"

# Timeouts por etapa (segundos) e orcamentos seguros para VM B2ats v2 (1 GiB RAM + 2 GiB swap)
TIMEOUT_GIT="${SKILLUPE_TIMEOUT_GIT:-120}"
TIMEOUT_CRAWL_DAILY="${SKILLUPE_TIMEOUT_CRAWL_DAILY:-1800}"
TIMEOUT_CRAWL_WEEKLY="${SKILLUPE_TIMEOUT_CRAWL_WEEKLY:-3600}"
TIMEOUT_BUILD="${SKILLUPE_TIMEOUT_BUILD:-300}"
TIMEOUT_TRANSLATE="${SKILLUPE_TIMEOUT_TRANSLATE:-1200}"
TRANSLATE_MAX_SECONDS="${SKILLUPE_TRANSLATE_MAX_SECONDS:-900}"
TRANSLATE_MAX_NEW="${SKILLUPE_TRANSLATE_MAX_NEW:-1500}"
TRANSLATE_BATCH_SIZE="${SKILLUPE_TRANSLATE_BATCH_SIZE:-16}"
TIMEOUT_PUSH="${SKILLUPE_TIMEOUT_PUSH:-1200}"
PUSH_BATCH_SIZE="${SKILLUPE_PUSH_BATCH_SIZE:-100}"
TIMEOUT_EXPORT="${SKILLUPE_TIMEOUT_EXPORT:-600}"

export HOME="$BASE"
export GIT_SSH_COMMAND='ssh -i /var/lib/skillupe/.ssh/id_ed25519_github -o IdentitiesOnly=yes -o StrictHostKeyChecking=accept-new'
export PYTHONDONTWRITEBYTECODE=1
export PYTHONUNBUFFERED=1
export OMP_NUM_THREADS=1
export OPENBLAS_NUM_THREADS=1
export MKL_NUM_THREADS=1
export CT2_VERBOSE=0
umask 027

CURRENT_STEP="init"
log() {
  printf '[%s] [worker:%s] %s\n' "$(date -u +%FT%TZ)" "$MODE" "$*"
}

on_err() {
  local rc=$?
  log "ERRO na etapa='$CURRENT_STEP' exit_code=$rc (catalogo/cache anterior preservado sem corrupcao)"
  exit "$rc"
}
trap on_err ERR

run_step() {
  local step_name="$1"
  local max_sec="$2"
  shift 2
  CURRENT_STEP="$step_name"
  local t0
  t0="$(date +%s)"
  log "ETAPA inicio=$step_name timeout=${max_sec}s"
  if timeout --signal=TERM --kill-after=30s "$max_sec" "$@"; then
    local dt=$(( $(date +%s) - t0 ))
    log "ETAPA ok=$step_name duracao=${dt}s"
  else
    local rc=$?
    local dt=$(( $(date +%s) - t0 ))
    if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then
      log "ETAPA timeout=$step_name apos ${dt}s (limite=${max_sec}s)"
    else
      log "ETAPA falhou=$step_name rc=$rc apos ${dt}s"
    fi
    return "$rc"
  fi
}

mkdir -p "$BASE/state" "$BASE/snapshots" "$BASE/logs"
exec 9>"$BASE/state/worker.lock"
if ! flock -n 9; then
  log "Worker Skillupe ja esta em execucao; saindo sem duplicar."
  exit 0
fi

T_TOTAL_START="$(date +%s)"
log "inicio modo=$MODE pid=$$"

if [ "${SKILLUPE_SKIP_GIT_PULL:-0}" != "1" ]; then
  run_step "git_pull" "$TIMEOUT_GIT" git -C "$REPO" pull --ff-only
fi

STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
TOKEN_ARGS=()
if [ -z "${GITHUB_TOKEN:-}" ]; then
  TOKEN_ARGS+=(--no-token)
  log "GitHub sem token dedicado: coleta anonima e limitada."
fi

case "$MODE" in
  daily)
    SINCE="$(date -u -d '2 days ago' +%F)"
    RAW="$BASE/snapshots/delta-$STAMP"
    FINAL="$BASE/snapshots/delta-final-$STAMP"
    run_step "crawl_daily" "$TIMEOUT_CRAWL_DAILY" \
      python3 "$REPO/crawler/crawl_github.py" \
        --out "$RAW" --mode broad --limit-repos 25 --max-skills-per-repo 0 \
        --since "$SINCE" --skip-contributors \
        --state-dir "$BASE/state/daily" --min-remaining 5 --wait-rate-limit "${TOKEN_ARGS[@]}"
    ;;
  weekly)
    RAW="$BASE/snapshots/weekly-$STAMP"
    FINAL="$BASE/snapshots/weekly-final-$STAMP"
    # Limita a 250 repos por rodada semanal na VM B2ats v2 (MemoryMax=700M / Supabase Free 500 MB)
    run_step "crawl_weekly" "$TIMEOUT_CRAWL_WEEKLY" \
      python3 "$REPO/crawler/crawl_github.py" \
        --out "$RAW" --mode broad --limit-repos 250 --max-skills-per-repo 0 \
        --skip-contributors \
        --state-dir "$BASE/state/weekly" --min-remaining 50 --wait-rate-limit "${TOKEN_ARGS[@]}"
    ;;
  test)
    RAW="$REPO/snapshot-bundled"
    FINAL="$BASE/snapshots/test-final-$STAMP"
    ;;
  *)
    log "Modo invalido: $MODE"
    exit 2
    ;;
esac

cd "$REPO/crawler"
run_step "build_snapshot" "$TIMEOUT_BUILD" \
  python3 build_bundled_snapshot.py --in-dir "$RAW" --out-dir "$FINAL" --mcp-pages 4 --limit-mods 60

if [ -x "$BASE/translate-venv/bin/python" ]; then
  run_step "translate_en_pt" "$TIMEOUT_TRANSLATE" \
    "$BASE/translate-venv/bin/python" "$REPO/crawler/translator.py" \
      --snapshot-dir "$FINAL" \
      --cache-file "$BASE/state/translation_cache_en_pt.json" \
      --batch-size "$TRANSLATE_BATCH_SIZE" \
      --inter-threads 1 \
      --intra-threads 1 \
      --max-new "$TRANSLATE_MAX_NEW" \
      --max-seconds "$TRANSLATE_MAX_SECONDS" \
      --checkpoint-every 128
else
  log "Aviso: translate-venv ausente em $BASE/translate-venv; mantendo fallback honesto em ingles."
fi

run_step "verify_snapshot_sha256" 60 bash -c 'cd "$1" && sha256sum -c SHA256SUMS' _ "$FINAL"

if [ "${SKILLUPE_SKIP_SUPABASE:-0}" != "1" ]; then
  run_step "supabase_push" "$TIMEOUT_PUSH" \
    python3 supabase_sync.py push \
      --snapshot-dir "$FINAL" \
      --batch-size "$PUSH_BATCH_SIZE" \
      --max-retries 3 \
      --timeout-sec 30 \
      --max-seconds "$((TIMEOUT_PUSH - 60))" \
      --checkpoint-file "$BASE/state/push-checkpoint.json"

  EXPORT="$BASE/snapshots/export-check-$STAMP"
  run_step "supabase_export" "$TIMEOUT_EXPORT" \
    python3 supabase_sync.py export \
      --out-dir "$EXPORT" \
      --page-size 500 \
      --max-pages 2000 \
      --max-retries 3 \
      --timeout-sec 30

  run_step "verify_export_sha256" 60 bash -c 'cd "$1" && sha256sum -c SHA256SUMS' _ "$EXPORT"

  python3 - "$EXPORT/manifest.json" <<'PY'
import json, sys
with open(sys.argv[1], encoding='utf-8') as f:
    m = json.load(f)
print('EXPORT_VALIDADO', json.dumps(m.get('counts', {}), ensure_ascii=False, sort_keys=True), flush=True)
PY
else
  log "SKILLUPE_SKIP_SUPABASE=1 ativo; pulando push/export (modo teste local)."
fi

find "$BASE/snapshots" -mindepth 1 -maxdepth 1 -type d -mtime +30 -exec rm -rf {} +
TOTAL_DT=$(( $(date +%s) - T_TOTAL_START ))
log "fim modo=$MODE sucesso duracao_total=${TOTAL_DT}s"
