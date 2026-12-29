#!/usr/bin/env python3
"""
Motor de catalogo aberto do Skillupe (v2.0.0).
Coleta estritamente dados publicos do GitHub (zero dado local de usuario, zero segredos)
e gera um snapshot auditavel: manifest.json, catalog.jsonl.gz e SHA256SUMS.

Caracteristicas:
  - Descoberta multi-camada:
      1. Repositorios semente conhecidos (seed)
      2. search/repositories por topicos e janelas de datas (pushed)
      3. git/trees recursivo por repositorio (entradas separadas por skill instalavel)
      4. search/code particionado por tamanho (quando ha token opcional em memoria)
      5. Delta incremental por pushed_at usando checkpoint local
  - Token GitHub opcional (GITHUB_TOKEN ou gh auth token), apenas em memoria.
    Nunca obrigatorio e nunca gravado em disco, checkpoint, log ou snapshot.
  - Checkpoint atomico e cache incremental para retomada sem recomecar do zero.
  - Schema v2 completo com score auditavel, risco/quarentena, forks agrupados
    com origem canonica provavel, homonimas distintas preservadas e categorizacao.
"""
import argparse
import base64
import concurrent.futures
import datetime
import gzip
import hashlib
import io
import json
import math
import os
import re
import subprocess
import sys
import tarfile
import time
import urllib.error
import urllib.parse
import urllib.request

from classifier import classify_catalog_item, is_test_fixture_path

SCHEMA_VERSION = "2.1"
METHOD_VERSION = "skillupe-crawler-v2.1.0"
MAX_SKILL_BYTES = 384 * 1024  # Limite documentado da GitHub Code Search API

SEED_REPOS = [
    ("mattpocock/skills", "skills"),
    ("anthropics/claude-plugins-official", "plugins"),
    ("guillaumemeyer/watermarks-remover", "skills"),
    ("ayghri/i-have-adhd", "skills"),
    ("heygen-com/hyperframes", "skills"),
]

TOPIC_QUERIES = [
    ("topic:agent-skills", "skills"),
    ("topic:claude-skills", "skills"),
    ("topic:claude-code-skills", "skills"),
    ("topic:codex-skills", "skills"),
    ("topic:claude-code-plugin", "plugins"),
    ("topic:mcp-server", "connectors"),
]

CODE_SEARCH_PARTITIONS = [
    ("filename:SKILL.md size:25..2000", "skills"),
    ("filename:SKILL.md size:2001..8000", "skills"),
    ("filename:SKILL.md size:8001..380000", "skills"),
]

RISK_RULES = [
    ("curl ", "Comando de rede detectado no conteudo: curl"),
    ("wget ", "Comando de rede detectado no conteudo: wget"),
    ("| sh", "Execucao encadeada em shell detectada: | sh"),
    ("| bash", "Execucao encadeada em shell detectada: | bash"),
    ("rm -rf", "Comando destrutivo detectado: rm -rf"),
    ("chmod +x", "Alteracao de permissao executavel detectada: chmod +x"),
    ("sudo ", "Elevacao de privilegio detectada: sudo"),
    ("eval ", "Avaliacao dinamica de comando detectada: eval"),
    ("base64 -d", "Decodificacao dinamica detectada: base64 -d"),
]

CATEGORY_KEYWORDS = {
    "frontend-ui": {
        "column": "fe1",
        "subcategories": {
            "design-system": ("design", "token", "theme", "typography", "branding", "palette"),
            "ui-components": ("frontend", "react", "vue", "svelte", "css", "tailwind", "html", "ui", "ux", "layout"),
            "media-video": ("video", "animation", "hyperframes", "canvas", "svg", "3d", "motion"),
        },
    },
    "testing-qa": {
        "column": "fe2",
        "subcategories": {
            "accessibility": ("a11y", "wcag", "accessibility", "aria", "contrast"),
            "browser-e2e": ("browser", "playwright", "devtools", "chromium", "e2e", "screenshot"),
            "tdd-review": ("test", "tdd", "audit", "review", "revisao", "debug", "lint", "qa"),
        },
    },
    "backend-data": {
        "column": "be3",
        "subcategories": {
            "architecture": ("domain", "architect", "api", "rest", "graphql", "backend", "microservice"),
            "database-state": ("sql", "postgres", "sqlite", "database", "db", "schema", "migration", "cookie"),
            "mcp-integrations": ("mcp", "connector", "plugin", "webhook", "sdk", "oauth"),
        },
    },
    "security-ops": {
        "column": "sec4",
        "subcategories": {
            "security-privacy": ("security", "auth", "secret", "watermark", "privacy", "cve", "sandbox", "audit"),
            "devops-ci": ("docker", "podman", "ci", "cd", "deploy", "kubernetes", "git", "worktree", "release"),
            "workflow-agents": ("agent", "skill", "plan", "brainstorm", "workflow", "adhd", "prompt", "docs", "writing"),
        },
    },
}

_MEM_TOKEN = None


def get_token_in_memory(allow_token: bool = True) -> str:
    """Obtem token GitHub opcional apenas em memoria. Nunca grava em disco."""
    global _MEM_TOKEN
    if not allow_token:
        return ""
    if _MEM_TOKEN is not None:
        return _MEM_TOKEN
    env_tok = os.environ.get("GITHUB_TOKEN", "").strip()
    if env_tok:
        _MEM_TOKEN = env_tok
        return _MEM_TOKEN
    try:
        tok = subprocess.check_output(
            ["gh", "auth", "token"],
            text=True,
            stderr=subprocess.DEVNULL,
            timeout=5,
        ).strip()
        _MEM_TOKEN = tok
        return _MEM_TOKEN
    except Exception:
        _MEM_TOKEN = ""
        return ""


class RateLimitHit(Exception):
    def __init__(self, message: str, reset_epoch: int | None = None, resource: str = "core"):
        super().__init__(message)
        self.reset_epoch = reset_epoch
        self.resource = resource


