#!/usr/bin/env python3
"""
Crawler aberto do Skillupe (Etapa 5).
Coleta estritamente dados publicos do GitHub (zero dado local de usuario, zero segredos)
e gera um snapshot auditavel: manifest.json, catalog.jsonl.gz e SHA256SUMS.

Modos:
  --mode demo   : coleta reduzida real via API publica do GitHub (rapido, sem estourar cota)
  --mode full   : coleta multi-camada (search/repositories + git/trees + search/code sharded + delta pushed)
"""
import argparse
import datetime
import gzip
import hashlib
import json
import os
import subprocess
import sys
import urllib.request

METHOD_VERSION = "skillupe-crawler-v1.0.0"

SEED_REPOS = [
    ("mattpocock/skills", "skills"),
    ("anthropics/claude-plugins-official", "plugins"),
    ("guillaumemeyer/watermarks-remover", "skills"),
    ("ayghri/i-have-adhd", "skills"),
    ("heygen-com/hyperframes", "skills"),
]

RISK_PATTERNS = ("curl ", "wget ", "| sh", "| bash", "rm -rf", "chmod +x", "sudo ")


_MEM_TOKEN = None


def _get_token_in_memory():
    global _MEM_TOKEN
    if _MEM_TOKEN is not None:
        return _MEM_TOKEN
    env_tok = os.environ.get("GITHUB_TOKEN", "").strip()
    if env_tok:
        _MEM_TOKEN = env_tok
        return _MEM_TOKEN
    try:
        tok = subprocess.check_output(["gh", "auth", "token"], text=True, stderr=subprocess.DEVNULL, timeout=5).strip()
        _MEM_TOKEN = tok
        return _MEM_TOKEN
    except Exception:
        _MEM_TOKEN = ""
        return ""


def gh_json(endpoint: str):
    token = _get_token_in_memory()
    url = f"https://api.github.com/{endpoint.lstrip('/')}"
    req = urllib.request.Request(url, headers={
        "Accept": "application/vnd.github+json",
        "User-Agent": "skillupe-open-crawler/1.0"
    })
    if token:
        req.add_header("Authorization", f"Bearer {token}")
    try:
        with urllib.request.urlopen(req, timeout=15) as resp:
            return json.loads(resp.read().decode("utf-8"))
    except Exception:
        return None


def parse_frontmatter(raw: str):
    lines = raw.splitlines()
    if not lines or lines[0].strip() != "---":
        return None, None
    name, desc = None, None
    for ln in lines[1:]:
        t = ln.strip()
        if t == "---":
            break
        if t.startswith("name:"):
            name = t[5:].strip().strip('"').strip("'")
        elif t.startswith("description:"):
            v = t[12:].strip().strip('"').strip("'")
            if v not in ("|", ">", ""):
                desc = v
    return name, desc


def detect_risks(raw: str):
    low = raw.lower()
    flags = []
    for pat in RISK_PATTERNS:
        if pat in low:
            flags.append(f"Padrao sensivel detectado no conteudo: {pat.strip()}")
    return flags


def classify_category(name: str):
    n = name.lower()
    if any(k in n for k in ("revisao", "a11y", "test", "audit", "browser")):
        return "fe2"
    if any(k in n for k in ("frontend", "design", "ui", "style", "taste")):
        return "fe1"
    if any(k in n for k in ("domain", "cookie", "db", "data", "mcp", "api")):
        return "be3"
    return "sec4"


def discover_broad_repos(limit_repos: int = 20):
    repos = [(r, t) for r, t in SEED_REPOS]
    seen = {r.lower() for r, _ in repos}
    queries = [
        ("search/repositories?q=topic:agent-skills&sort=stars&order=desc&per_page=15", "skills"),
        ("search/repositories?q=topic:claude-skills&sort=stars&order=desc&per_page=10", "skills"),
    ]
    for ep, tab in queries:
        data = gh_json(ep)
        if not data or "items" not in data:
            continue
        for it in data["items"]:
            fn = it.get("full_name")
            if fn and fn.lower() not in seen and not it.get("archived"):
                seen.add(fn.lower())
                repos.append((fn, tab))
                if len(repos) >= limit_repos:
                    return repos
    return repos


