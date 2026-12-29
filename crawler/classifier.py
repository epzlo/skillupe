#!/usr/bin/env python3
"""
Classificador deterministico e auditavel do catalogo Skillupe (v2.0.0).
- Le taxonomia publica em crawler/taxonomy.json
- Aplica overrides manuais publicos em crawler/manual_overrides.json com precedencia
- Trata termos genericos (agent, skill, workflow, claude, codex, ai, etc.) como stop-words
- Nunca inventa categoria: itens sem evidencia especifica suficiente vao para 'uncategorized'
- Filtra caminhos explicitos de fixtures de teste (tests/fixtures/, etc.) sem apagar skills de testes
"""
import json
import os
import re
import unicodedata

_BASE_DIR = os.path.dirname(os.path.abspath(__file__))
_TAXONOMY_CACHE = None
_OVERRIDES_CACHE = None
_COMPILED_PATTERNS = None


def _strip_accents(text: str) -> str:
    nfkd = unicodedata.normalize("NFKD", text or "")
    return "".join(ch for ch in nfkd if not unicodedata.combining(ch))


def load_taxonomy(path: str | None = None) -> dict:
    global _TAXONOMY_CACHE
    if path is None and _TAXONOMY_CACHE is not None:
        return _TAXONOMY_CACHE
    p = path or os.path.join(_BASE_DIR, "taxonomy.json")
    with open(p, "r", encoding="utf-8") as f:
        data = json.load(f)
    if path is None:
        _TAXONOMY_CACHE = data
    return data


def load_manual_overrides(path: str | None = None) -> list[dict]:
    global _OVERRIDES_CACHE
    if path is None and _OVERRIDES_CACHE is not None:
        return _OVERRIDES_CACHE
    p = path or os.path.join(_BASE_DIR, "manual_overrides.json")
    if not os.path.isfile(p):
        return []
    with open(p, "r", encoding="utf-8") as f:
        data = json.load(f)
    items = data.get("overrides", [])
    if path is None:
        _OVERRIDES_CACHE = items
    return items


def _get_compiled_patterns(taxonomy: dict) -> dict:
    global _COMPILED_PATTERNS
    if _COMPILED_PATTERNS is not None:
        return _COMPILED_PATTERNS
    compiled = {}
    for cat_id, spec in taxonomy["categories"].items():
        cat_subs = {}
        for sub_id, kws in spec["subcategories"].items():
            pats = []
            for kw in kws:
                norm_kw = _strip_accents(kw.lower().strip())
                # Word boundary robusto para evitar falso positivo de substring (ex: 'ci' em 'social')
                escaped = re.escape(norm_kw)
                rx = re.compile(rf"(?<![a-z0-9]){escaped}(?![a-z0-9])")
                pats.append((norm_kw, rx))
            cat_subs[sub_id] = pats
        compiled[cat_id] = cat_subs
    _COMPILED_PATTERNS = compiled
    return compiled


def is_test_fixture_path(path: str, taxonomy: dict | None = None) -> bool:
    """Regra explicita e auditavel para descartar fixtures de teste sem apagar skills legitimas de testes."""
    tax = taxonomy or load_taxonomy()
    norm_path = "/" + (path or "").replace("\\", "/").strip("/").lower() + "/"
    for pat in tax.get("fixture_path_patterns", []):
        p_norm = "/" + pat.strip("/").lower() + "/"
        if p_norm in norm_path:
            return True
    return False


def detect_item_type(path: str, default_tab: str) -> tuple[str, str]:
    low_path = (path or "").lower()
    if low_path.endswith("plugin.json") or default_tab == "plugins":
        return "plugin", "plugins"
    if "mcp" in os.path.basename(low_path) or default_tab == "connectors":
        return "connector", "connectors"
    if default_tab == "mods":
        return "mod", "mods"
    return "skill", "skills"


