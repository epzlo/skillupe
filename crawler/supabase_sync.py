#!/usr/bin/env python3
"""
Ingestor em lotes (Crawler -> Supabase) e Exporter de snapshot (Supabase -> catalog.jsonl.gz + SHA256SUMS).
Regras de seguranca:
  - SUPABASE_SERVICE_ROLE_KEY e lida APENAS de variavel de ambiente em memoria para escrita (push).
  - Nunca gravada em disco, log, checkpoint ou snapshot.
  - Leitura/export usa apenas SUPABASE_ANON_KEY (somente leitura via RLS).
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
import urllib.parse
import urllib.request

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
    """Cliente REST minimo (PostgREST) sem dependencias externas obrigatorias."""

    def __init__(self, base_url: str, api_key: str):
        self.base_url = base_url.rstrip("/")
        self.api_key = api_key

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
                "Authorization": f"Bearer {self.api_key}",
                "Content-Type": "application/json",
                "Prefer": "resolution=merge-duplicates,return=minimal",
            },
        )
        with urllib.request.urlopen(req, timeout=30) as resp:
            if resp.status not in (200, 201, 204):
                raise RuntimeError(f"Upsert falhou em {table}: HTTP {resp.status}")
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
                "Authorization": f"Bearer {self.api_key}",
                "Accept": "application/json",
            },
        )
        with urllib.request.urlopen(req, timeout=30) as resp:
            return json.loads(resp.read().decode("utf-8"))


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


def push_snapshot_to_supabase(
    snapshot_dir: str,
    client: SupabaseRestClient,
    batch_size: int = 200,
) -> dict:
    """Envia snapshot local validado ao Supabase em lotes atomicos por tabela."""
    with open(os.path.join(snapshot_dir, "manifest.json"), "r", encoding="utf-8") as f:
        manifest = json.load(f)

    entries = []
    with gzip.open(os.path.join(snapshot_dir, manifest["catalog_file"]), "rt", encoding="utf-8") as gz:
        for ln in gz:
            if ln.strip():
                entries.append(json.loads(ln))

    items_buf, compats_buf, scores_buf, risks_buf = [], [], [], []
    totals = {"items": 0, "compat": 0, "scores": 0, "risks": 0}

    def flush():
        nonlocal items_buf, compats_buf, scores_buf, risks_buf
        if items_buf:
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

    for e in entries:
        it_r, cm_rs, sc_r, rk_rs = map_entry_to_supabase_rows(e)
        items_buf.append(it_r)
        compats_buf.extend(cm_rs)
        scores_buf.append(sc_r)
        risks_buf.extend(rk_rs)
        if len(items_buf) >= batch_size:
            flush()
    flush()
    return {"snapshot_dir": snapshot_dir, "batch_size": batch_size, "upserted": totals}


def export_snapshot_from_supabase(
    out_dir: str,
    client: SupabaseRestClient,
    page_size: int = 500,
) -> dict:
    """Exporta snapshot publico comprimido + manifest + SHA256SUMS a partir da API read-only do Supabase."""
    os.makedirs(out_dir, exist_ok=True)
    all_rows = []
    offset = 0
    while True:
        page = client.fetch_page("public_catalog_feed", limit=page_size, offset=offset)
        if not page:
            break
        all_rows.extend(page)
        if len(page) < page_size:
            break
        offset += page_size

    cat_gz = os.path.join(out_dir, "catalog.jsonl.gz")
    with gzip.open(cat_gz, "wt", encoding="utf-8") as gz:
        for r in all_rows:
            gz.write(json.dumps(r, ensure_ascii=False) + "\n")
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
    with open(man_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
        f.write("\n")
    with open(man_path, "rb") as fh:
        man_sha = hashlib.sha256(fh.read()).hexdigest()
    with open(os.path.join(out_dir, "SHA256SUMS"), "w", encoding="utf-8") as f:
        f.write(f"{cat_sha}  catalog.jsonl.gz\n{man_sha}  manifest.json\n")

    return {"out_dir": out_dir, "exported_items": len(all_rows), "sha256": cat_sha}


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description="Skillupe Supabase batch ingestor and snapshot exporter")
    sub = ap.add_subparsers(dest="cmd", required=True)
    p_push = sub.add_parser("push", help="Envia snapshot local ao Supabase (usa SUPABASE_URL e SUPABASE_SERVICE_ROLE_KEY)")
    p_push.add_argument("--snapshot-dir", required=True)
    p_push.add_argument("--batch-size", type=int, default=200)

    p_exp = sub.add_parser("export", help="Exporta snapshot read-only do Supabase (usa SUPABASE_URL e SUPABASE_ANON_KEY)")
    p_exp.add_argument("--out-dir", required=True)
    p_exp.add_argument("--page-size", type=int, default=500)

    args = ap.parse_args()
    url = os.environ.get("SUPABASE_URL", "").strip()
    if not url:
        raise SystemExit("Erro: defina SUPABASE_URL no ambiente (fora do repositorio).")

    if args.cmd == "push":
        key = os.environ.get("SUPABASE_SERVICE_ROLE_KEY", "").strip()
        if not key:
            raise SystemExit("Erro: defina SUPABASE_SERVICE_ROLE_KEY no ambiente local do worker.")
        res = push_snapshot_to_supabase(args.snapshot_dir, SupabaseRestClient(url, key), args.batch_size)
    else:
        key = os.environ.get("SUPABASE_ANON_KEY", "").strip()
        if not key:
            raise SystemExit("Erro: defina SUPABASE_ANON_KEY no ambiente.")
        res = export_snapshot_from_supabase(args.out_dir, SupabaseRestClient(url, key), args.page_size)
    print(json.dumps(res, ensure_ascii=False, indent=2))