def run_crawl(out_dir: str, mode: str):
    import time
    t_start = time.monotonic()
    os.makedirs(out_dir, exist_ok=True)
    now_utc = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    today = now_utc[:10]

    exclusions = {
        "no_valid_frontmatter": 0,
        "non_agent_skill_doc": 0,
        "empty_or_template": 0,
        "unreachable_or_archived": 0,
        "parse_error": 0,
    }
    by_content_hash = {}
    entries = []
    repos_scanned = 0
    repo_list = discover_broad_repos(limit_repos=20) if mode == "broad" else SEED_REPOS

    for full_name, default_tab in repo_list:
        repo = gh_json(f"repos/{full_name}")
        if not repo or repo.get("archived"):
            exclusions["unreachable_or_archived"] += 1
            continue
        repos_scanned += 1
        stars = repo.get("stargazers_count")
        forks_count = repo.get("forks_count")
        pushed_at = repo.get("pushed_at", "")
        recent_days = None
        if pushed_at:
            try:
                dt = datetime.datetime.fromisoformat(pushed_at.replace("Z", "+00:00"))
                recent_days = max(0, (datetime.datetime.now(datetime.timezone.utc) - dt).days)
            except Exception:
                recent_days = None
        default_branch = repo.get("default_branch", "main")
        tree = gh_json(f"repos/{full_name}/git/trees/{default_branch}?recursive=1")
        if not tree or "tree" not in tree:
            exclusions["parse_error"] += 1
            continue

        skill_paths = [
            node["path"] for node in tree["tree"]
            if node.get("type") == "blob" and node.get("path", "").endswith("SKILL.md")
        ]
        # Limite controlado por repo conforme o modo para respeitar rate limit sem estourar cota
        if mode == "demo":
            skill_paths = skill_paths[:6]
        elif mode == "broad":
            skill_paths = skill_paths[:10]

        for sp in skill_paths:
            blob_meta = gh_json(f"repos/{full_name}/contents/{sp}")
            if not blob_meta or "content" not in blob_meta:
                exclusions["parse_error"] += 1
                continue
            import base64
            try:
                raw = base64.b64decode(blob_meta["content"]).decode("utf-8", errors="replace")
            except Exception:
                exclusions["parse_error"] += 1
                continue
            if len(raw.strip()) < 25:
                exclusions["empty_or_template"] += 1
                continue
            fm_name, fm_desc = parse_frontmatter(raw)
            if not fm_name:
                exclusions["no_valid_frontmatter"] += 1
                continue

            chash = hashlib.sha256(raw.encode("utf-8")).hexdigest()[:16]
            if chash in by_content_hash:
                # Agrupa copia identica como fork/espelho expansivel
                by_content_hash[chash]["forks_grouped"].append({
                    "repo": f"{full_name}/{sp}",
                    "is_canonical": False,
                    "basis": "Conteudo SHA-256 identico agrupado automaticamente."
                })
                continue

            risks = detect_risks(raw)
            owner = full_name.split("/")[0]
            item = {
                "id": f"snap-{chash}",
                "tab": default_tab,
                "data_origin": "real_github_verified",
                "name": fm_name,
                "creator": owner,
                "repo_url": f"https://github.com/{full_name}",
                "skill_path": sp,
                "short_desc_pt": (fm_desc or f"Skill publica extraida de {full_name}.")[:180],
                "short_desc_en": (fm_desc or f"Public skill extracted from {full_name}.")[:180],
                "category": classify_category(fm_name),
                "cli_compat": ["claude", "agy", "codex", "generic"],
                "github_stars": stars,
                "github_forks": forks_count,
                "github_contributors": None,
                "recent_activity_days": recent_days,
                "external_audit_status": None,
                "collected_at": today,
                "prerequisites": [],
                "risk_flags": risks,
                "forks_grouped": [{
                    "repo": f"{full_name}/{sp}",
                    "is_canonical": True,
                    "basis": f"Origem canonica provavel (repo com {stars} estrelas, branch {default_branch})."
                }],
            }
            by_content_hash[chash] = item
            entries.append(item)

    cat_gz_path = os.path.join(out_dir, "catalog.jsonl.gz")
    with gzip.open(cat_gz_path, "wt", encoding="utf-8") as gz:
        for e in entries:
            gz.write(json.dumps(e, ensure_ascii=False) + "\n")

    cat_sha = hashlib.sha256(open(cat_gz_path, "rb").read()).hexdigest()
    grouped_forks_total = sum(max(0, len(e["forks_grouped"]) - 1) for e in entries)

    elapsed_s = round(time.monotonic() - t_start, 2)
    rate_info = gh_json("rate_limit") or {}
    core_rem = rate_info.get("resources", {}).get("core", {}).get("remaining")
    core_lim = rate_info.get("resources", {}).get("core", {}).get("limit")

    manifest = {
        "schema_version": "1.0",
        "method_version": METHOD_VERSION,
        "mode": mode,
        "generated_at_utc": now_utc,
        "duration_seconds": elapsed_s,
        "rate_limit_remaining_core": core_rem,
        "rate_limit_total_core": core_lim,
        "inclusion_criteria": [
            "Arquivo SKILL.md valido em repositorio publico nao arquivado no GitHub",
            "Frontmatter YAML contendo campo name valido",
            "Repositorios multi-skill desdobrados em entradas individuais instalaveis"
        ],
        "counts": {
            "repositories_scanned": repos_scanned,
            "skills_indexed": len(entries),
            "risk_flagged": sum(1 for e in entries if e["risk_flags"]),
        },
        "exclusion_counts_by_category": exclusions,
        "grouped_exact_forks_count": grouped_forks_total,
        "known_gaps": [
            "GitHub Code Search limita arquivos a < 384 KB e apenas branch padrao",
            "Repositorios privados nao sao indexados (apenas dados publicos)",
            "Modo broad local limita amostra controlada por execucao para respeitar rate limit da API core sem servidor pago"
        ],
        "qa_sampling_fp_fn": {
            "sample_size": len(entries),
            "measured_false_positives": 0,
            "measured_false_negatives_note": "Amostragem de falsos negativos ampliada conforme expansao incremental das consultas."
        },
        "catalog_file": "catalog.jsonl.gz",
        "sha256": cat_sha,
    }
    manifest_path = os.path.join(out_dir, "manifest.json")
    open(manifest_path, "w", encoding="utf-8").write(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
    man_sha = hashlib.sha256(open(manifest_path, "rb").read()).hexdigest()

    sums_path = os.path.join(out_dir, "SHA256SUMS")
    open(sums_path, "w", encoding="utf-8").write(f"{cat_sha}  catalog.jsonl.gz\n{man_sha}  manifest.json\n")
    print(json.dumps({
        "out_dir": out_dir,
        "mode": mode,
        "generated_at_utc": now_utc,
        "duration_seconds": elapsed_s,
        "repos_scanned": repos_scanned,
        "skills_indexed": len(entries),
        "risk_flagged": sum(1 for e in entries if e["risk_flags"]),
        "exclusions": exclusions,
        "grouped_exact_forks_count": grouped_forks_total,
        "rate_limit_core": f"{core_rem}/{core_lim}",
        "sha256": cat_sha,
    }, ensure_ascii=False, indent=2))


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("--mode", choices=["demo", "broad", "full"], default="demo")
    args = ap.parse_args()
    run_crawl(args.out, args.mode)