def _find_override(entry_meta: dict, overrides: list[dict]) -> dict | None:
    repo = (entry_meta.get("repo") or "").lower()
    name = (entry_meta.get("name") or "").lower()
    path = (entry_meta.get("path") or "").lower()
    eid = (entry_meta.get("id") or "").lower()

    for ov in overrides:
        m = ov.get("match") or {}
        if not m:
            continue
        ok = True
        if "id" in m and m["id"].lower() != eid:
            ok = False
        if "repo" in m and m["repo"].lower() != repo:
            ok = False
        if "name" in m and m["name"].lower() != name:
            ok = False
        if "path" in m and m["path"].lower() != path:
            ok = False
        if ok:
            return ov
    return None


def classify_catalog_item(
    name: str,
    description: str,
    path: str,
    frontmatter: dict | None = None,
    repo_topics: list[str] | None = None,
    content_excerpt: str = "",
    default_tab: str = "skills",
    repo: str = "",
    item_id: str = "",
    taxonomy: dict | None = None,
    overrides: list[dict] | None = None,
) -> dict:
    """Classifica item de forma deterministica, explicavel e reproduzivel."""
    tax = taxonomy or load_taxonomy()
    ovs = overrides if overrides is not None else load_manual_overrides()
    stopwords = {s.lower() for s in tax.get("stopwords", [])}
    item_type, tab = detect_item_type(path, default_tab)

    # 1. Precedencia de correcao manual publica
    ov = _find_override({"repo": repo, "name": name, "path": path, "id": item_id}, ovs)
    if ov:
        dom = ov["domain_category"]
        cat_spec = tax["categories"].get(dom, {})
        return {
            "item_type": ov.get("item_type", item_type),
            "tab": tab,
            "category": cat_spec.get("builder_column", "sec4"),
            "domain_category": dom,
            "secondary_categories": ov.get("secondary_categories", []),
            "subcategories": ov.get("subcategories", ["general"]),
            "tags": ov.get("tags", []),
            "classification_confidence": 1.0,
            "classification_source": "manual_override",
            "classification_evidence": [f"Override manual: {ov.get('reason', 'sem motivo informado')}"],
        }

    fm = frontmatter or {}
    # Prepara campos normalizados sem acentos
    norm_name = _strip_accents((name or "").lower())
    # Remove segmentos genericos do caminho (inclui cli-tool/ e pastas de monorepo)
    path_parts = [
        seg for seg in re.split(r"[/\\]", (path or "").lower())
        if seg and seg not in (
            "skill.md", "plugin.json", ".claude-plugin", "skills", "plugins",
            "src", "components", "cli-tool", "cli-tools", "templates", "packages", "apps", "tools"
        )
    ]
    norm_path = _strip_accents(" ".join(path_parts))
    fm_tags_list = fm.get("tags") if isinstance(fm.get("tags"), list) else []
    norm_desc = _strip_accents(" ".join([
        description or "",
        str(fm.get("description") or ""),
        " ".join(str(t) for t in fm_tags_list),
    ]).lower())
    norm_content = _strip_accents((content_excerpt or "")[:2000].lower())

    # Filtra stop-words dos repo_topics para evitar vies de colecao generica
    clean_topics = [
        _strip_accents(str(t).lower().strip())
        for t in (repo_topics or [])
        if str(t).lower().strip() and str(t).lower().strip() not in stopwords
    ]
    norm_topics = " ".join(clean_topics)

    field_texts = [
        ("name", norm_name, 3.5),
        ("path", norm_path, 2.2),
        ("description", norm_desc, 2.0),
        ("content", norm_content, 1.0),
        ("topics", norm_topics, 0.55),
    ]

    compiled = _get_compiled_patterns(tax)
    cat_scores: dict[str, float] = {}
    cat_subs: dict[str, list[tuple[str, float]]] = {}
    cat_evidence: dict[str, list[str]] = {}
    cat_tags: dict[str, set[str]] = {}

    for cat_id, subs_map in compiled.items():
        total_score = 0.0
        sub_scores: list[tuple[str, float]] = []
        ev_list: list[str] = []
        tag_set: set[str] = set()
        for sub_id, pats in subs_map.items():
            sub_pts = 0.0
            for kw, rx in pats:
                if kw in stopwords:
                    continue
                for fname, ftext, fweight in field_texts:
                    if not ftext:
                        continue
                    if rx.search(ftext):
                        # Chart de Helm/Kubernetes nao pode casar com chart/charts de data-analytics
                        if cat_id == "data-analytics" and kw in ("chart", "charts"):
                            cleaned_helm = re.sub(r"\bhelm[\s\-_]+charts?\b", " ", ftext)
                            if not rx.search(cleaned_helm):
                                continue
                        # Limita contribuicao de topics para nao sobrepor evidencia especifica da skill
                        pts = fweight
                        sub_pts += pts
                        tag_set.add(kw.replace(" ", "-"))
                        if len(ev_list) < 8:
                            ev_list.append(f"{fname}:{kw}(+{pts:.2f})")
                        break  # Conta cada keyword uma vez no campo de maior peso onde apareceu
            if sub_pts > 0:
                sub_scores.append((sub_id, round(sub_pts, 2)))
                total_score += sub_pts

        if total_score > 0:
            cat_scores[cat_id] = round(total_score, 2)
            sub_scores.sort(key=lambda x: -x[1])
            cat_subs[cat_id] = sub_scores
            cat_evidence[cat_id] = ev_list
            cat_tags[cat_id] = tag_set

    min_threshold = float(tax.get("min_score_threshold", 2.0))
    ranked = sorted(cat_scores.items(), key=lambda x: (-x[1], x[0]))

    if not ranked or ranked[0][1] < min_threshold:
        # Nao inventa categoria: vai para uncategorized visivel
        fallback_tags = [t for t in clean_topics[:4] if t not in stopwords]
        return {
            "item_type": item_type,
            "tab": tab,
            "category": "sec4",
            "domain_category": "uncategorized",
            "secondary_categories": [],
            "subcategories": ["uncategorized"],
            "tags": sorted(set(fallback_tags))[:6],
            "classification_confidence": 0.0,
            "classification_source": "deterministic_rules",
            "classification_evidence": [
                "Nenhuma evidencia especifica acima do limiar minimo; mantido em Nao categorizado."
            ],
        }

    best_cat, best_score = ranked[0]
    second_score = ranked[1][1] if len(ranked) > 1 else 0.0
    margin = (best_score - second_score) / max(best_score, 1.0)

    # Confianca calibrada combinando forca absoluta + margem sobre a 2a categoria
    strength = min(1.0, best_score / 9.0)
    confidence = round(max(0.35, min(0.98, 0.35 + 0.43 * strength + 0.20 * margin)), 2)

    sec_ratio = float(tax.get("secondary_ratio_threshold", 0.55))
    sec_min = float(tax.get("secondary_min_score", 2.5))
    secondary = [
        cid for cid, sc in ranked[1:3]
        if sc >= sec_min and sc >= best_score * sec_ratio
    ]

    chosen_subs = [s for s, _ in cat_subs[best_cat][:3]]
    tags = sorted(cat_tags[best_cat])[:8]
    builder_col = tax["categories"][best_cat].get("builder_column", "sec4")

    return {
        "item_type": item_type,
        "tab": tab,
        "category": builder_col,
        "domain_category": best_cat,
        "secondary_categories": secondary,
        "subcategories": chosen_subs,
        "tags": tags,
        "classification_confidence": confidence,
        "classification_source": "deterministic_rules",
        "classification_evidence": cat_evidence[best_cat][:6],
    }