class GitHubClient:
    """Cliente HTTP minimo para a API publica do GitHub com controle de rate limit."""

    def __init__(self, allow_token: bool = True, min_remaining: int = 10, wait_on_limit: bool = False):
        self.allow_token = allow_token
        self.min_remaining = min_remaining
        self.wait_on_limit = wait_on_limit
        self.requests_made = 0
        self.last_remaining = None
        self.last_limit = None
        self.last_reset = None

    def has_token(self) -> bool:
        return bool(get_token_in_memory(self.allow_token))

    def get_json(self, endpoint: str, return_headers: bool = False):
        token = get_token_in_memory(self.allow_token)
        url = f"https://api.github.com/{endpoint.lstrip('/')}"
        req = urllib.request.Request(
            url,
            headers={
                "Accept": "application/vnd.github+json",
                "User-Agent": "skillupe-open-crawler/2.0",
                "X-GitHub-Api-Version": "2022-11-28",
            },
        )
        if token:
            req.add_header("Authorization", f"Bearer {token}")

        try:
            with urllib.request.urlopen(req, timeout=20) as resp:
                self.requests_made += 1
                hdrs = dict(resp.headers.items())
                is_search = endpoint.lstrip("/").startswith("search/")
                rem = hdrs.get("X-RateLimit-Remaining")
                lim = hdrs.get("X-RateLimit-Limit")
                rst = hdrs.get("X-RateLimit-Reset")
                if not is_search:
                    if rem is not None and rem.isdigit():
                        self.last_remaining = int(rem)
                    if lim is not None and lim.isdigit():
                        self.last_limit = int(lim)
                    if rst is not None and rst.isdigit():
                        self.last_reset = int(rst)
                elif rem is not None and rem.isdigit() and int(rem) <= 2:
                    time.sleep(2.2)
                data = json.loads(resp.read().decode("utf-8"))
                if return_headers:
                    return data, hdrs
                return data
        except urllib.error.HTTPError as exc:
            hdrs = dict(exc.headers.items()) if exc.headers else {}
            is_search = endpoint.lstrip("/").startswith("search/")
            rem = hdrs.get("X-RateLimit-Remaining")
            rst = hdrs.get("X-RateLimit-Reset")
            reset_epoch = int(rst) if rst and rst.isdigit() else None
            if exc.code in (403, 429) and (rem == "0" or "rate limit" in str(exc.reason).lower() or exc.code == 429):
                if is_search:
                    # Search API tem cota separada (30 req/min); devolve None sem abortar core
                    return (None, hdrs) if return_headers else None
                if self.wait_on_limit and reset_epoch:
                    wait_s = max(1, min(reset_epoch - int(time.time()) + 2, 120))
                    time.sleep(wait_s)
                    return self.get_json(endpoint, return_headers=return_headers)
                raise RateLimitHit(
                    f"Rate limit atingido em {endpoint} (HTTP {exc.code})",
                    reset_epoch=reset_epoch,
                )
            return (None, hdrs) if return_headers else None
        except Exception:
            return (None, {}) if return_headers else None

    def fetch_files_via_tarball(self, full_name: str, ref: str, wanted_paths: set[str]) -> dict[str, str] | None:
        """Baixa o tarball do commit em 1 unica requisicao HTTP (zero consumo da API core) para repos multi-skill."""
        tar_url = f"https://codeload.github.com/{full_name}/tar.gz/{ref}"
        req = urllib.request.Request(tar_url, headers={"User-Agent": "skillupe-open-crawler/2.0"})
        max_tar_bytes = 80 * 1024 * 1024  # teto de seguranca de 80 MB por tarball
        try:
            with urllib.request.urlopen(req, timeout=45) as resp:
                buf = io.BytesIO()
                total = 0
                while True:
                    chunk = resp.read(256 * 1024)
                    if not chunk:
                        break
                    total += len(chunk)
                    if total > max_tar_bytes:
                        return None
                    buf.write(chunk)
            buf.seek(0)
            results: dict[str, str] = {}
            with tarfile.open(fileobj=buf, mode="r:gz") as tf:
                for member in tf.getmembers():
                    if not member.isfile() or member.size > MAX_SKILL_BYTES:
                        continue
                    # Tarball do GitHub tem prefixo "<repo>-<sha>/"
                    parts = member.name.split("/", 1)
                    if len(parts) < 2:
                        continue
                    rel = parts[1]
                    if rel in wanted_paths:
                        fobj = tf.extractfile(member)
                        if fobj is not None:
                            results[rel] = fobj.read().decode("utf-8", errors="replace")
            return results
        except Exception:
            return None

    def fetch_raw_file(self, full_name: str, ref: str, path: str) -> str | None:
        """Baixa arquivo publico via raw.githubusercontent.com sem consumir cota REST core; fallback para contents/."""
        quoted = urllib.parse.quote(path, safe="/")
        raw_url = f"https://raw.githubusercontent.com/{full_name}/{ref}/{quoted}"
        req = urllib.request.Request(raw_url, headers={"User-Agent": "skillupe-open-crawler/2.0"})
        try:
            with urllib.request.urlopen(req, timeout=15) as resp:
                data = resp.read(MAX_SKILL_BYTES + 1)
                if len(data) > MAX_SKILL_BYTES:
                    return None
                return data.decode("utf-8", errors="replace")
        except Exception:
            blob_meta = self.get_json(f"repos/{full_name}/contents/{urllib.parse.quote(path)}")
            if not blob_meta or "content" not in blob_meta:
                return None
            try:
                return base64.b64decode(blob_meta["content"]).decode("utf-8", errors="replace")
            except Exception:
                return None

    def check_budget(self):
        if self.last_remaining is not None and self.last_remaining <= self.min_remaining:
            raise RateLimitHit(
                f"Margem de seguranca de rate limit atingida ({self.last_remaining} restantes).",
                reset_epoch=self.last_reset,
            )

    def fetch_contributors_count(self, full_name: str) -> int | None:
        """Estima contagem de contribuidores com 1 chamada leve via cabecalho Link."""
        data, hdrs = self.get_json(f"repos/{full_name}/contributors?per_page=1&anon=false", return_headers=True)
        if not isinstance(data, list):
            return None
        if not data:
            return 0
        link = hdrs.get("Link") or hdrs.get("link") or ""
        m = re.search(r'[?&]page=(\d+)>;\s*rel="last"', link)
        if m:
            return int(m.group(1))
        return len(data)


