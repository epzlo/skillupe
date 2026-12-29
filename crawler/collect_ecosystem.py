#!/usr/bin/env python3
"""
Coletor publico de ecossistema do Skillupe (Conectores MCP e Mods de CLIs).
Fontes publicas e auditaveis (zero dados locais, zero segredos):
  1. Official MCP Registry API: https://registry.modelcontextprotocol.io/v0/servers
  2. GitHub public search/repositories para mods de CLIs de agentes (claude-code-mod, statusline, theme, hud, etc.)
"""
import datetime
import hashlib
import json
import urllib.parse
import urllib.request

from classifier import classify_catalog_item, infer_cli_compatibility
from crawl_github import GitHubClient, compute_auditable_score, detect_risks

MCP_REGISTRY_URL = "https://registry.modelcontextprotocol.io/v0/servers"

MOD_QUERIES = [
    "claude-code-mod archived:false",
    "claude-code-mods archived:false",
    "topic:claude-code-mod archived:false",
    "claude-code statusline archived:false",
    "claude-code hud archived:false",
    "claude-code theme archived:false",
    "claude-code-statusline archived:false",
    "codex-cli plugin OR mod archived:false",
]


def _http_json(url: str, timeout: int = 20):
    req = urllib.request.Request(
        url,
        headers={
            "Accept": "application/json",
            "User-Agent": "skillupe-open-crawler/2.2",
        },
    )
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            return json.loads(resp.read().decode("utf-8"))
    except Exception:
        return None