def build_metadata_summary(item: dict) -> tuple[str, str, bool]:
    """Gera resumo factual estritamente a partir de metadados reais quando falta descricao util."""
    fm = item.get("frontmatter") or {}
    raw_desc = str(fm.get("description") or item.get("description") or "").strip()
    if len(raw_desc) >= 15 and not raw_desc.lower().startswith("skill publica extraida de"):
        return raw_desc[:180], raw_desc[:180], False

    itype = item.get("item_type") or "skill"
    repo = item.get("repo") or item.get("creator") or "repositorio publico"
    path = item.get("path") or ""
    lic = item.get("license")
    tags = item.get("tags") or []
    parts_pt = [f"{itype.capitalize()} em {repo}"]
    parts_en = [f"{itype.capitalize()} from {repo}"]
    if path and path not in ("SKILL.md", "README.md", "mcp.json"):
        parts_pt.append(f"caminho {path}")
        parts_en.append(f"path {path}")
    if tags:
        tstr = ", ".join(tags[:3])
        parts_pt.append(f"tags: {tstr}")
        parts_en.append(f"tags: {tstr}")
    if lic:
        parts_pt.append(f"licenca {lic}")
        parts_en.append(f"license {lic}")
    pt_txt = ("Resumo por metadados: " + "; ".join(parts_pt) + ".")[:180]
    en_txt = ("Metadata summary: " + "; ".join(parts_en) + ".")[:180]
    return pt_txt, en_txt, True