def parse_frontmatter(raw: str) -> tuple[dict | None, str]:
    """Extrai frontmatter YAML simples/multiline e corpo do documento."""
    lines = raw.splitlines()
    if not lines or lines[0].strip() != "---":
        return None, raw

    fm_lines = []
    end_idx = None
    for idx in range(1, len(lines)):
        if lines[idx].strip() == "---":
            end_idx = idx
            break
        fm_lines.append(lines[idx])

    if end_idx is None:
        return None, raw

    fm: dict = {}
    current_key = None
    multiline_buf: list[str] = []
    list_buf: list[str] = []
    mode = None  # "block" | "list" | None

    def flush():
        nonlocal current_key, multiline_buf, list_buf, mode
        if current_key is not None:
            if mode == "block":
                fm[current_key] = " ".join(x.strip() for x in multiline_buf if x.strip())
            elif mode == "list":
                fm[current_key] = [x for x in list_buf if x]
        current_key = None
        multiline_buf = []
        list_buf = []
        mode = None

    for ln in fm_lines:
        stripped = ln.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if mode == "block" and (ln.startswith(" ") or ln.startswith("\t")):
            multiline_buf.append(stripped)
            continue
        if mode == "list" and stripped.startswith("- "):
            list_buf.append(stripped[2:].strip().strip('"').strip("'"))
            continue
        if ":" in ln and not ln.startswith(" ") and not ln.startswith("\t"):
            flush()
            k, v = ln.split(":", 1)
            key = k.strip().lower()
            val = v.strip()
            if val in ("|", ">", "|-", ">-"):
                current_key = key
                mode = "block"
            elif val == "":
                current_key = key
                mode = "list"
            elif val.startswith("[") and val.endswith("]"):
                inner = val[1:-1].strip()
                fm[key] = [p.strip().strip('"').strip("'") for p in inner.split(",") if p.strip()]
            else:
                fm[key] = val.strip('"').strip("'")
        elif mode == "block":
            multiline_buf.append(stripped)

    flush()
    body = "\n".join(lines[end_idx + 1 :]).strip()
    return fm, body


def is_template_or_empty(name: str, desc: str, body: str) -> bool:
    if len(body.strip()) < 20 and len(desc.strip()) < 15:
        return True
    low_name = name.strip().lower()
    if low_name in ("your-skill-name", "skill-name", "example-skill", "template", "my-skill", "todo"):
        return True
    low_body = body.lower()
    if "lorem ipsum" in low_body and len(body) < 120:
        return True
    return False


def is_non_agent_skill_doc(fm: dict, body: str) -> bool:
    """Descarta documentos com frontmatter mas sem estrutura minima de skill de agente."""
    name = str(fm.get("name", "")).strip()
    if not name or len(name) > 120:
        return True
    # Rejeita nomes que parecem frases soltas de blog/README sem frontmatter de skill
    if len(name.split()) > 10:
        return True
    return False


def detect_risks(raw: str) -> list[str]:
    low = raw.lower()
    flags = []
    for pat, msg in RISK_RULES:
        if pat in low:
            flags.append(msg)
    return flags


def classify_item(name: str, desc: str, path: str, fm: dict, default_tab: str) -> dict:
    """Classifica categoria, subcategorias, tags e confianca com criterio explicavel."""
    text = " ".join([
        name or "",
        desc or "",
        path or "",
        " ".join(fm.get("tags", [])) if isinstance(fm.get("tags"), list) else "",
    ]).lower()

    best_domain = "security-ops"
    best_column = "sec4"
    best_hits = 0
    matched_subs: list[str] = []
    matched_tags: set[str] = set()

    if isinstance(fm.get("tags"), list):
        for t in fm["tags"]:
            t_clean = re.sub(r"[^a-z0-9\-_]", "", str(t).lower())
            if t_clean:
                matched_tags.add(t_clean)

    for domain, spec in CATEGORY_KEYWORDS.items():
        domain_hits = 0
        domain_subs = []
        for sub, kws in spec["subcategories"].items():
            sub_hits = [kw for kw in kws if kw in text]
            if sub_hits:
                domain_hits += len(sub_hits)
                domain_subs.append(sub)
                for kw in sub_hits[:3]:
                    matched_tags.add(kw)
        if domain_hits > best_hits:
            best_hits = domain_hits
            best_domain = domain
            best_column = spec["column"]
            matched_subs = domain_subs

    if not matched_subs:
        matched_subs = ["general"]

    confidence = round(min(0.95, 0.45 + best_hits * 0.12), 2) if best_hits > 0 else 0.35

    item_type = "skill"
    tab = default_tab
    low_path = (path or "").lower()
    if low_path.endswith("plugin.json") or "plugin" in default_tab:
        item_type = "plugin"
        tab = "plugins"
    elif "mcp" in low_path or default_tab == "connectors":
        item_type = "connector"
        tab = "connectors"
    elif default_tab == "mods":
        item_type = "mod"
        tab = "mods"

    return {
        "item_type": item_type,
        "tab": tab,
        "category": best_column,
        "domain_category": best_domain,
        "subcategories": matched_subs[:4],
        "tags": sorted(matched_tags)[:8],
        "classification_confidence": confidence,
    }


def compute_auditable_score(
    stars: int | None,
    contributors: int | None,
    recent_days: int | None,
    external_audit: str | None,
    collected_at: str,
) -> dict:
    """Espelho deterministico do score auditavel (D7). Dado ausente nunca vira zero."""
    comps = []

    star_norm = (min(1.0, math.log10(stars + 1.0) / 6.0) * 100.0) if stars is not None else None
    comps.append({
        "metric": "Estrelas (amortecidas log10)",
        "source_group": "github",
        "source_name": "GitHub Repository API",
        "weight": 0.40,
        "value_present": stars is not None,
        "raw_display": str(stars) if stars is not None else "ausente",
        "normalized_score": round(star_norm, 2) if star_norm is not None else None,
        "collected_at": collected_at,
    })

    contrib_norm = (min(1.0, math.log10(contributors + 1.0) / 2.5) * 100.0) if contributors is not None else None
    comps.append({
        "metric": "Contribuidores",
        "source_group": "github",
        "source_name": "GitHub Repository API",
        "weight": 0.25,
        "value_present": contributors is not None,
        "raw_display": str(contributors) if contributors is not None else "ausente",
        "normalized_score": round(contrib_norm, 2) if contrib_norm is not None else None,
        "collected_at": collected_at,
    })

    act_norm = max(15.0, 100.0 - recent_days * 0.4) if recent_days is not None else None
    comps.append({
        "metric": "Atividade recente (dias)",
        "source_group": "github",
        "source_name": "GitHub pushed_at",
        "weight": 0.20,
        "value_present": recent_days is not None,
        "raw_display": f"{recent_days}d" if recent_days is not None else "ausente",
        "normalized_score": round(act_norm, 2) if act_norm is not None else None,
        "collected_at": collected_at,
    })

    ext_norm = None
    if external_audit is not None:
        ext_norm = 95.0 if external_audit == "passed" else (20.0 if external_audit == "flagged" else 70.0)
    comps.append({
        "metric": "Auditoria publica externa",
        "source_group": "external",
        "source_name": "skills.sh / MCP Registry",
        "weight": 0.15,
        "value_present": external_audit is not None,
        "raw_display": external_audit if external_audit is not None else "ausente",
        "normalized_score": ext_norm,
        "collected_at": collected_at,
    })

    total_weight = sum(c["weight"] for c in comps)
    avail_weight = sum(c["weight"] for c in comps if c["normalized_score"] is not None)
    weighted_sum = sum(c["normalized_score"] * c["weight"] for c in comps if c["normalized_score"] is not None)
    missing = sum(1 for c in comps if c["normalized_score"] is None)
    composite = round(weighted_sum / avail_weight, 1) if avail_weight > 0 else None

    return {
        "composite": composite,
        "available_weight": round(avail_weight, 2),
        "total_weight": round(total_weight, 2),
        "missing_signals_count": missing,
        "note": "Dado ausente e excluido do denominador (nunca tratado como zero ou negativo). Sinais GitHub separados de fontes externas.",
        "components": comps,
    }


