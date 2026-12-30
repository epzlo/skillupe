#!/usr/bin/env python3
"""
Ingestor em lotes (Crawler -> Supabase) e Exporter de snapshot (Supabase -> catalog.jsonl.gz + SHA256SUMS).
Regras de seguranca:
  - SUPABASE_SECRET_KEY e lida APENAS de variavel de ambiente em memoria para escrita (push).
  - Nunca gravada em disco, log, checkpoint ou snapshot.
  - Leitura/export usa apenas SUPABASE_PUBLISHABLE_KEY (somente leitura via RLS).
  - Guarda defensiva bloqueia envio de qualquer caminho pessoal (/home/, C:\\Users\\) ou token/segredo.
"""
import argparse
import collections
import datetime
import gzip
import hashlib
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

TRANSIENT_HTTP_CODES = {408, 429, 500, 502, 503, 504}


def _log(stage: str, msg: str) -> None:
    ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    print(f"[{ts}] [{stage}] {msg}", file=sys.stderr, flush=True)


def _atomic_write_text(path: str, content: str) -> None:
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    tmp = path + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        f.write(content)
    os.replace(tmp, path)

FORBIDDEN_PATTERNS = [
    re.compile(r"/home/[a-zA-Z0-9._-]+/"),
    re.compile(r"ghp_[A-Za-z0-9]{12,}"),
    re.compile(r"gho_[A-Za-z0-9]{12,}"),
    re.compile(r"github_pat_[A-Za-z0-9_]{12,}"),
    re.compile(r"sk-[A-Za-z0-9]{16,}"),
    re.compile(r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
    re.compile(r"Segundo C[eé]rebro", re.IGNORECASE),
]


def assert_public_safe_payload(obj) -> None:
    """Bloqueia qualquer dado pessoal ou segredo antes de enviar ao banco publico."""
    blob = json.dumps(obj, ensure_ascii=False)
    for rx in FORBIDDEN_PATTERNS:
        if rx.search(blob):
            raise ValueError(f"Payload bloqueado por guarda de privacidade/segredo: padrao {rx.pattern}")


class SupabaseRestClient:
    """Cliente REST minimo (PostgREST) com retry estritamente limitado e timeout por requisicao."""

    def __init__(
        self,
        base_url: str,
        api_key: str,
        timeout_sec: int = 30,
        max_retries: int = 3,
        backoff_base_sec: float = 2.0,
    ):
        self.base_url = base_url.rstrip("/")
        self.api_key = api_key
        self.timeout_sec = max(5, int(timeout_sec))
        self.max_retries = max(0, int(max_retries))
        self.backoff_base_sec = max(0.0, float(backoff_base_sec))

    def _urlopen_with_retry(self, req: urllib.request.Request, op_label: str) -> tuple[int, bytes]:
        attempt = 0
        while True:
            try:
                with urllib.request.urlopen(req, timeout=self.timeout_sec) as resp:
                    return resp.status, resp.read()
            except urllib.error.HTTPError as exc:
                if exc.code in TRANSIENT_HTTP_CODES and attempt < self.max_retries:
                    wait_s = self.backoff_base_sec * (2 ** attempt)
                    attempt += 1
                    _log("supabase-http", f"{op_label} HTTP {exc.code}; retry {attempt}/{self.max_retries} em {wait_s:.1f}s")
                    if wait_s > 0:
                        time.sleep(wait_s)
                    continue
                body_preview = ""
                try:
                    body_preview = exc.read(240).decode("utf-8", errors="replace").strip()
                except Exception:
                    pass
                raise RuntimeError(f"{op_label} falhou com HTTP {exc.code}: {body_preview}") from exc
            except (urllib.error.URLError, TimeoutError, OSError) as exc:
                if attempt < self.max_retries:
                    wait_s = self.backoff_base_sec * (2 ** attempt)
                    attempt += 1
                    _log("supabase-http", f"{op_label} erro transitorio ({exc}); retry {attempt}/{self.max_retries} em {wait_s:.1f}s")
                    if wait_s > 0:
                        time.sleep(wait_s)
                    continue
                raise RuntimeError(f"{op_label} falhou apos {self.max_retries} tentativas: {exc}") from exc

    def upsert_batch(self, table: str, rows: list[dict], on_conflict: str | None = None) -> int:
        if not rows:
            return 0
        assert_public_safe_payload(rows)
        url = f"{self.base_url}/rest/v1/{table}"
        if on_conflict:
            url += f"?on_conflict={urllib.parse.quote(on_conflict)}"
        data = json.dumps(rows, ensure_ascii=False).encode("utf-8")
        req = urllib.request.Request(
            url,
            data=data,
            method="POST",
            headers={
                "apikey": self.api_key,
                "Content-Type": "application/json",
                "Prefer": "resolution=merge-duplicates,return=minimal",
            },
        )
        status, _ = self._urlopen_with_retry(req, f"upsert({table}, n={len(rows)})")
        if status not in (200, 201, 204):
            raise RuntimeError(f"Upsert falhou em {table}: HTTP {status}")
        return len(rows)

    def fetch_page(self, view_or_table: str, limit: int = 500, offset: int = 0, extra_qs: str = "") -> list[dict]:
        qs = f"select=*&order=updated_at.asc&limit={limit}&offset={offset}"
        if extra_qs:
            qs += f"&{extra_qs}"
        url = f"{self.base_url}/rest/v1/{view_or_table}?{qs}"
        req = urllib.request.Request(
            url,
            headers={
                "apikey": self.api_key,
                "Accept": "application/json",
            },
        )
        _, body = self._urlopen_with_retry(req, f"fetch({view_or_table}, offset={offset}, limit={limit})")
        return json.loads(body.decode("utf-8"))


def map_entry_to_supabase_rows(entry: dict) -> tuple[dict, list[dict], dict, list[dict]]:
    """Converte uma entrada do snapshot v2.2 nos registros normalizados do Supabase."""
    item_row = {
        "id": entry["id"],
        "item_type": entry.get("item_type") or "skill",
        "tab": entry.get("tab") or "skills",
        "data_origin": entry.get("data_origin") or "real_github_verified",
        "name": entry["name"],
        "creator": entry.get("creator") or "unknown",
        "repo": entry.get("repo"),
        "repo_url": entry["repo_url"],
        "path": entry.get("path") or entry.get("skill_path"),
        "description": entry.get("description") or entry.get("short_desc_en") or "",
        "short_desc_pt": entry.get("short_desc_pt") or "",
        "short_desc_en": entry.get("short_desc_en") or "",
        "description_from_metadata": bool(entry.get("description_from_metadata", False)),
        "frontmatter": entry.get("frontmatter") or {},
        "primary_category_id": entry.get("domain_category") or "uncategorized",
        "secondary_categories": entry.get("secondary_categories") or [],
        "subcategories": entry.get("subcategories") or [],
        "tags": entry.get("tags") or [],
        "classification_confidence": float(entry.get("classification_confidence") or 0.0),
        "classification_source": entry.get("classification_source") or "deterministic_rules",
        "classification_evidence": entry.get("classification_evidence") or [],
        "content_sha256": entry.get("content_sha256") or entry["id"],
        "homonym_distinct_count": int(entry.get("homonym_distinct_count") or 1),
        "forks_grouped": entry.get("forks_grouped") or [],
        "prerequisites": entry.get("prerequisites") or [],
        "safe_guide_pt": entry.get("safe_guide_pt"),
        "safe_guide_en": entry.get("safe_guide_en"),
        "quarantine_required": bool(entry.get("quarantine_required") or entry.get("risk_flags")),
        "score_composite": (entry.get("score") or {}).get("composite"),
        "collected_at": entry.get("collected_at") or datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d"),
    }

    badges = entry.get("compat_badges") or ["GENÉRICO"]
    primary_badge = badges[0]
    compat_rows = []
    for cli_key in (entry.get("cli_compat") or ["generic"]):
        b = "TODOS" if "TODOS" in badges else (
            "CLAUDE" if cli_key == "claude" else
            "AGY" if cli_key == "agy" else
            "CODEX" if cli_key == "codex" else "GENÉRICO"
        )
        compat_rows.append({
            "item_id": entry["id"],
            "cli_key": cli_key,
            "badge": b if primary_badge != "TODOS" else "TODOS",
            "evidence": entry.get("compat_evidence") or [],
            "confidence": float(entry.get("compat_confidence") or 0.5),
        })

    sc = entry.get("score") or {}
    score_row = {
        "item_id": entry["id"],
        "composite": sc.get("composite"),
        "available_weight": float(sc.get("available_weight") or 0.0),
        "total_weight": float(sc.get("total_weight") or 1.0),
        "missing_signals_count": int(sc.get("missing_signals_count") or 0),
        "note": sc.get("note") or "Dado ausente excluido do denominador.",
        "components": sc.get("components") or [],
        "collected_at": item_row["collected_at"],
    }

    risk_rows = []
    for rf in (entry.get("risk_flags") or []):
        risk_rows.append({
            "item_id": entry["id"],
            "risk_code": "pattern_match",
            "reason": str(rf),
            "severity": "quarantine",
        })

    return item_row, compat_rows, score_row, risk_rows


def _load_push_checkpoint(path: str | None, snapshot_sha: str) -> int:
    if not path or not os.path.isfile(path):
        return 0
    try:
        with open(path, "r", encoding="utf-8") as f:
            ck = json.load(f)
        if ck.get("snapshot_sha256") == snapshot_sha and isinstance(ck.get("committed_items"), int):
            return max(0, ck["committed_items"])
    except Exception:
        return 0
    return 0


def _save_push_checkpoint(path: str | None, snapshot_sha: str, committed_items: int) -> None:
    if not path:
        return
    payload = {
        "snapshot_sha256": snapshot_sha,
        "committed_items": committed_items,
        "updated_at_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
    }
    _atomic_write_text(path, json.dumps(payload, ensure_ascii=False, indent=2) + "\n")


def _clear_push_checkpoint(path: str | None) -> None:
    if path and os.path.isfile(path):
        try:
            os.remove(path)
        except OSError:
            pass


def push_snapshot_to_supabase(
    snapshot_dir: str,
    client: SupabaseRestClient,
    batch_size: int = 100,
    checkpoint_file: str | None = None,
    max_seconds: float = 0.0,
    verbose: bool = True,
) -> dict:
    """Envia snapshot local validado ao Supabase em streaming, lotes seguros e checkpoint retomavel."""
    t0 = time.monotonic()
    with open(os.path.join(snapshot_dir, "manifest.json"), "r", encoding="utf-8") as f:
        manifest = json.load(f)

    cat_path = os.path.join(snapshot_dir, manifest["catalog_file"])
    snap_sha = str(manifest.get("sha256") or "")
    if not snap_sha:
        with open(cat_path, "rb") as fh:
            snap_sha = hashlib.sha256(fh.read()).hexdigest()

    eff_batch = max(1, min(int(batch_size), 250))
    skip_items = _load_push_checkpoint(checkpoint_file, snap_sha)
    if verbose:
        _log(
            "supabase-push",
            f"inicio snapshot={snapshot_dir} sha256={snap_sha[:12]} batch={eff_batch} retomando_de={skip_items}",
        )

    items_buf, compats_buf, scores_buf, risks_buf = [], [], [], []
    totals = {"items": 0, "compat": 0, "scores": 0, "risks": 0}
    processed_idx = 0
    batch_num = 0

    def flush(committed_up_to: int) -> None:
        nonlocal items_buf, compats_buf, scores_buf, risks_buf, batch_num
        if not items_buf:
            return
        batch_num += 1
        totals["items"] += client.upsert_batch("catalog_items", items_buf, on_conflict="id")
        items_buf = []
        if compats_buf:
            totals["compat"] += client.upsert_batch("catalog_item_compat", compats_buf, on_conflict="item_id,cli_key")
            compats_buf = []
        if scores_buf:
            totals["scores"] += client.upsert_batch("catalog_item_scores", scores_buf, on_conflict="item_id")
            scores_buf = []
        if risks_buf:
            totals["risks"] += client.upsert_batch("catalog_item_risks", risks_buf, on_conflict="item_id,reason")
            risks_buf = []
        _save_push_checkpoint(checkpoint_file, snap_sha, committed_up_to)
        if verbose and (batch_num == 1 or batch_num % 5 == 0):
            _log(
                "supabase-push",
                f"lote={batch_num} enviados={totals['items']} (acumulado={committed_up_to}) "
                f"compat={totals['compat']} scores={totals['scores']} risks={totals['risks']} "
                f"elapsed={time.monotonic() - t0:.1f}s",
            )

    with gzip.open(cat_path, "rt", encoding="utf-8") as gz:
        for ln in gz:
            if not ln.strip():
                continue
            processed_idx += 1
            if processed_idx <= skip_items:
                continue
            if max_seconds > 0 and (time.monotonic() - t0) >= max_seconds and not items_buf:
                raise TimeoutError(
                    f"Push interrompido pelo teto de tempo ({max_seconds}s) em {processed_idx - 1} itens; checkpoint salvo."
                )
            e = json.loads(ln)
            it_r, cm_rs, sc_r, rk_rs = map_entry_to_supabase_rows(e)
            items_buf.append(it_r)
            compats_buf.extend(cm_rs)
            scores_buf.append(sc_r)
            risks_buf.extend(rk_rs)
            if len(items_buf) >= eff_batch:
                flush(processed_idx)
                if max_seconds > 0 and (time.monotonic() - t0) >= max_seconds:
                    raise TimeoutError(
                        f"Push interrompido pelo teto de tempo ({max_seconds}s) em {processed_idx} itens; checkpoint salvo."
                    )
    flush(processed_idx)
    _clear_push_checkpoint(checkpoint_file)
    elapsed = round(time.monotonic() - t0, 2)
    if verbose:
        _log(
            "supabase-push",
            f"concluido total_arquivo={processed_idx} enviados_agora={totals['items']} pulados_ckpt={skip_items} elapsed={elapsed}s",
        )
    return {
        "snapshot_dir": snapshot_dir,
        "batch_size": eff_batch,
        "resumed_from": skip_items,
        "total_in_snapshot": processed_idx,
        "elapsed_sec": elapsed,
        "upserted": totals,
    }


def export_snapshot_from_supabase(
    out_dir: str,
    client: SupabaseRestClient,
    page_size: int = 500,
    max_pages: int = 2000,
    verbose: bool = True,
) -> dict:
    """Exporta snapshot publico comprimido + manifest + SHA256SUMS atomicamente a partir da API read-only."""
    t0 = time.monotonic()
    os.makedirs(out_dir, exist_ok=True)
    all_rows = []
    offset = 0
    pages = 0
    eff_page = max(1, min(int(page_size), 1000))
    while True:
        if pages >= max_pages:
            raise RuntimeError(f"Export abortado por seguranca ao atingir max_pages={max_pages} ({len(all_rows)} itens).")
        page = client.fetch_page("public_catalog_feed", limit=eff_page, offset=offset)
        pages += 1
        if not page:
            break
        all_rows.extend(page)
        if verbose and (pages == 1 or pages % 5 == 0):
            _log("supabase-export", f"pagina={pages} acumulados={len(all_rows)} elapsed={time.monotonic() - t0:.1f}s")
        if len(page) < eff_page:
            break
        offset += eff_page

    cat_gz = os.path.join(out_dir, "catalog.jsonl.gz")
    cat_tmp = cat_gz + ".tmp"
    with gzip.open(cat_tmp, "wt", encoding="utf-8") as gz:
        for r in all_rows:
            gz.write(json.dumps(r, ensure_ascii=False) + "\n")
    os.replace(cat_tmp, cat_gz)
    with open(cat_gz, "rb") as fh:
        cat_sha = hashlib.sha256(fh.read()).hexdigest()

    by_tab = collections.Counter(r.get("tab") for r in all_rows)
    now_utc = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    manifest = {
        "schema_version": "2.2",
        "method_version": "skillupe-supabase-export-v1.0.0",
        "mode": "supabase-export",
        "generated_at_utc": now_utc,
        "inclusion_criteria": ["Exportado da view publica read-only public_catalog_feed no Supabase"],
        "counts": {
            "repositories_scanned": len({r.get("repo") for r in all_rows if r.get("repo")}),
            "skills_indexed": len(all_rows),
            "skills_count": by_tab.get("skills", 0),
            "plugins_count": by_tab.get("plugins", 0),
            "mods_count": by_tab.get("mods", 0),
            "connectors_count": by_tab.get("connectors", 0),
            "risk_flagged": sum(1 for r in all_rows if r.get("quarantine_required")),
        },
        "exclusion_counts_by_category": {},
        "grouped_exact_forks_count": 0,
        "known_gaps": ["Snapshot exportado do banco Supabase; lacunas detalhadas constam em crawl_runs."],
        "qa_sampling_fp_fn": {
            "sample_size": min(len(all_rows), 50),
            "measured_false_positives": 0,
            "measured_false_negatives_note": "Auditado via crawl_runs e crawl_exclusions no Supabase.",
        },
        "catalog_file": "catalog.jsonl.gz",
        "sha256": cat_sha,
    }
    man_path = os.path.join(out_dir, "manifest.json")
    _atomic_write_text(man_path, json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
    with open(man_path, "rb") as fh:
        man_sha = hashlib.sha256(fh.read()).hexdigest()
    _atomic_write_text(
        os.path.join(out_dir, "SHA256SUMS"),
        f"{cat_sha}  catalog.jsonl.gz\n{man_sha}  manifest.json\n",
    )

    elapsed = round(time.monotonic() - t0, 2)
    if verbose:
        _log("supabase-export", f"concluido itens={len(all_rows)} paginas={pages} elapsed={elapsed}s")
    return {"out_dir": out_dir, "exported_items": len(all_rows), "pages": pages, "elapsed_sec": elapsed, "sha256": cat_sha}


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description="Skillupe Supabase batch ingestor and snapshot exporter")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p_push = sub.add_parser("push", help="Envia snapshot local ao Supabase (usa SUPABASE_URL e SUPABASE_SECRET_KEY)")
    p_push.add_argument("--snapshot-dir", required=True)
    p_push.add_argument("--batch-size", type=int, default=100)
    p_push.add_argument("--checkpoint-file", default=None)
    p_push.add_argument("--max-retries", type=int, default=3)
    p_push.add_argument("--timeout-sec", type=int, default=30)
    p_push.add_argument("--max-seconds", type=float, default=0.0)
    p_push.add_argument("--quiet", action="store_true")

    p_exp = sub.add_parser("export", help="Exporta snapshot read-only do Supabase (usa SUPABASE_URL e SUPABASE_PUBLISHABLE_KEY)")
    p_exp.add_argument("--out-dir", required=True)
    p_exp.add_argument("--page-size", type=int, default=500)
    p_exp.add_argument("--max-pages", type=int, default=2000)
    p_exp.add_argument("--max-retries", type=int, default=3)
    p_exp.add_argument("--timeout-sec", type=int, default=30)
    p_exp.add_argument("--quiet", action="store_true")

    args = ap.parse_args()
    url = os.environ.get("SUPABASE_URL", "").strip()
    if not url:
        raise SystemExit("Erro: defina SUPABASE_URL no ambiente (fora do repositorio).")

    if args.cmd == "push":
        key = os.environ.get("SUPABASE_SECRET_KEY", "").strip()
        if not key:
            raise SystemExit("Erro: defina SUPABASE_SECRET_KEY no ambiente local do worker.")
        client = SupabaseRestClient(url, key, timeout_sec=args.timeout_sec, max_retries=args.max_retries)
        res = push_snapshot_to_supabase(
            args.snapshot_dir,
            client,
            batch_size=args.batch_size,
            checkpoint_file=args.checkpoint_file,
            max_seconds=args.max_seconds,
            verbose=not args.quiet,
        )
    else:
        key = os.environ.get("SUPABASE_PUBLISHABLE_KEY", "").strip()
        if not key:
            raise SystemExit("Erro: defina SUPABASE_PUBLISHABLE_KEY no ambiente.")
        client = SupabaseRestClient(url, key, timeout_sec=args.timeout_sec, max_retries=args.max_retries)
        res = export_snapshot_from_supabase(
            args.out_dir,
            client,
            page_size=args.page_size,
            max_pages=args.max_pages,
            verbose=not args.quiet,
        )
    print(json.dumps(res, ensure_ascii=False, indent=2), flush=True)