def infer_cli_compatibility(
    item_type: str,
    path: str,
    frontmatter: dict | None = None,
    repo_topics: list[str] | None = None,
    description: str = "",
    data_origin: str = "",
) -> dict:
    """
    Infere compatibilidade por CLI com evidencia verificavel (nunca chute).
    Regras (Etapa 5 - revisao estrita de TODOS):
      - TODOS somente quando houver:
          (a) protocolo aberto MCP comprovadamente suportado pelos 3 CLIs principais, OU
          (b) evidencia explicita de suporte aos 3 CLIs principais (claude + agy + codex)
              sem acoplamento exclusivo a um unico CLI.
      - Formato aberto SKILL.md isolado NAO garante funcionamento igual nos 3 CLIs:
          - com evidencia de 1 ou 2 CLIs -> recebe somente as badges especificas comprovadas;
          - sem evidencia de nenhum CLI especifico -> recebe GENERICO (confianca 0.62) com
            evidencia 'format:agentskills.io-SKILL.md' + 'evidence:no-explicit-cli-target'.
      - CLAUDE, AGY e CODEX exigem evidencia explicita de caminho, manifesto, topico ou metadados.
    """
    fm = frontmatter or {}
    low_path = (path or "").lower()
    topics = {str(t).lower() for t in (repo_topics or [])}
    blob = " ".join([
        low_path,
        " ".join(topics),
        (description or "").lower(),
        str(fm.get("compatibility") or "").lower(),
        str(fm.get("name") or "").lower(),
    ])

    clis: set[str] = set()
    ev: list[str] = []

    # 1. Conector MCP: protocolo aberto suportado pelos 3 CLIs principais + clientes MCP
    if item_type == "connector":
        clis.update({"claude", "agy", "codex", "generic"})
        ev.append("protocol:mcp-open-standard")
        if data_origin == "mcp_registry_verified":
            ev.append("source:registry.modelcontextprotocol.io")
            conf = 0.92
        else:
            conf = 0.86
        return {
            "cli_compat": ["claude", "agy", "codex", "generic"],
            "compat_badges": ["TODOS"],
            "compat_evidence": ev,
            "compat_confidence": conf,
        }

    # 2. Plugin com manifesto especifico do Claude Code (.claude-plugin/plugin.json)
    if item_type == "plugin" or low_path.endswith(".claude-plugin/plugin.json") or ".claude-plugin/" in low_path:
        clis.add("claude")
        ev.append("manifest:.claude-plugin/plugin.json")
        if "antigravity" in blob or "gemini-cli" in blob:
            clis.add("agy")
            ev.append("meta:antigravity")
        if "codex" in blob or "openai-codex" in blob:
            clis.add("codex")
            ev.append("meta:codex")
        # Plugin com manifesto .claude-plugin nao vira TODOS automaticamente: mantem badges especificas comprovadas
        badges = _badges_from_clis(clis, allow_todos=False)
        return {
            "cli_compat": sorted(clis),
            "compat_badges": badges,
            "compat_evidence": ev,
            "compat_confidence": 0.95 if len(clis) == 1 else 0.88,
        }

    # 3. Mod de CLI (sem formato padrao; exige evidencia explicita do CLI alvo)
    if item_type == "mod":
        if any(k in blob for k in ("claude", "claude-code")):
            clis.add("claude")
            ev.append("meta:claude-code-mod")
        if any(k in blob for k in ("codex", "codex-cli")):
            clis.add("codex")
            ev.append("meta:codex-mod")
        if any(k in blob for k in ("antigravity", "agy", "gemini-cli")):
            clis.add("agy")
            ev.append("meta:antigravity-mod")
        if not clis:
            clis.add("generic")
            ev.append("meta:unspecified-cli-mod")
            conf = 0.40
        else:
            conf = 0.80
        return {
            "cli_compat": sorted(clis),
            "compat_badges": _badges_from_clis(clis, allow_todos=False),
            "compat_evidence": ev,
            "compat_confidence": conf,
        }

    # 4. Skill (SKILL.md)
    is_standard_skill_md = low_path.endswith("skill.md") and bool(fm.get("name"))
    has_claude_only_path = "/.claude/" in ("/" + low_path) or low_path.startswith(".claude/")
    has_codex_only_path = "/.codex/" in ("/" + low_path) or low_path.startswith(".codex/")
    has_agy_only_path = "/.gemini/" in ("/" + low_path) or "/.antigravity/" in ("/" + low_path)

    explicit_claude = has_claude_only_path or any(k in blob for k in ("claude-code", "claude-skills", "claude"))
    explicit_codex = has_codex_only_path or any(k in blob for k in ("codex", "openai-codex"))
    explicit_agy = has_agy_only_path or any(k in blob for k in ("antigravity", "gemini-cli", "agy"))

    if explicit_claude:
        clis.add("claude")
        ev.append("path:.claude/" if has_claude_only_path else "meta:claude")
    if explicit_codex:
        clis.add("codex")
        ev.append("path:.codex/" if has_codex_only_path else "meta:codex")
    if explicit_agy:
        clis.add("agy")
        ev.append("path:.gemini/" if has_agy_only_path else "meta:antigravity")

    has_all_three = {"claude", "agy", "codex"}.issubset(clis)
    exclusive_path = has_claude_only_path or has_codex_only_path or has_agy_only_path

    if is_standard_skill_md and not exclusive_path:
        ev.append("format:agentskills.io-SKILL.md")
        if has_all_three:
            clis.add("generic")
            ev.append("verified:all-3-clis-referenced")
            return {
                "cli_compat": sorted(clis),
                "compat_badges": ["TODOS"],
                "compat_evidence": ev[:5],
                "compat_confidence": 0.90,
            }
        if not clis:
            # Formato aberto sem evidencia de CLI especifico: GENERICO (nunca chute de TODOS)
            clis.add("generic")
            ev.append("evidence:no-explicit-cli-target")
            return {
                "cli_compat": ["generic"],
                "compat_badges": ["GENÉRICO"],
                "compat_evidence": ev[:5],
                "compat_confidence": 0.62,
            }
        # Tem 1 ou 2 CLIs comprovados: mostra apenas os comprovados (sem inflar para TODOS)
        return {
            "cli_compat": sorted(clis),
            "compat_badges": _badges_from_clis(clis, allow_todos=False),
            "compat_evidence": ev[:5],
            "compat_confidence": 0.84,
        }

    if not clis:
        clis.add("generic")
        ev.append("fallback:generic-unverified")
        conf = 0.40
    elif has_all_three and not exclusive_path:
        clis.add("generic")
        ev.append("verified:all-3-clis-referenced")
        conf = 0.84
    else:
        conf = 0.85

    return {
        "cli_compat": sorted(clis),
        "compat_badges": _badges_from_clis(clis, allow_todos=(has_all_three and not exclusive_path)),
        "compat_evidence": ev[:5],
        "compat_confidence": conf,
    }


def _badges_from_clis(clis: set[str], allow_todos: bool = True) -> list[str]:
    if allow_todos and {"claude", "agy", "codex"}.issubset(clis):
        return ["TODOS"]
    out = []
    if "claude" in clis:
        out.append("CLAUDE")
    if "agy" in clis:
        out.append("AGY")
    if "codex" in clis:
        out.append("CODEX")
    if "generic" in clis:
        out.append("GENÉRICO")
    return out or ["GENÉRICO"]