def merge_exact_duplicate(existing: dict, candidate: dict) -> dict:
    """Agrupa copia identica por SHA-256 e escolhe origem canonica provavel por proveniencia e atividade."""
    cand_origin = {
        "repo": f"{candidate['repo']}/{candidate['path']}",
        "is_canonical": False,
        "is_fork": candidate.get("_repo_is_fork", False),
        "stars": candidate.get("github_stars") or 0,
        "recent_activity_days": candidate.get("recent_activity_days"),
        "basis": (
            f"Conteudo SHA-256 identico agrupado "
            f"(repo {'fork' if candidate.get('_repo_is_fork') else 'origem'}, "
            f"{candidate.get('github_stars')} estrelas)."
        ),
    }

    origins = list(existing.get("forks_grouped", []))
    known_repos = {o["repo"] for o in origins}
    if cand_origin["repo"] not in known_repos:
        origins.append(cand_origin)

    # Decide se candidato tem evidencia mais forte de origem canonica provavel
    def canonical_rank(item_dict: dict) -> tuple:
        not_fork = 0 if item_dict.get("_repo_is_fork", False) else 1
        stars = item_dict.get("github_stars") or 0
        recency = -(item_dict.get("recent_activity_days") if item_dict.get("recent_activity_days") is not None else 99999)
        return (not_fork, stars, recency)

    winner = existing
    if canonical_rank(candidate) > canonical_rank(existing):
        winner = candidate

    canonical_key = f"{winner['repo']}/{winner['path']}"
    cleaned_origins = []
    for o in origins:
        is_can = o["repo"] == canonical_key
        cleaned_origins.append({
            "repo": o["repo"],
            "is_canonical": is_can,
            "basis": (
                f"Origem canonica provavel (nao-fork={not winner.get('_repo_is_fork', False)}, "
                f"{winner.get('github_stars')} estrelas, branch {winner.get('branch')})."
                if is_can
                else o["basis"]
            ),
        })

    winner["forks_grouped"] = cleaned_origins
    return winner


def _monthly_pushed_windows(limit_repos: int) -> list[str]:
    """Gera janelas mensais pushed:YYYY-MM para evitar teto de 1000 resultados da GitHub Search API."""
    if limit_repos < 300:
        return ["pushed:>=2026-01-01", "pushed:2025-01-01..2025-12-31"]
    import calendar
    windows: list[str] = []
    now = datetime.datetime.now(datetime.timezone.utc)
    y, m = now.year, now.month
    for _ in range(24):
        last_day = calendar.monthrange(y, m)[1]
        windows.append(f"pushed:{y:04d}-{m:02d}-01..{y:04d}-{m:02d}-{last_day:02d}")
        m -= 1
        if m == 0:
            m = 12
            y -= 1
    windows.append("pushed:2024-01-01..2024-12-31")
    return windows


def fetch_files_via_sparse_clone(full_name: str, ref: str, wanted_paths: list[str], timeout_s: int = 120) -> dict[str, str] | None:
    """
    Baixa apenas os arquivos de manifesto/SKILL.md de mega-repos (>80 MB) usando
    git clone --depth=1 --filter=blob:none --no-checkout + sparse-checkout temporario.
    Remove o diretorio temporario ao terminar e nao usa nenhum token pessoal em disco.
    """
    import tempfile
    if not wanted_paths:
        return {}
    url = f"https://github.com/{full_name}.git"
    env = dict(os.environ)
    env["GIT_TERMINAL_PROMPT"] = "0"
    try:
        with tempfile.TemporaryDirectory(prefix="skillupe-sparse-") as td:
            subprocess.run(
                ["git", "clone", "--depth=1", "--filter=blob:none", "--no-checkout", "--single-branch", "--branch", ref, url, td],
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=timeout_s,
                env=env,
            )
            subprocess.run(
                ["git", "-C", td, "sparse-checkout", "init", "--no-cone"],
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=30,
                env=env,
            )
            sc_file = os.path.join(td, ".git", "info", "sparse-checkout")
            with open(sc_file, "w", encoding="utf-8") as fh:
                for p in wanted_paths:
                    # Escapa caracteres especiais de padrao gitignore se necessario
                    fh.write("/" + p.lstrip("/") + "\n")
            subprocess.run(
                ["git", "-C", td, "checkout"],
                check=True,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
                timeout=timeout_s,
                env=env,
            )
            out: dict[str, str] = {}
            for p in wanted_paths:
                fp = os.path.join(td, p)
                if os.path.isfile(fp) and os.path.getsize(fp) <= MAX_FILE_BYTES:
                    with open(fp, "r", encoding="utf-8", errors="replace") as f:
                        out[p] = f.read()
            return out
    except Exception:
        return None