def collect_mcp_connectors(max_pages: int = 4, limit_per_page: int = 100) -> tuple[list[dict], dict]:
    """Coleta servidores MCP publicos reais do Registry Oficial MCP."""
    today = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")
    items: list[dict] = []
    seen_names: set[str] = set()
    cursor = None
    pages_fetched = 0

    for _ in range(max_pages):
        qs = f"limit={limit_per_page}"
        if cursor:
            qs += f"&cursor={urllib.parse.quote(cursor)}"
        data = _http_json(f"{MCP_REGISTRY_URL}?{qs}")
        if not data or "servers" not in data:
            break
        pages_fetched += 1
        servers = data.get("servers") or []
        if not servers:
            break

        for wrap in servers:
            srv = wrap.get("server") if isinstance(wrap, dict) and "server" in wrap else wrap
            if not isinstance(srv, dict):
                continue
            name = str(srv.get("name") or "").strip()
            if not name or name.lower() in seen_names:
                continue
            seen_names.add(name.lower())

            desc = str(srv.get("description") or "").strip()
            repo_obj = srv.get("repository") or {}
            repo_url = str(repo_obj.get("url") or "").strip()
            if not repo_url:
                repo_url = f"https://registry.modelcontextprotocol.io/v0/servers?search={urllib.parse.quote(name)}"
            repo_slug = ""
            if "github.com/" in repo_url:
                parts = repo_url.split("github.com/", 1)[1].strip("/").replace(".git", "").split("/")
                if len(parts) >= 2:
                    repo_slug = f"{parts[0]}/{parts[1]}"
            creator = repo_slug.split("/")[0] if repo_slug else (name.split("/")[0] if "/" in name else "mcp-registry")
            version = str(srv.get("version") or "").strip()

            short_name = name.split("/")[-1] if "/" in name else name
            desc_from_meta = False
            if len(desc) < 15:
                desc = f"Conector MCP publico ({name}) listado no Official MCP Registry" + (f" v{version}" if version else "") + "."
                desc_from_meta = True

            cls = classify_catalog_item(
                name=short_name,
                description=desc,
                path="mcp.json",
                frontmatter={"name": name, "description": desc, "version": version},
                repo_topics=["mcp", "mcp-server"],
                default_tab="connectors",
                repo=repo_slug or name,
            )
            compat = infer_cli_compatibility(
                item_type="connector",
                path="mcp.json",
                frontmatter={"name": name, "description": desc},
                repo_topics=["mcp", "mcp-server"],
                description=desc,
                data_origin="mcp_registry_verified",
            )
            h16 = hashlib.sha256(f"mcp:{name}".encode("utf-8")).hexdigest()[:16]
            score = compute_auditable_score(None, None, None, "registry_listed", today)

            items.append({
                "id": f"mcp-{h16}",
                "item_type": "connector",
                "tab": "connectors",
                "data_origin": "mcp_registry_verified",
                "source_registry": "registry.modelcontextprotocol.io",
                "repo": repo_slug or name,
                "repo_url": repo_url,
                "repo_topics": ["mcp", "mcp-server"],
                "path": "mcp.json",
                "skill_path": "mcp.json",
                "name": short_name,
                "creator": creator,
                "description": desc[:240],
                "short_desc_pt": desc[:180],
                "short_desc_en": desc[:180],
                "description_from_metadata": desc_from_meta,
                "frontmatter": {"name": name, "version": version, "registry": "official-mcp"},
                "license": None,
                "github_stars": None,
                "github_forks": None,
                "github_contributors": None,
                "pushed_at": None,
                "recent_activity_days": None,
                "branch": None,
                "commit_sha": version or None,
                "collected_at": today,
                "external_audit_status": "registry_listed",
                "cli_compat": compat["cli_compat"],
                "compat_badges": compat["compat_badges"],
                "compat_evidence": compat["compat_evidence"],
                "compat_confidence": compat["compat_confidence"],
                "prerequisites": ["Cliente com suporte a Model Context Protocol (MCP)"],
                "risk_flags": [],
                "quarantine_required": False,
                "score": score,
                "category": cls["category"],
                "domain_category": cls["domain_category"],
                "secondary_categories": cls["secondary_categories"],
                "subcategories": cls["subcategories"],
                "tags": sorted(set(cls["tags"] + ["mcp"]))[:8],
                "classification_confidence": cls["classification_confidence"],
                "classification_source": cls["classification_source"],
                "classification_evidence": cls["classification_evidence"],
                "content_sha256": hashlib.sha256(f"mcp:{name}:{version}".encode("utf-8")).hexdigest(),
                "homonym_distinct_count": 1,
                "forks_grouped": [{
                    "repo": repo_slug or name,
                    "is_canonical": True,
                    "basis": "Listado oficialmente em registry.modelcontextprotocol.io/v0/servers.",
                }],
            })

        meta = data.get("metadata") or {}
        cursor = meta.get("nextCursor")
        if not cursor:
            break

    return items, {"source": MCP_REGISTRY_URL, "pages_fetched": pages_fetched, "connectors_collected": len(items)}


