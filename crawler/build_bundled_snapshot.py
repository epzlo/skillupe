#!/usr/bin/env python3
"""
Consolida o snapshot embutido v2.2 do Skillupe combinando:
  1. Snapshot reclassificado de skills/plugins da calibracao 3B (GitHub publico)
  2. Conectores MCP reais do Official MCP Registry (registry.modelcontextprotocol.io/v0/servers)
  3. Mods reais de CLIs de agentes via GitHub publico (com guia manual seguro na v1.0)
  4. Badges de compatibilidade com evidencia e confianca (TODOS, CLAUDE, AGY, CODEX, GENERICO)
  5. Resumo factual por metadados reais para itens sem descricao util
"""
import argparse
import collections
import datetime
import gzip
import hashlib
import json
import os

from classifier import build_metadata_summary, infer_cli_compatibility
from collect_ecosystem import collect_cli_mods, collect_mcp_connectors
from crawl_github import GitHubClient


def build_bundled_snapshot(in_dir: str, out_dir: str, mcp_pages: int = 4, limit_mods: int = 60) -> dict:
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(in_dir, "manifest.json"), "r", encoding="utf-8") as f:
        base_man = json.load(f)

    base_rows = []
    with gzip.open(os.path.join(in_dir, base_man["catalog_file"]), "rt", encoding="utf-8") as gz:
        for ln in gz:
            if ln.strip():
                base_rows.append(json.loads(ln))

    # 1. Enriquecer itens base com compat_badges + compat_evidence + resumo por metadados
    enriched = []
    seen_ids = set()
    meta_summary_count = 0
    for r in base_rows:
        eid = r.get("id")
        if eid in seen_ids:
            continue
        seen_ids.add(eid)
        item = dict(r)
        pt_s, en_s, from_meta = build_metadata_summary(item)
        if from_meta:
            meta_summary_count += 1
        item["short_desc_pt"] = pt_s
        item["short_desc_en"] = en_s
        item["description_from_metadata"] = from_meta
        compat = infer_cli_compatibility(
            item_type=item.get("item_type") or "skill",
            path=item.get("path") or item.get("skill_path") or "",
            frontmatter=item.get("frontmatter") or {},
            repo_topics=item.get("repo_topics") or [],
            description=item.get("description") or pt_s,
            data_origin=item.get("data_origin") or "real_github_verified",
        )
        item["cli_compat"] = compat["cli_compat"]
        item["compat_badges"] = compat["compat_badges"]
        item["compat_evidence"] = compat["compat_evidence"]
        item["compat_confidence"] = compat["compat_confidence"]
        item.setdefault("source_registry", "github.com")
        enriched.append(item)

    # 2. Coletar Conectores MCP reais do Official MCP Registry
    mcp_items, mcp_meta = collect_mcp_connectors(max_pages=mcp_pages, limit_per_page=100)
    for it in mcp_items:
        if it["id"] not in seen_ids:
            seen_ids.add(it["id"])
            enriched.append(it)

    # 3. Coletar Mods reais de CLIs de agentes via GitHub publico
    gh = GitHubClient(allow_token=True)
    mod_items, mod_meta = collect_cli_mods(gh, limit_mods=limit_mods)
    for it in mod_items:
        if it["id"] not in seen_ids:
            seen_ids.add(it["id"])
            enriched.append(it)

    # 4. Ordenacao padrao: limpos primeiro, quarentena rebaixada no final, por score composto
    enriched.sort(
        key=lambda e: (
            1 if (e.get("quarantine_required") or e.get("risk_flags")) else 0,
            -(e.get("score", {}).get("composite") if e.get("score", {}).get("composite") is not None else -1.0),
            e.get("name", "").lower(),
        )
    )

    cat_gz_path = os.path.join(out_dir, "catalog.jsonl.gz")
    with gzip.open(cat_gz_path, "wt", encoding="utf-8") as gz:
        for e in enriched:
            gz.write(json.dumps(e, ensure_ascii=False) + "\n")
    with open(cat_gz_path, "rb") as fh:
        cat_sha = hashlib.sha256(fh.read()).hexdigest()

    by_tab = collections.Counter(e.get("tab") for e in enriched)
    by_dom = collections.Counter(e.get("domain_category") for e in enriched)
    by_badge = collections.Counter(b for e in enriched for b in (e.get("compat_badges") or []))

    now_utc = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    manifest = dict(base_man)
    manifest["schema_version"] = "2.2"
    manifest["method_version"] = "skillupe-crawler-v2.2.0"
    manifest["mode"] = "bundled-ecosystem-calibration"
    manifest["generated_at_utc"] = now_utc
    manifest["ecosystem_sources"] = {
        "github_skills_and_plugins": base_man.get("counts", {}),
        "official_mcp_registry": mcp_meta,
        "github_cli_mods": mod_meta,
    }
    manifest["counts"] = {
        "candidates_discovered": base_man.get("counts", {}).get("candidates_discovered", 250),
        "repositories_scanned": base_man.get("counts", {}).get("repositories_scanned", 249) + mod_meta["mods_collected"],
        "skills_indexed": len(enriched),
        "skills_count": by_tab.get("skills", 0),
        "plugins_count": by_tab.get("plugins", 0),
        "mods_count": by_tab.get("mods", 0),
        "connectors_count": by_tab.get("connectors", 0),
        "risk_flagged": sum(1 for e in enriched if e.get("quarantine_required") or e.get("risk_flags")),
        "uncategorized": by_dom.get("uncategorized", 0),
        "homonym_distinct_groups": base_man.get("counts", {}).get("homonym_distinct_groups", 0),
        "metadata_summaries_generated": meta_summary_count,
    }
    manifest["compat_badge_counts"] = dict(by_badge)
    manifest["sha256"] = cat_sha

    man_path = os.path.join(out_dir, "manifest.json")
    with open(man_path, "w", encoding="utf-8") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
        f.write("\n")
    with open(man_path, "rb") as fh:
        man_sha = hashlib.sha256(fh.read()).hexdigest()
    with open(os.path.join(out_dir, "SHA256SUMS"), "w", encoding="utf-8") as f:
        f.write(f"{cat_sha}  catalog.jsonl.gz\n{man_sha}  manifest.json\n")

    return {
        "out_dir": out_dir,
        "total_items": len(enriched),
        "by_tab": dict(by_tab),
        "by_compat_badge": dict(by_badge),
        "top_domains": by_dom.most_common(10),
        "mcp_meta": mcp_meta,
        "mod_meta": mod_meta,
        "compressed_mb": round(os.path.getsize(cat_gz_path) / 1048576, 2),
        "sha256": cat_sha,
    }


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--in-dir", required=True)
    ap.add_argument("--out-dir", required=True)
    ap.add_argument("--mcp-pages", type=int, default=4)
    ap.add_argument("--limit-mods", type=int, default=60)
    args = ap.parse_args()
    print(json.dumps(build_bundled_snapshot(args.in_dir, args.out_dir, args.mcp_pages, args.limit_mods), ensure_ascii=False, indent=2))