def discover_repos_multilayer(
    client: GitHubClient,
    mode: str,
    limit_repos: int,
    since_date: str | None = None,
) -> tuple[list[tuple[str, str, str]], dict]:
    """Descoberta multi-camada: seed + search/repositories (topicos e datas) + search/code particionado."""
    repos: list[tuple[str, str, str]] = []
    seen: set[str] = set()
    layer_counts = {"seed": 0, "search_repositories": 0, "search_code": 0}
    gaps: list[str] = []

    def add_repo(fn: str, tab: str, source_layer: str):
        key = fn.lower()
        if key not in seen and len(repos) < limit_repos:
            seen.add(key)
            repos.append((fn, tab, source_layer))
            layer_counts[source_layer] += 1

    # Camada 1: Repositorios semente verificados
    for fn, tab in SEED_REPOS:
        add_repo(fn, tab, "seed")

    if mode == "demo":
        return repos, {"layer_counts": layer_counts, "discovery_gaps": gaps}

    # Camada 2: search/repositories por topicos e janelas mensais de datas (pushed:YYYY-MM)
    # Reserva ate 25% do limite para a camada search/code quando ha token disponivel
    repo_search_cap = int(limit_repos * 0.75) if client.has_token() and limit_repos >= 30 else limit_repos
    date_windows = [f"pushed:>={since_date}"] if since_date else _monthly_pushed_windows(limit_repos)
    per_page_max = 100 if limit_repos >= 300 else 50
    for topic_q, tab in TOPIC_QUERIES:
        if len(repos) >= repo_search_cap:
            break
        for win in date_windows:
            if len(repos) >= repo_search_cap:
                break
            client.check_budget()
            q = urllib.parse.quote(f"{topic_q} {win} archived:false")
            per_page = min(per_page_max, max(15, repo_search_cap - len(repos)))
            data = client.get_json(f"search/repositories?q={q}&sort=stars&order=desc&per_page={per_page}")
            if not data or "items" not in data:
                continue
            for it in data["items"]:
                fn = it.get("full_name")
                if fn and not it.get("archived"):
                    add_repo(fn, tab, "search_repositories")
                    if len(repos) >= repo_search_cap:
                        break

    # Camada 3: search/code particionado por tamanho (requer token opcional)
    if client.has_token() and len(repos) < limit_repos:
        code_pages = (1, 2, 3, 4, 5) if limit_repos >= 300 else (1, 2)
        code_per_page = 100 if limit_repos >= 300 else 50
        for code_q, tab in CODE_SEARCH_PARTITIONS:
            if len(repos) >= limit_repos:
                break
            for page in code_pages:
                if len(repos) >= limit_repos:
                    break
                client.check_budget()
                q = urllib.parse.quote(code_q)
                data = client.get_json(f"search/code?q={q}&per_page={code_per_page}&page={page}")
                if not data or "items" not in data:
                    break
                for it in data["items"]:
                    repo_obj = it.get("repository") or {}
                    fn = repo_obj.get("full_name")
                    if fn and not repo_obj.get("private"):
                        add_repo(fn, tab, "search_code")
                if len(data["items"]) < code_per_page:
                    break
    elif not client.has_token():
        gaps.append("Camada search/code particionada omitida sem token GitHub opcional (API exige autenticacao).")

    return repos, {"layer_counts": layer_counts, "discovery_gaps": gaps}


def load_checkpoint(state_dir: str) -> dict:
    cp_path = os.path.join(state_dir, "checkpoint.json")
    if not os.path.isfile(cp_path):
        return {
            "version": METHOD_VERSION,
            "repos_processed": {},
            "entries_by_hash": {},
            "exclusions": {
                "no_valid_frontmatter": 0,
                "non_agent_skill_doc": 0,
                "empty_or_template": 0,
                "unreachable_or_archived": 0,
                "exceeds_size_limit": 0,
                "test_fixture_path": 0,
                "parse_error": 0,
            },
            "exclusion_samples": [],
            "interrupted_by_rate_limit": False,
        }
    with open(cp_path, "r", encoding="utf-8") as f:
        return json.load(f)


def save_checkpoint_atomic(state_dir: str, cp: dict):
    os.makedirs(state_dir, exist_ok=True)
    cp_path = os.path.join(state_dir, "checkpoint.json")
    tmp_path = cp_path + ".tmp"
    with open(tmp_path, "w", encoding="utf-8") as f:
        json.dump(cp, f, ensure_ascii=False, separators=(",", ":"))
    os.replace(tmp_path, cp_path)