def collect_cli_mods(client: GitHubClient, limit_mods: int = 80) -> tuple[list[dict], dict]:
    """Coleta mods publicos reais de CLIs de agentes via GitHub Search API (com guia manual seguro na v1.0)."""
    today = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")
    items: list[dict] = []
    seen_repos: set[str] = set()

    for q_raw in MOD_QUERIES:
        if len(items) >= limit_mods:
            break
        q = urllib.parse.quote(q_raw)
        data = client.get_json(f"search/repositories?q={q}&sort=stars&order=desc&per_page=25")
        if not data or "items" not in data:
            continue
        for repo in data["items"]:
            if len(items) >= limit_mods:
                break
            fn = repo.get("full_name") or ""
            if not fn or fn.lower() in seen_repos or repo.get("archived") or repo.get("private"):
                continue
            seen_repos.add(fn.lower())

            name = repo.get("name") or fn.split("/")[-1]
            owner = fn.split("/")[0]
            desc = str(repo.get("description") or "").strip()
            topics = [str(t).lower() for t in (repo.get("topics") or []) if str(t).strip()]
            stars = repo.get("stargazers_count")
            forks_count = repo.get("forks_count")
            lic = (repo.get("license") or {}).get("spdx_id")
            if lic in ("NOASSERTION", "", None):
                lic = None
            pushed_at = repo.get("pushed_at") or ""
            recent_days = None
            if pushed_at:
                try:
                    dt = datetime.datetime.fromisoformat(pushed_at.replace("Z", "+00:00"))
                    recent_days = max(0, (datetime.datetime.now(datetime.timezone.utc) - dt).days)
                except Exception:
                    recent_days = None

            desc_from_meta = False
            if len(desc) < 15:
                top_str = ", ".join(topics[:4]) if topics else "CLI mod"
                desc = f"Mod publico de CLI ({fn}) com topicos: {top_str}."
                desc_from_meta = True

            cls = classify_catalog_item(
                name=name,
                description=desc,
                path="README.md",
                frontmatter={"name": name, "description": desc},
                repo_topics=topics,
                default_tab="mods",
                repo=fn,
            )
            compat = infer_cli_compatibility(
                item_type="mod",
                path="README.md",
                frontmatter={"name": name, "description": desc},
                repo_topics=topics,
                description=f"{name} {desc}",
                data_origin="real_github_verified",
            )
            h16 = hashlib.sha256(f"mod:{fn}".encode("utf-8")).hexdigest()[:16]
            score = compute_auditable_score(stars, None, recent_days, None, today)
            risks = detect_risks(desc)
            # Regra D3: mod sem formato padrao nao recebe patch automatico na v1.0
            risk_flags = list(risks)
            if not any("patch automatico" in r.lower() for r in risk_flags):
                risk_flags.append("Mod sem formato padrao: revisao manual obrigatoria (sem patch automatico na v1.0).")

            items.append({
                "id": f"mod-{h16}",
                "item_type": "mod",
                "tab": "mods",
                "data_origin": "real_github_verified",
                "source_registry": "github.com",
                "repo": fn,
                "repo_url": f"https://github.com/{fn}",
                "repo_topics": topics,
                "path": "README.md",
                "skill_path": "README.md",
                "name": name,
                "creator": owner,
                "description": desc[:240],
                "short_desc_pt": desc[:180],
                "short_desc_en": desc[:180],
                "description_from_metadata": desc_from_meta,
                "frontmatter": {"name": name, "description": desc, "topics": topics},
                "license": lic,
                "github_stars": stars,
                "github_forks": forks_count,
                "github_contributors": None,
                "pushed_at": pushed_at,
                "recent_activity_days": recent_days,
                "branch": repo.get("default_branch") or "main",
                "commit_sha": None,
                "collected_at": today,
                "external_audit_status": None,
                "cli_compat": compat["cli_compat"],
                "compat_badges": compat["compat_badges"],
                "compat_evidence": compat["compat_evidence"],
                "compat_confidence": compat["compat_confidence"],
                "prerequisites": ["Backup manual da configuracao do CLI antes de aplicar"],
                "risk_flags": risk_flags,
                "quarantine_required": True,
                "safe_guide_pt": f"Guia seguro (v1.0): 1) Faca backup das configuracoes do CLI; 2) Revise o repositorio https://github.com/{fn}; 3) Aplique manualmente fora do Skillupe.",
                "safe_guide_en": f"Safe guide (v1.0): 1) Back up CLI config; 2) Review https://github.com/{fn}; 3) Apply manually outside Skillupe.",
                "score": score,
                "category": cls["category"],
                "domain_category": cls["domain_category"],
                "secondary_categories": cls["secondary_categories"],
                "subcategories": cls["subcategories"],
                "tags": sorted(set(cls["tags"] + ["mod"]))[:8],
                "classification_confidence": cls["classification_confidence"],
                "classification_source": cls["classification_source"],
                "classification_evidence": cls["classification_evidence"],
                "content_sha256": hashlib.sha256(f"mod:{fn}:{pushed_at}".encode("utf-8")).hexdigest(),
                "homonym_distinct_count": 1,
                "forks_grouped": [{
                    "repo": fn,
                    "is_canonical": True,
                    "basis": f"Repositorio publico GitHub ({stars} estrelas, branch {repo.get('default_branch') or 'main'}).",
                }],
            })

    return items, {"source": "github.com/search/repositories", "queries": len(MOD_QUERIES), "mods_collected": len(items)}
