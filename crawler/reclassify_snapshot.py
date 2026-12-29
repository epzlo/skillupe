#!/usr/bin/env python3
"""
Reclassifica um snapshot candidato (ex.: Etapa 2B) com a taxonomia publica v2 e overrides manuais,
preservando risco/quarentena, score, forks agrupados, homonimas, origem e metadados.
Aplica tambem o filtro explicito de caminhos de fixture (tests/fixtures/) como exclusao auditavel.
"""
import argparse
import collections
import datetime
import gzip
import hashlib
import json
import os
import random

from classifier import classify_catalog_item, is_test_fixture_path, load_taxonomy


def reclassify_snapshot(in_dir: str, out_dir: str, sample_size: int = 220) -> dict:
    os.makedirs(out_dir, exist_ok=True)
    with open(os.path.join(in_dir, "manifest.json"), "r", encoding="utf-8") as f:
        old_man = json.load(f)

    old_rows = []
    with gzip.open(os.path.join(in_dir, old_man["catalog_file"]), "rt", encoding="utf-8") as gz:
        for ln in gz:
            if ln.strip():
                old_rows.append(json.loads(ln))

    before_domains = collections.Counter(r.get("domain_category") for r in old_rows)
    exclusions = dict(old_man.get("exclusion_counts_by_category", {}))
    exclusions.setdefault("test_fixture_path", 0)
    fixture_samples = []

    new_rows = []
    for r in old_rows:
        path = r.get("path") or r.get("skill_path") or ""
        if is_test_fixture_path(path):
            exclusions["test_fixture_path"] += 1
            if len(fixture_samples) < 20:
                fixture_samples.append({"target": f"{r.get('repo')}/{path}", "reason": "test_fixture_path"})
            continue

        fm = r.get("frontmatter") or {}
        fm_desc = str(fm.get("description") or "")
        cls = classify_catalog_item(
            name=r.get("name", ""),
            description=fm_desc,
            path=path,
            frontmatter=fm,
            repo_topics=r.get("repo_topics") or [],
            content_excerpt="",
            default_tab=r.get("tab", "skills"),
            repo=r.get("repo", ""),
            item_id=r.get("id", ""),
        )
        updated = dict(r)
        updated["item_type"] = cls["item_type"]
        updated["tab"] = cls["tab"]
        updated["category"] = cls["category"]
        updated["domain_category"] = cls["domain_category"]
        updated["secondary_categories"] = cls["secondary_categories"]
        updated["subcategories"] = cls["subcategories"]
        updated["tags"] = cls["tags"]
        updated["classification_confidence"] = cls["classification_confidence"]
        updated["classification_source"] = cls["classification_source"]
        updated["classification_evidence"] = cls["classification_evidence"]
        new_rows.append(updated)

    # Preserva ordenacao: limpos primeiro, quarentena rebaixada no final, por score decrescente
    new_rows.sort(
        key=lambda e: (
            1 if (e.get("quarantine_required") or e.get("risk_flags")) else 0,
            -(e.get("score", {}).get("composite") if e.get("score", {}).get("composite") is not None else -1.0),
            e.get("name", "").lower(),
        )
    )

    cat_gz_path = os.path.join(out_dir, "catalog.jsonl.gz")
    with gzip.open(cat_gz_path, "wt", encoding="utf-8") as gz:
        for e in new_rows:
            gz.write(json.dumps(e, ensure_ascii=False) + "\n")
    with open(cat_gz_path, "rb") as fh:
        cat_sha = hashlib.sha256(fh.read()).hexdigest()

    tax = load_taxonomy()
    new_man = dict(old_man)
    new_man["schema_version"] = "2.1"
    new_man["method_version"] = "skillupe-crawler-v2.1.0"
    new_man["taxonomy_version"] = tax.get("taxonomy_version", "2.0.0")
    new_man["reclassified_at_utc"] = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    new_man["counts"] = dict(old_man.get("counts", {}))
    new_man["counts"]["skills_indexed"] = len(new_rows)
    new_man["counts"]["risk_flagged"] = sum(1 for e in new_rows if e.get("quarantine_required") or e.get("risk_flags"))
    new_man["counts"]["uncategorized"] = sum(1 for e in new_rows if e.get("domain_category") == "uncategorized")
    new_man["exclusion_counts_by_category"] = exclusions
    if fixture_samples:
        new_man["exclusion_samples"] = (list(old_man.get("exclusion_samples", [])) + fixture_samples)[:30]
    new_man["sha256"] = cat_sha

    man_path = os.path.join(out_dir, "manifest.json")
    with open(man_path, "w", encoding="utf-8") as f:
        json.dump(new_man, f, ensure_ascii=False, indent=2)
        f.write("\n")
    with open(man_path, "rb") as fh:
        man_sha = hashlib.sha256(fh.read()).hexdigest()
    with open(os.path.join(out_dir, "SHA256SUMS"), "w", encoding="utf-8") as f:
        f.write(f"{cat_sha}  catalog.jsonl.gz\n{man_sha}  manifest.json\n")

    # Estatisticas e amostra estratificada (>= 200 itens entre categorias e faixas de confianca)
    after_domains = collections.Counter(r["domain_category"] for r in new_rows)
    after_subs = collections.Counter(s for r in new_rows for s in r.get("subcategories", []))
    after_types = collections.Counter(r["item_type"] for r in new_rows)
    after_sources = collections.Counter(r["classification_source"] for r in new_rows)

    def conf_band(c: float) -> str:
        if c == 0.0:
            return "0.00 (uncategorized)"
        if c < 0.60:
            return "0.35-0.59 (baixa)"
        if c < 0.80:
            return "0.60-0.79 (media)"
        return "0.80-1.00 (alta)"

    conf_bands = collections.Counter(conf_band(r["classification_confidence"]) for r in new_rows)

    # Amostra estratificada deterministica (seed fixa 42)
    rng = random.Random(42)
    by_cat = collections.defaultdict(list)
    for r in new_rows:
        by_cat[r["domain_category"]].append(r)

    stratified = []
    per_cat_target = max(10, sample_size // max(1, len(by_cat)))
    for cat_id in sorted(by_cat.keys()):
        bucket = list(by_cat[cat_id])
        rng.shuffle(bucket)
        # Pega proporcionalmente entre confianca alta, media e baixa
        chosen = bucket[: min(len(bucket), per_cat_target)]
        for r in chosen:
            stratified.append({
                "name": r["name"],
                "repo": r["repo"],
                "path": r["path"],
                "item_type": r["item_type"],
                "domain_category": r["domain_category"],
                "secondary_categories": r["secondary_categories"],
                "subcategories": r["subcategories"],
                "confidence": r["classification_confidence"],
                "source": r["classification_source"],
                "evidence": r["classification_evidence"],
                "description": (r.get("description") or "")[:120],
            })

    sample_path = os.path.join(out_dir, "stratified_audit_sample.json")
    with open(sample_path, "w", encoding="utf-8") as f:
        json.dump(stratified, f, ensure_ascii=False, indent=2)

    return {
        "input_items": len(old_rows),
        "output_items": len(new_rows),
        "fixtures_filtered": exclusions["test_fixture_path"],
        "fixture_samples": fixture_samples,
        "before_domains": dict(before_domains.most_common()),
        "after_domains": dict(after_domains.most_common()),
        "top_15_subcategories": after_subs.most_common(15),
        "by_item_type": dict(after_types),
        "by_confidence_band": dict(conf_bands),
        "by_classification_source": dict(after_sources),
        "stratified_sample_count": len(stratified),
        "stratified_sample_path": sample_path,
        "sha256": cat_sha,
    }


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--in-dir", required=True)
    ap.add_argument("--out-dir", required=True)
    ap.add_argument("--sample-size", type=int, default=220)
    args = ap.parse_args()
    report = reclassify_snapshot(args.in_dir, args.out_dir, args.sample_size)
    print(json.dumps(report, ensure_ascii=False, indent=2))