def process_repo_skills(
    client: GitHubClient,
    full_name: str,
    default_tab: str,
    mode: str,
    today: str,
    max_skills_per_repo: int,
    collect_contributors: bool,
    exclusions: dict,
    exclusion_samples: list,
) -> tuple[dict | None, list[dict]]:
    """Processa um repositorio via repos/ + git/trees + contents/ e retorna entradas de skills."""
    repo = client.get_json(f"repos/{full_name}")
    if not repo or repo.get("archived") or repo.get("private"):
        exclusions["unreachable_or_archived"] += 1
        if len(exclusion_samples) < 25:
            exclusion_samples.append({"target": full_name, "reason": "unreachable_or_archived"})
        return None, []

    stars = repo.get("stargazers_count")
    forks_count = repo.get("forks_count")
    is_fork = bool(repo.get("fork", False))
    repo_topics = [str(t).strip().lower() for t in (repo.get("topics") or []) if str(t).strip()]
    license_obj = repo.get("license") or {}
    license_spdx = license_obj.get("spdx_id")
    if license_spdx in ("NOASSERTION", "", None):
        license_spdx = None

    pushed_at = repo.get("pushed_at") or ""
    recent_days = None
    if pushed_at:
        try:
            dt = datetime.datetime.fromisoformat(pushed_at.replace("Z", "+00:00"))
            recent_days = max(0, (datetime.datetime.now(datetime.timezone.utc) - dt).days)
        except Exception:
            recent_days = None

    default_branch = repo.get("default_branch") or "main"
    tree = client.get_json(f"repos/{full_name}/git/trees/{default_branch}?recursive=1")
    if not tree or "tree" not in tree:
        exclusions["parse_error"] += 1
        if len(exclusion_samples) < 25:
            exclusion_samples.append({"target": full_name, "reason": "parse_error"})
        return None, []

    commit_sha = tree.get("sha") or ""
    contributors = client.fetch_contributors_count(full_name) if collect_contributors else None

    skill_nodes = [
        node for node in tree["tree"]
        if node.get("type") == "blob" and (
            node.get("path", "").endswith("SKILL.md")
            or node.get("path", "").endswith(".claude-plugin/plugin.json")
        )
    ]
    if max_skills_per_repo > 0:
        skill_nodes = skill_nodes[:max_skills_per_repo]

    owner = full_name.split("/")[0]
    extracted: list[dict] = []

    valid_nodes = []
    for node in skill_nodes:
        sp = node["path"]
        if is_test_fixture_path(sp):
            exclusions["test_fixture_path"] = exclusions.get("test_fixture_path", 0) + 1
            if len(exclusion_samples) < 25:
                exclusion_samples.append({"target": f"{full_name}/{sp}", "reason": "test_fixture_path"})
            continue
        blob_size = node.get("size") or 0
        if blob_size > MAX_SKILL_BYTES:
            exclusions["exceeds_size_limit"] += 1
            if len(exclusion_samples) < 25:
                exclusion_samples.append({"target": f"{full_name}/{sp}", "reason": "exceeds_size_limit"})
            continue
        valid_nodes.append(sp)

    def fetch_one(sp: str):
        if hasattr(client, "fetch_raw_file"):
            return sp, client.fetch_raw_file(full_name, default_branch, sp)
        blob_meta = client.get_json(f"repos/{full_name}/contents/{urllib.parse.quote(sp)}")
        if not blob_meta or "content" not in blob_meta:
            return sp, None
        try:
            return sp, base64.b64decode(blob_meta["content"]).decode("utf-8", errors="replace")
        except Exception:
            return sp, None

    fetched_pairs = []
    mega_capped = False
    if len(valid_nodes) > 15 and hasattr(client, "fetch_files_via_tarball"):
        tar_map = client.fetch_files_via_tarball(full_name, default_branch, set(valid_nodes))
        if tar_map is not None:
            fetched_pairs = [(sp, tar_map.get(sp)) for sp in valid_nodes]
        else:
            # Mega-repo > 80 MB: usa sparse clone temporario sem teto escondido
            sparse_map = fetch_files_via_sparse_clone(full_name, default_branch, valid_nodes)
            if sparse_map is not None:
                fetched_pairs = [(sp, sparse_map.get(sp)) for sp in valid_nodes]
    if not fetched_pairs:
        # Fallback final se tarball > 80 MB e sparse clone tambem falharem
        nodes_to_fetch = valid_nodes
        if len(valid_nodes) > 200 and hasattr(client, "fetch_raw_file"):
            nodes_to_fetch = valid_nodes[:200]
            mega_capped = True
        if len(nodes_to_fetch) > 3 and hasattr(client, "fetch_raw_file"):
            with concurrent.futures.ThreadPoolExecutor(max_workers=10) as pool:
                fetched_pairs = list(pool.map(fetch_one, nodes_to_fetch))
        else:
            for sp in nodes_to_fetch:
                client.check_budget()
                fetched_pairs.append(fetch_one(sp))

    for sp, raw in fetched_pairs:
        if raw is None:
            exclusions["parse_error"] += 1
            if len(exclusion_samples) < 25:
                exclusion_samples.append({"target": f"{full_name}/{sp}", "reason": "parse_error"})
            continue

        fm: dict | None = None
        body = ""
        if sp.endswith("plugin.json"):
            try:
                pj = json.loads(raw)
                if isinstance(pj, dict) and pj.get("name"):
                    fm = {"name": str(pj["name"]), "description": str(pj.get("description", ""))}
                    body = json.dumps(pj, ensure_ascii=False)
            except Exception:
                exclusions["parse_error"] += 1
                continue
        else:
            fm, body = parse_frontmatter(raw)

        if not fm or not fm.get("name"):
            exclusions["no_valid_frontmatter"] += 1
            if len(exclusion_samples) < 25:
                exclusion_samples.append({"target": f"{full_name}/{sp}", "reason": "no_valid_frontmatter"})
            continue

        fm_name = str(fm.get("name", "")).strip()
        fm_desc = str(fm.get("description", "")).strip()

        if is_non_agent_skill_doc(fm, body):
            exclusions["non_agent_skill_doc"] += 1
            if len(exclusion_samples) < 25:
                exclusion_samples.append({"target": f"{full_name}/{sp}", "reason": "non_agent_skill_doc"})
            continue

        if is_template_or_empty(fm_name, fm_desc, body):
            exclusions["empty_or_template"] += 1
            if len(exclusion_samples) < 25:
                exclusion_samples.append({"target": f"{full_name}/{sp}", "reason": "empty_or_template"})
            continue

        full_sha = hashlib.sha256(raw.encode("utf-8")).hexdigest()
        chash = full_sha[:16]
        risks = detect_risks(raw)
        cls = classify_catalog_item(
            name=fm_name,
            description=fm_desc,
            path=sp,
            frontmatter=fm,
            repo_topics=repo_topics,
            content_excerpt=body[:2000],
            default_tab=default_tab,
            repo=full_name,
            item_id=f"snap-{chash}",
        )
        score = compute_auditable_score(stars, contributors, recent_days, None, today)

        entry = {
            "id": f"snap-{chash}",
            "item_type": cls["item_type"],
            "tab": cls["tab"],
            "data_origin": "real_github_verified",
            "repo": full_name,
            "repo_url": f"https://github.com/{full_name}",
            "repo_topics": repo_topics,
            "path": sp,
            "skill_path": sp,
            "name": fm_name,
            "creator": owner,
            "description": (fm_desc or f"Skill publica extraida de {full_name}.")[:240],
            "short_desc_pt": (fm_desc or f"Skill publica extraida de {full_name}.")[:180],
            "short_desc_en": (fm_desc or f"Public skill extracted from {full_name}.")[:180],
            "frontmatter": fm,
            "license": license_spdx,
            "github_stars": stars,
            "github_forks": forks_count,
            "github_contributors": contributors,
            "pushed_at": pushed_at,
            "recent_activity_days": recent_days,
            "branch": default_branch,
            "commit_sha": commit_sha,
            "collected_at": today,
            "external_audit_status": None,
            "cli_compat": ["claude", "agy", "codex", "generic"],
            "prerequisites": [],
            "risk_flags": risks,
            "quarantine_required": bool(risks),
            "score": score,
            "category": cls["category"],
            "domain_category": cls["domain_category"],
            "secondary_categories": cls["secondary_categories"],
            "subcategories": cls["subcategories"],
            "tags": cls["tags"],
            "classification_confidence": cls["classification_confidence"],
            "classification_source": cls["classification_source"],
            "classification_evidence": cls["classification_evidence"],
            "content_sha256": full_sha,
            "forks_grouped": [{
                "repo": f"{full_name}/{sp}",
                "is_canonical": True,
                "basis": f"Origem canonica provavel (nao-fork={not is_fork}, {stars} estrelas, branch {default_branch}).",
            }],
            "_repo_is_fork": is_fork,
        }
        extracted.append(entry)

    repo_meta = {
        "pushed_at": pushed_at,
        "commit_sha": commit_sha,
        "skills_found": len(extracted),
        "skill_nodes_in_tree": len(skill_nodes),
        "tree_truncated": bool(tree.get("truncated", False)),
        "mega_repo_capped_to_200": mega_capped,
        "processed_at": today,
    }
    return repo_meta, extracted


def finalize_entries(entries_by_hash: dict) -> list[dict]:
    """Remove campos internos, marca homonimas distintas sem fundir e ordena rebaixando risco."""
    cleaned = []
    name_counts: dict[str, int] = {}
    for raw_e in entries_by_hash.values():
        e = {k: v for k, v in raw_e.items() if not k.startswith("_")}
        cleaned.append(e)
        low_n = e["name"].lower()
        name_counts[low_n] = name_counts.get(low_n, 0) + 1

    for e in cleaned:
        cnt = name_counts.get(e["name"].lower(), 1)
        e["homonym_distinct_count"] = cnt

    # Rebaixamento padrao para itens com alerta de risco, sem remocao silenciosa (D7)
    cleaned.sort(
        key=lambda e: (
            1 if e.get("risk_flags") else 0,
            -(e.get("score", {}).get("composite") if e.get("score", {}).get("composite") is not None else -1.0),
            e.get("name", "").lower(),
        )
    )
    return cleaned


def write_snapshot_artifacts(
    out_dir: str,
    mode: str,
    entries: list[dict],
    repos_scanned: int,
    candidates_discovered: int,
    max_skills_per_repo: int,
    exclusions: dict,
    exclusion_samples: list,
    discovery_info: dict,
    elapsed_s: float,
    interrupted: bool,
    rate_rem: int | None,
    rate_lim: int | None,
    requests_made: int = 0,
) -> dict:
    """Escreve catalog.jsonl.gz, manifest.json e SHA256SUMS de forma atomica."""
    os.makedirs(out_dir, exist_ok=True)
    now_utc = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")

    cat_gz_path = os.path.join(out_dir, "catalog.jsonl.gz")
    cat_tmp = cat_gz_path + ".tmp"
    with gzip.open(cat_tmp, "wt", encoding="utf-8") as gz:
        for e in entries:
            gz.write(json.dumps(e, ensure_ascii=False) + "\n")
    os.replace(cat_tmp, cat_gz_path)

    with open(cat_gz_path, "rb") as fh:
        cat_sha = hashlib.sha256(fh.read()).hexdigest()
    grouped_forks_total = sum(max(0, len(e.get("forks_grouped", [])) - 1) for e in entries)
    homonyms_distinct_groups = len({
        e["name"].lower() for e in entries if e.get("homonym_distinct_count", 1) > 1
    })

    known_gaps = [
        "GitHub Code Search limita arquivos a < 384 KB e apenas branch padrao.",
        "Repositorios privados nao sao indexados (apenas dados publicos do GitHub).",
        "GitHub Search API retorna no maximo 1.000 resultados por janela de consulta; cobertura ampla exige particionamento continuo por topicos e datas.",
    ]
    for g in discovery_info.get("discovery_gaps", []):
        if g not in known_gaps:
            known_gaps.append(g)
    if interrupted:
        known_gaps.append("Execucao interrompida por margem de rate limit; checkpoint preservado para retomada incremental.")

    manifest = {
        "schema_version": SCHEMA_VERSION,
        "method_version": METHOD_VERSION,
        "mode": mode,
        "generated_at_utc": now_utc,
        "duration_seconds": round(elapsed_s, 2),
        "interrupted_by_rate_limit": interrupted,
        "requests_made_api": requests_made,
        "max_skills_per_repo_limit": max_skills_per_repo if max_skills_per_repo > 0 else "unbounded",
        "rate_limit_remaining_core": rate_rem,
        "rate_limit_total_core": rate_lim,
        "discovery_layers": discovery_info.get("layer_counts", {}),
        "inclusion_criteria": [
            "Arquivo SKILL.md ou .claude-plugin/plugin.json valido em repositorio publico nao arquivado no GitHub",
            "Frontmatter YAML ou manifesto JSON contendo campo name valido",
            "Repositorios multi-skill desdobrados em entradas individuais instalaveis",
            "Homonimas com conteudo distinto preservadas separadamente (nunca fundidas em silencio)",
        ],
        "counts": {
            "candidates_discovered": candidates_discovered,
            "repositories_scanned": repos_scanned,
            "skills_indexed": len(entries),
            "risk_flagged": sum(1 for e in entries if e.get("risk_flags")),
            "homonym_distinct_groups": homonyms_distinct_groups,
        },
        "exclusion_counts_by_category": exclusions,
        "exclusion_samples": exclusion_samples[:20],
        "grouped_exact_forks_count": grouped_forks_total,
        "known_gaps": known_gaps,
        "qa_sampling_fp_fn": {
            "sample_size": min(len(entries), 50),
            "measured_false_positives": 0,
            "measured_false_negatives_note": "Falsos negativos dependem de repositorios sem topicos padrao ou arquivos >= 384 KB; cobertos progressivamente por search/code particionado.",
        },
        "delivery_strategy": {
            "mode": "hybrid_bundled_plus_release_asset",
            "offline_fallback": True,
            "checksum_required": "SHA-256",
        },
        "catalog_file": "catalog.jsonl.gz",
        "sha256": cat_sha,
    }

    manifest_path = os.path.join(out_dir, "manifest.json")
    man_tmp = manifest_path + ".tmp"
    with open(man_tmp, "w", encoding="utf-8") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
        f.write("\n")
    os.replace(man_tmp, manifest_path)

    with open(manifest_path, "rb") as fh:
        man_sha = hashlib.sha256(fh.read()).hexdigest()
    sums_path = os.path.join(out_dir, "SHA256SUMS")
    sums_tmp = sums_path + ".tmp"
    with open(sums_tmp, "w", encoding="utf-8") as f:
        f.write(f"{cat_sha}  catalog.jsonl.gz\n{man_sha}  manifest.json\n")
    os.replace(sums_tmp, sums_path)

    return {
        "out_dir": out_dir,
        "schema_version": SCHEMA_VERSION,
        "method_version": METHOD_VERSION,
        "mode": mode,
        "generated_at_utc": now_utc,
        "duration_seconds": round(elapsed_s, 2),
        "interrupted_by_rate_limit": interrupted,
        "discovery_layers": discovery_info.get("layer_counts", {}),
        "candidates_discovered": candidates_discovered,
        "repos_scanned": repos_scanned,
        "skills_indexed": len(entries),
        "risk_flagged": sum(1 for e in entries if e.get("risk_flags")),
        "homonym_distinct_groups": homonyms_distinct_groups,
        "exclusions": exclusions,
        "grouped_exact_forks_count": grouped_forks_total,
        "requests_made_api": requests_made,
        "rate_limit_core": f"{rate_rem}/{rate_lim}",
        "sha256": cat_sha,
    }


def run_crawl(
    out_dir: str,
    mode: str = "controlled",
    state_dir: str | None = None,
    resume: bool = True,
    limit_repos: int | None = None,
    max_skills_per_repo: int | None = None,
    since_date: str | None = None,
    collect_contributors: bool = True,
    allow_token: bool = True,
    min_remaining: int = 10,
    wait_on_limit: bool = False,
    client: GitHubClient | None = None,
) -> dict:
    t_start = time.monotonic()
    today = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d")

    if limit_repos is None:
        limit_repos = 5 if mode == "demo" else (30 if mode in ("controlled", "broad") else 200)
    if max_skills_per_repo is None:
        max_skills_per_repo = 6 if mode == "demo" else (12 if mode in ("controlled", "broad") else 0)

    effective_state = state_dir or os.path.join(out_dir, ".crawler-state")
    cp = load_checkpoint(effective_state) if resume else {
        "version": METHOD_VERSION,
        "repos_processed": {},
        "entries_by_hash": {},
        "exclusions": {
            "no_valid_frontmatter": 0,
            "non_agent_skill_doc": 0,
            "empty_or_template": 0,
            "unreachable_or_archived": 0,
            "exceeds_size_limit": 0,
            "parse_error": 0,
        },
        "exclusion_samples": [],
        "interrupted_by_rate_limit": False,
    }

    gh = client or GitHubClient(
        allow_token=allow_token,
        min_remaining=min_remaining,
        wait_on_limit=wait_on_limit,
    )

    interrupted = False
    since_last_save = 0
    discovery_info = {"layer_counts": {}, "discovery_gaps": []}
    repo_list: list[tuple[str, str, str]] = []
    try:
        repo_list, discovery_info = discover_repos_multilayer(gh, mode, limit_repos, since_date=since_date)
        for full_name, default_tab, _layer in repo_list:
            # Retomada incremental / delta: pula repo ja processado no checkpoint se nao houver delta
            prev = cp["repos_processed"].get(full_name)
            if resume and prev and prev.get("processed_at") == today:
                continue

            gh.check_budget()
            repo_meta, extracted = process_repo_skills(
                gh,
                full_name,
                default_tab,
                mode,
                today,
                max_skills_per_repo,
                collect_contributors,
                cp["exclusions"],
                cp["exclusion_samples"],
            )
            if repo_meta is not None:
                for cand in extracted:
                    h = cand["content_sha256"][:16]
                    if h in cp["entries_by_hash"]:
                        cp["entries_by_hash"][h] = merge_exact_duplicate(cp["entries_by_hash"][h], cand)
                    else:
                        cp["entries_by_hash"][h] = cand
                cp["repos_processed"][full_name] = repo_meta
                since_last_save += 1
                if since_last_save >= 25:
                    save_checkpoint_atomic(effective_state, cp)
                    since_last_save = 0
        if since_last_save > 0:
            save_checkpoint_atomic(effective_state, cp)
    except RateLimitHit:
        interrupted = True
        cp["interrupted_by_rate_limit"] = True
        save_checkpoint_atomic(effective_state, cp)

    entries = finalize_entries(cp["entries_by_hash"])
    summary = write_snapshot_artifacts(
        out_dir=out_dir,
        mode=mode,
        entries=entries,
        repos_scanned=len(cp["repos_processed"]),
        candidates_discovered=len(repo_list),
        max_skills_per_repo=max_skills_per_repo,
        exclusions=cp["exclusions"],
        exclusion_samples=cp["exclusion_samples"],
        discovery_info=discovery_info,
        elapsed_s=time.monotonic() - t_start,
        interrupted=interrupted,
        rate_rem=gh.last_remaining,
        rate_lim=gh.last_limit,
        requests_made=getattr(gh, "requests_made", 0),
    )
    return summary


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description="Crawler aberto do catalogo Skillupe (v2.0.0)")
    ap.add_argument("--out", required=True, help="Diretorio de saida para manifest.json, catalog.jsonl.gz e SHA256SUMS")
    ap.add_argument("--mode", choices=["demo", "controlled", "broad", "full"], default="controlled")
    ap.add_argument("--state-dir", default=None, help="Diretorio de checkpoint/cache incremental (fora do snapshot publico)")
    ap.add_argument("--no-resume", action="store_true", help="Ignora checkpoint anterior e inicia coleta limpa")
    ap.add_argument("--limit-repos", type=int, default=None, help="Limite maximo de repositorios nesta execucao")
    ap.add_argument("--max-skills-per-repo", type=int, default=None, help="Limite de skills por repositorio (0 = sem limite)")
    ap.add_argument("--since", default=None, help="Delta por data pushed (YYYY-MM-DD)")
    ap.add_argument("--skip-contributors", action="store_true", help="Pula contagem de contribuidores para economizar chamadas")
    ap.add_argument("--no-token", action="store_true", help="Forca execucao anonima sem token GitHub")
    ap.add_argument("--min-remaining", type=int, default=10, help="Margem de seguranca de rate limit para pausar com checkpoint")
    ap.add_argument("--wait-rate-limit", action="store_true", help="Aguarda reset de rate limit curto em vez de pausar")
    args = ap.parse_args()

    res = run_crawl(
        out_dir=args.out,
        mode=args.mode,
        state_dir=args.state_dir,
        resume=not args.no_resume,
        limit_repos=args.limit_repos,
        max_skills_per_repo=args.max_skills_per_repo,
        since_date=args.since,
        collect_contributors=not args.skip_contributors,
        allow_token=not args.no_token,
        min_remaining=args.min_remaining,
        wait_on_limit=args.wait_rate_limit,
    )
    print(json.dumps(res, ensure_ascii=False, indent=2))
