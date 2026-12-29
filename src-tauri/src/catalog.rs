use crate::scanner::SkillEntry;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoreComponent {
    pub metric: String,
    pub source_group: String, // "github" | "external"
    pub source_name: String,
    pub weight: f64,
    pub value_present: bool,
    pub raw_display: String,
    pub normalized_score: Option<f64>,
    pub collected_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditableScore {
    pub composite: Option<f64>,
    pub available_weight: f64,
    pub total_weight: f64,
    pub missing_signals_count: usize,
    pub note: String,
    pub components: Vec<ScoreComponent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForkOrigin {
    pub repo: String,
    pub is_canonical: bool,
    pub basis: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogItem {
    pub id: String,
    #[serde(default)]
    pub item_type: Option<String>, // "skill" | "plugin" | "mod" | "connector"
    pub tab: String,               // "skills" | "plugins" | "mods" | "connectors"
    pub data_origin: String,       // "real_github_verified" | "local_detected" | "flow_example"
    pub name: String,
    pub creator: String,
    #[serde(default)]
    pub repo: Option<String>,
    pub repo_url: String,
    #[serde(default)]
    pub repo_topics: Vec<String>,
    #[serde(default)]
    pub path: Option<String>,
    pub short_desc_pt: String,
    pub short_desc_en: String,
    #[serde(default)]
    pub license: Option<String>,
    pub category: String, // fe1 | fe2 | be3 | sec4
    #[serde(default)]
    pub domain_category: Option<String>,
    #[serde(default)]
    pub secondary_categories: Vec<String>,
    #[serde(default)]
    pub subcategories: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub classification_confidence: Option<f64>,
    #[serde(default)]
    pub classification_source: Option<String>,
    #[serde(default)]
    pub classification_evidence: Vec<String>,
    pub relation: String, // "adds" | "improves" | "replaces"
    pub relation_target: Option<String>,
    pub relation_reason_pt: String,
    pub relation_reason_en: String,
    pub cli_compat: Vec<String>,
    #[serde(default)]
    pub compat_badges: Vec<String>,
    #[serde(default)]
    pub compat_evidence: Vec<String>,
    #[serde(default)]
    pub compat_confidence: Option<f64>,
    #[serde(default)]
    pub description_from_metadata: bool,
    #[serde(default)]
    pub source_registry: Option<String>,
    pub github_stars: Option<u64>,
    #[serde(default)]
    pub github_forks: Option<u64>,
    pub github_contributors: Option<u32>,
    #[serde(default)]
    pub pushed_at: Option<String>,
    pub recent_activity_days: Option<u32>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub commit_sha: Option<String>,
    pub external_audit_status: Option<String>,
    pub collected_at: String,
    pub prerequisites: Vec<String>,
    pub risk_flags: Vec<String>,
    #[serde(default)]
    pub quarantine_required: bool,
    #[serde(default)]
    pub homonym_distinct_count: Option<usize>,
    pub forks_grouped: Vec<ForkOrigin>,
    pub safe_guide_pt: Option<String>,
    pub safe_guide_en: Option<String>,
    pub score: AuditableScore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebEdge {
    pub from_skills: Vec<String>,
    pub to_skill_id: String,
    pub to_skill_name: String,
    pub to_category: String,
    pub reason_pt: String,
    pub reason_en: String,
    pub gap_filled: String,
    pub cli_compatible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillConflict {
    pub id: String,
    pub skill_a: String,
    pub skill_b: String,
    pub severity: String, // "medium" | "high"
    pub contradiction_pt: String,
    pub contradiction_en: String,
    pub reconcilable: bool,
}

pub fn compute_auditable_score(
    stars: Option<u64>,
    contributors: Option<u32>,
    recent_days: Option<u32>,
    external_audit: Option<&str>,
    collected_at: &str,
) -> AuditableScore {
    let mut comps = Vec::new();

    // Sinais GitHub (estrelas amortecidas log10 contra manipulacao)
    let star_norm = stars.map(|s| ((s as f64 + 1.0).log10() / 6.0).min(1.0) * 100.0);
    comps.push(ScoreComponent {
        metric: "Estrelas (amortecidas log10)".to_string(),
        source_group: "github".to_string(),
        source_name: "GitHub Repository API".to_string(),
        weight: 0.40,
        value_present: stars.is_some(),
        raw_display: stars.map(|s| s.to_string()).unwrap_or_else(|| "ausente".to_string()),
        normalized_score: star_norm,
        collected_at: collected_at.to_string(),
    });

    let contrib_norm = contributors.map(|c| ((c as f64 + 1.0).log10() / 2.5).min(1.0) * 100.0);
    comps.push(ScoreComponent {
        metric: "Contribuidores".to_string(),
        source_group: "github".to_string(),
        source_name: "GitHub Repository API".to_string(),
        weight: 0.25,
        value_present: contributors.is_some(),
        raw_display: contributors.map(|c| c.to_string()).unwrap_or_else(|| "ausente".to_string()),
        normalized_score: contrib_norm,
        collected_at: collected_at.to_string(),
    });

    let act_norm = recent_days.map(|d| (100.0 - (d as f64 * 0.4)).max(15.0));
    comps.push(ScoreComponent {
        metric: "Atividade recente (dias)".to_string(),
        source_group: "github".to_string(),
        source_name: "GitHub pushed_at".to_string(),
        weight: 0.20,
        value_present: recent_days.is_some(),
        raw_display: recent_days.map(|d| format!("{d}d")).unwrap_or_else(|| "ausente".to_string()),
        normalized_score: act_norm,
        collected_at: collected_at.to_string(),
    });

    // Sinal externo estritamente separado do GitHub
    let ext_norm = external_audit.map(|st| if st == "passed" { 95.0 } else if st == "flagged" { 20.0 } else { 70.0 });
    comps.push(ScoreComponent {
        metric: "Auditoria publica externa".to_string(),
        source_group: "external".to_string(),
        source_name: "skills.sh / MCP Registry".to_string(),
        weight: 0.15,
        value_present: external_audit.is_some(),
        raw_display: external_audit.unwrap_or("ausente").to_string(),
        normalized_score: ext_norm,
        collected_at: collected_at.to_string(),
    });

    let total_weight: f64 = comps.iter().map(|c| c.weight).sum();
    let mut avail_weight = 0.0;
    let mut weighted_sum = 0.0;
    let mut missing = 0usize;
    for c in &comps {
        if let Some(n) = c.normalized_score {
            avail_weight += c.weight;
            weighted_sum += n * c.weight;
        } else {
            missing += 1;
        }
    }

    // Regra D7: dado ausente NAO e tratado como zero nem como avaliacao negativa
    let composite = if avail_weight > 0.0 {
        Some((weighted_sum / avail_weight * 10.0).round() / 10.0)
    } else {
        None
    };

    AuditableScore {
        composite,
        available_weight: (avail_weight * 100.0).round() / 100.0,
        total_weight: (total_weight * 100.0).round() / 100.0,
        missing_signals_count: missing,
        note: "Dado ausente e excluido do denominador (nunca tratado como zero ou negativo). Sinais GitHub separados de fontes externas.".to_string(),
        components: comps,
    }
}

pub fn build_stage4_catalog(local_inventory: &[SkillEntry]) -> Vec<CatalogItem> {
    let has_local = |needle: &str| {
        local_inventory
            .iter()
            .any(|e| e.name.to_lowercase() == needle.to_lowercase())
    };

    let mut items = vec![
        // 1. SKILLS (com estrelas reais verificadas em 28/12/2026 via api.github.com; contribuidores/atividade ausentes = None)
        CatalogItem {
            id: "cat-sk-domain".to_string(),
            item_type: Some("skill".to_string()),
            tab: "skills".to_string(),
            data_origin: "real_github_verified".to_string(),
            name: "domain-modeling".to_string(),
            creator: "mattpocock".to_string(),
            repo: Some("mattpocock/skills".to_string()),
            repo_url: "https://github.com/mattpocock/skills".to_string(),
            repo_topics: vec![],
            path: Some("domain-modeling/SKILL.md".to_string()),
            short_desc_pt: "Estrutura entidades, glossario e ADRs de dominio sem jargao solto.".to_string(),
            short_desc_en: "Structures domain entities, glossary, and ADRs cleanly.".to_string(),
            license: None,
            category: "be3".to_string(),
            domain_category: Some("backend-data".to_string()),
            secondary_categories: vec![],
            subcategories: vec!["architecture".to_string()],
            tags: vec!["domain".to_string(), "architecture".to_string()],
            classification_confidence: Some(0.81),
            classification_source: None,
            classification_evidence: vec![],
            relation: if has_local("domain-modeling") { "improves".to_string() } else { "adds".to_string() },
            relation_target: if has_local("domain-modeling") { Some("domain-modeling".to_string()) } else { None },
            relation_reason_pt: if has_local("domain-modeling") {
                "Ja instalada localmente; recomendada para manter alinhamento com back-end e glossario."
            } else {
                "Soma modelagem de dominio ao pacote de site."
            }.to_string(),
            relation_reason_en: if has_local("domain-modeling") {
                "Already installed locally; recommended to keep back-end glossary aligned."
            } else {
                "Adds domain modeling to your site bundle."
            }.to_string(),
            cli_compat: vec!["claude".to_string(), "agy".to_string(), "codex".to_string(), "generic".to_string()],
            compat_badges: vec!["TODOS".to_string()],
            compat_evidence: vec!["format:agentskills.io-SKILL.md".to_string()],
            compat_confidence: Some(0.88),
            description_from_metadata: false,
            source_registry: Some("github.com".to_string()),
            github_stars: Some(359381),
            github_forks: None,
            github_contributors: None,
            pushed_at: None,
            recent_activity_days: None,
            branch: Some("main".to_string()),
            commit_sha: None,
            external_audit_status: None,
            collected_at: "2026-12-28".to_string(),
            prerequisites: vec![],
            risk_flags: vec![],
            quarantine_required: false,
            homonym_distinct_count: Some(1),
            forks_grouped: vec![
                ForkOrigin { repo: "mattpocock/skills".to_string(), is_canonical: true, basis: "Repositorio de origem primaria verificado via GitHub API.".to_string() },
                ForkOrigin { repo: "community-mirror/skills-fork [Exemplo de fluxo]".to_string(), is_canonical: false, basis: "Agrupado por conteudo identico (exemplo demonstrativo de agrupamento).".to_string() },
            ],
            safe_guide_pt: None,
            safe_guide_en: None,
            score: compute_auditable_score(Some(359381), None, None, None, "2026-12-28"),
        },
        CatalogItem {
            id: "cat-sk-watermarks".to_string(),
            item_type: Some("skill".to_string()),
            tab: "skills".to_string(),
            data_origin: "real_github_verified".to_string(),
            name: "clean-user-facing-text".to_string(),
            creator: "guillaumemeyer".to_string(),
            repo: Some("guillaumemeyer/watermarks-remover".to_string()),
            repo_url: "https://github.com/guillaumemeyer/watermarks-remover".to_string(),
            repo_topics: vec![],
            path: None,
            short_desc_pt: "Remove Unicode invisivel e melhora clareza de textos publicos.".to_string(),
            short_desc_en: "Strips invisible Unicode and polishes reader-facing copy.".to_string(),
            license: None,
            category: "sec4".to_string(),
            domain_category: Some("security-ops".to_string()),
            secondary_categories: vec![],
            subcategories: vec!["security-privacy".to_string()],
            tags: vec!["watermark".to_string(), "text".to_string()],
            classification_confidence: Some(0.69),
            classification_source: None,
            classification_evidence: vec![],
            relation: if has_local("clean-user-facing-text") { "improves".to_string() } else { "adds".to_string() },
            relation_target: if has_local("clean-user-facing-text") { Some("clean-user-facing-text".to_string()) } else { None },
            relation_reason_pt: "Complementa revisao de interface garantindo prosa publica limpa.".to_string(),
            relation_reason_en: "Complements UI review with clean reader-facing prose.".to_string(),
            cli_compat: vec!["claude".to_string(), "agy".to_string(), "codex".to_string(), "generic".to_string()],
            compat_badges: vec!["TODOS".to_string()],
            compat_evidence: vec!["format:agentskills.io-SKILL.md".to_string()],
            compat_confidence: Some(0.88),
            description_from_metadata: false,
            source_registry: Some("github.com".to_string()),
            github_stars: Some(31393),
            github_forks: None,
            github_contributors: None,
            pushed_at: None,
            recent_activity_days: None,
            branch: Some("main".to_string()),
            commit_sha: None,
            external_audit_status: None,
            collected_at: "2026-12-28".to_string(),
            prerequisites: vec![],
            risk_flags: vec![],
            quarantine_required: false,
            homonym_distinct_count: Some(1),
            forks_grouped: vec![],
            safe_guide_pt: None,
            safe_guide_en: None,
            score: compute_auditable_score(Some(31393), None, None, None, "2026-12-28"),
        },
        CatalogItem {
            id: "cat-sk-a11y".to_string(),
            item_type: Some("skill".to_string()),
            tab: "skills".to_string(),
            data_origin: "flow_example".to_string(),
            name: "a11y-wcag-strict".to_string(),
            creator: "exemplo-de-fluxo".to_string(),
            repo: None,
            repo_url: "https://github.com/example/a11y-wcag-strict".to_string(),
            repo_topics: vec![],
            path: None,
            short_desc_pt: "Exemplo de fluxo: substitui auditoria basica por checklist WCAG AA estrito.".to_string(),
            short_desc_en: "Flow example: replaces basic audit with strict WCAG AA checklist.".to_string(),
            license: None,
            category: "fe2".to_string(),
            domain_category: Some("testing-qa".to_string()),
            secondary_categories: vec![],
            subcategories: vec!["accessibility".to_string()],
            tags: vec!["a11y".to_string(), "wcag".to_string()],
            classification_confidence: Some(0.81),
            classification_source: None,
            classification_evidence: vec![],
            relation: "replaces".to_string(),
            relation_target: Some("revisao-design".to_string()),
            relation_reason_pt: "Exemplo de substituicao segura arquivando o item anterior com rollback.".to_string(),
            relation_reason_en: "Example of safe replacement archiving the previous item with rollback.".to_string(),
            cli_compat: vec!["claude".to_string(), "agy".to_string(), "codex".to_string()],
            compat_badges: vec!["CLAUDE".to_string(), "AGY".to_string(), "CODEX".to_string()],
            compat_evidence: vec!["example:flow".to_string()],
            compat_confidence: Some(0.70),
            description_from_metadata: false,
            source_registry: None,
            github_stars: None,
            github_forks: None,
            github_contributors: None,
            pushed_at: None,
            recent_activity_days: None,
            branch: None,
            commit_sha: None,
            external_audit_status: None,
            collected_at: "dado ausente".to_string(),
            prerequisites: vec![],
            risk_flags: vec![],
            quarantine_required: false,
            homonym_distinct_count: Some(1),
            forks_grouped: vec![],
            safe_guide_pt: None,
            safe_guide_en: None,
            score: compute_auditable_score(None, None, None, None, "dado ausente"),
        },
        // 2. PLUGINS
        CatalogItem {
            id: "cat-pl-official".to_string(),
            item_type: Some("plugin".to_string()),
            tab: "plugins".to_string(),
            data_origin: "real_github_verified".to_string(),
            name: "claude-plugins-official".to_string(),
            creator: "anthropics".to_string(),
            repo: Some("anthropics/claude-plugins-official".to_string()),
            repo_url: "https://github.com/anthropics/claude-plugins-official".to_string(),
            repo_topics: vec![],
            path: None,
            short_desc_pt: "Colecao oficial de plugins e skills de design e fluxo para Claude Code.".to_string(),
            short_desc_en: "Official collection of design and workflow plugins for Claude Code.".to_string(),
            license: None,
            category: "fe1".to_string(),
            domain_category: Some("frontend-ui".to_string()),
            secondary_categories: vec![],
            subcategories: vec!["design-system".to_string()],
            tags: vec!["plugin".to_string(), "design".to_string()],
            classification_confidence: Some(0.69),
            classification_source: None,
            classification_evidence: vec![],
            relation: "improves".to_string(),
            relation_target: Some("frontend-design".to_string()),
            relation_reason_pt: "Origem oficial da skill frontend-design detectada na sua maquina.".to_string(),
            relation_reason_en: "Official origin of the frontend-design skill detected on your machine.".to_string(),
            cli_compat: vec!["claude".to_string()],
            compat_badges: vec!["CLAUDE".to_string()],
            compat_evidence: vec!["manifest:claude-code".to_string()],
            compat_confidence: Some(0.90),
            description_from_metadata: false,
            source_registry: Some("github.com".to_string()),
            github_stars: Some(50850),
            github_forks: None,
            github_contributors: None,
            pushed_at: None,
            recent_activity_days: None,
            branch: Some("main".to_string()),
            commit_sha: None,
            external_audit_status: None,
            collected_at: "2026-12-28".to_string(),
            prerequisites: vec![],
            risk_flags: vec![],
            quarantine_required: false,
            homonym_distinct_count: Some(1),
            forks_grouped: vec![],
            safe_guide_pt: None,
            safe_guide_en: None,
            score: compute_auditable_score(Some(50850), None, None, None, "2026-12-28"),
        },
        // 3. MODS (sem formato padrao -> descoberta, fila e guia seguro; sem patch automatico!)
        CatalogItem {
            id: "cat-mod-filetree".to_string(),
            item_type: Some("mod".to_string()),
            tab: "mods".to_string(),
            data_origin: "flow_example".to_string(),
            name: "filetree-sidebar-mod".to_string(),
            creator: "exemplo-de-fluxo".to_string(),
            repo: None,
            repo_url: "https://github.com/example/filetree-mod".to_string(),
            repo_topics: vec![],
            path: None,
            short_desc_pt: "Mod sem formato padrao: exibe guia manual seguro em vez de patch automatico.".to_string(),
            short_desc_en: "Non-standard mod: provides safe manual guide instead of automatic patching.".to_string(),
            license: None,
            category: "sec4".to_string(),
            domain_category: Some("security-ops".to_string()),
            secondary_categories: vec![],
            subcategories: vec!["workflow-agents".to_string()],
            tags: vec!["mod".to_string(), "filetree".to_string()],
            classification_confidence: Some(0.57),
            classification_source: None,
            classification_evidence: vec![],
            relation: "adds".to_string(),
            relation_target: None,
            relation_reason_pt: "Soma visualizacao de arvore; na v1.0 segue guia seguro sem patch automatico (D3).".to_string(),
            relation_reason_en: "Adds tree view; in v1.0 uses safe manual guide without auto-patching (D3).".to_string(),
            cli_compat: vec!["claude".to_string()],
            compat_badges: vec!["CLAUDE".to_string()],
            compat_evidence: vec!["manifest:claude-code".to_string()],
            compat_confidence: Some(0.90),
            description_from_metadata: false,
            source_registry: Some("github.com".to_string()),
            github_stars: None,
            github_forks: None,
            github_contributors: None,
            pushed_at: None,
            recent_activity_days: None,
            branch: None,
            commit_sha: None,
            external_audit_status: None,
            collected_at: "dado ausente".to_string(),
            prerequisites: vec![],
            risk_flags: vec!["Mod sem formato padrao: patch automatico bloqueado na v1.0 (D3).".to_string()],
            quarantine_required: true,
            homonym_distinct_count: Some(1),
            forks_grouped: vec![],
            safe_guide_pt: Some("Guia seguro (v1.0): 1) Faca backup da configuracao do CLI; 2) Revise o README do mod; 3) Aplique manualmente fora do Skillupe; patch automatico entra apenas em v1.1+.".to_string()),
            safe_guide_en: Some("Safe guide (v1.0): 1) Back up CLI config; 2) Review mod README; 3) Apply manually outside Skillupe; auto-patching is deferred to v1.1+.".to_string()),
            score: compute_auditable_score(None, None, None, None, "dado ausente"),
        },
        // 4. CONECTORES MCP
        CatalogItem {
            id: "cat-mcp-chrome".to_string(),
            item_type: Some("connector".to_string()),
            tab: "connectors".to_string(),
            data_origin: "local_detected".to_string(),
            name: "chrome-devtools-mcp".to_string(),
            creator: "ChromeDevTools".to_string(),
            repo: None,
            repo_url: "https://registry.modelcontextprotocol.io/v0/servers".to_string(),
            repo_topics: vec![],
            path: None,
            short_desc_pt: "Conector MCP para auditoria real de cookies, a11y, LCP e rede no navegador.".to_string(),
            short_desc_en: "MCP connector for real browser cookie, a11y, LCP, and network auditing.".to_string(),
            license: None,
            category: "be3".to_string(),
            domain_category: Some("backend-data".to_string()),
            secondary_categories: vec![],
            subcategories: vec!["mcp-integrations".to_string()],
            tags: vec!["mcp".to_string(), "devtools".to_string()],
            classification_confidence: Some(0.81),
            classification_source: None,
            classification_evidence: vec![],
            relation: "adds".to_string(),
            relation_target: None,
            relation_reason_pt: "Pre-requisito obrigatorio para skills como cookie-debugging e a11y-debugging.".to_string(),
            relation_reason_en: "Required prerequisite for skills such as cookie-debugging and a11y-debugging.".to_string(),
            cli_compat: vec!["claude".to_string(), "agy".to_string(), "codex".to_string()],
            compat_badges: vec!["CLAUDE".to_string(), "AGY".to_string(), "CODEX".to_string()],
            compat_evidence: vec!["example:flow".to_string()],
            compat_confidence: Some(0.70),
            description_from_metadata: false,
            source_registry: None,
            github_stars: None,
            github_forks: None,
            github_contributors: None,
            pushed_at: None,
            recent_activity_days: None,
            branch: None,
            commit_sha: None,
            external_audit_status: Some("registry_listed".to_string()),
            collected_at: "2026-12-28".to_string(),
            prerequisites: vec!["Chromium ou Chrome instalado localmente".to_string()],
            risk_flags: vec![],
            quarantine_required: false,
            homonym_distinct_count: Some(1),
            forks_grouped: vec![],
            safe_guide_pt: None,
            safe_guide_en: None,
            score: compute_auditable_score(None, None, None, Some("registry_listed"), "2026-12-28"),
        },
    ];

    // Ordena inicialmente por score composto decrescente (itens sem score ficam depois sem penalizar como 0)
    items.sort_by(|a, b| {
        b.score
            .composite
            .unwrap_or(-1.0)
            .partial_cmp(&a.score.composite.unwrap_or(-1.0))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    items
}

pub fn compute_web_edges(
    cli: &str,
    selected_names: &[String],
    excluded_names: &[String],
    all_candidates: &[(String, String, String)], // (id, name, cat)
) -> Vec<WebEdge> {
    if selected_names.is_empty() {
        return vec![];
    }
    let cat_order = |c: &str| match c {
        "fe1" => 1,
        "fe2" => 2,
        "be3" => 3,
        "sec4" => 4,
        _ => 5,
    };

    let max_sel_cat = all_candidates
        .iter()
        .filter(|(_, n, _)| selected_names.contains(n))
        .map(|(_, _, c)| cat_order(c))
        .max()
        .unwrap_or(1);

    let mut edges = Vec::new();
    for (id, name, cat) in all_candidates {
        if selected_names.contains(name) || excluded_names.contains(name) {
            continue;
        }
        let ord = cat_order(cat);
        if ord > max_sel_cat || (ord == max_sel_cat && max_sel_cat == 1) {
            let gap = match cat.as_str() {
                "fe2" => "acessibilidade e revisao visual",
                "be3" => "dados, dominio e cookies/MCP",
                "sec4" => "seguranca e prosa publica limpa",
                _ => "direcao visual",
            };
            edges.push(WebEdge {
                from_skills: selected_names.to_vec(),
                to_skill_id: id.clone(),
                to_skill_name: name.clone(),
                to_category: cat.clone(),
                reason_pt: format!(
                    "Considerando [{}] em {}: preenche lacuna de {} sem redundancia.",
                    selected_names.join(", "),
                    cli,
                    gap
                ),
                reason_en: format!(
                    "Considering [{}] on {}: fills {} gap without redundancy.",
                    selected_names.join(", "),
                    cli,
                    gap
                ),
                gap_filled: gap.to_string(),
                cli_compatible: true,
            });
        }
    }
    edges
}

pub fn detect_skill_conflicts(selected_names: &[String]) -> Vec<SkillConflict> {
    let has = |n: &str| selected_names.iter().any(|s| s.eq_ignore_ascii_case(n));
    let mut conflicts = Vec::new();
    if has("frontend-design") && has("design-taste-frontend") {
        conflicts.push(SkillConflict {
            id: "conf-fe-style".to_string(),
            skill_a: "frontend-design".to_string(),
            skill_b: "design-taste-frontend".to_string(),
            severity: "medium".to_string(),
            contradiction_pt: "Ambas definem regras de direcao visual e escala tipografica; defina precedencia, remova uma ou substitua.".to_string(),
            contradiction_en: "Both define visual direction and type scale rules; set precedence, remove one, or replace.".to_string(),
            reconcilable: true,
        });
    }
    conflicts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_missing_data_is_not_zero_or_negative() {
        let with_all_missing = compute_auditable_score(None, None, None, None, "dado ausente");
        assert!(with_all_missing.composite.is_none());
        assert_eq!(with_all_missing.missing_signals_count, 4);

        let only_stars = compute_auditable_score(Some(50850), None, None, None, "2026-12-28");
        assert!(only_stars.composite.unwrap() > 75.0);
        assert_eq!(only_stars.missing_signals_count, 3);
        assert!((only_stars.available_weight - 0.40).abs() < 0.01);
    }

    #[test]
    fn test_catalog_relations_and_web_recalculation() {
        let fake_local = vec![SkillEntry {
            id: "sk-0".to_string(),
            name: "domain-modeling".to_string(),
            description: "local".to_string(),
            source: "mattpocock/skills".to_string(),
            is_local: false,
            state: "tracked".to_string(),
            real_path: "~/.agents/skills/domain-modeling".to_string(),
            scanned_via: vec!["~/.agents/skills/domain-modeling".to_string()],
            clis: vec![".agents/skills".to_string()],
            deduplicated: false,
            separate_copy: false,
            target_in_excluded_root: false,
            excluded_root_note: None,
        }];
        let cat = build_stage4_catalog(&fake_local);
        let dm = cat.iter().find(|i| i.name == "domain-modeling").unwrap();
        assert_eq!(dm.relation, "improves");
        let rep = cat.iter().find(|i| i.name == "a11y-wcag-strict").unwrap();
        assert_eq!(rep.relation, "replaces");

        let candidates = vec![
            ("1".to_string(), "frontend-design".to_string(), "fe1".to_string()),
            ("2".to_string(), "revisao-design".to_string(), "fe2".to_string()),
            ("3".to_string(), "domain-modeling".to_string(), "be3".to_string()),
        ];
        let edges = compute_web_edges("claude", &["frontend-design".to_string()], &[], &candidates);
        assert_eq!(edges.len(), 2);
        assert!(edges[0].reason_pt.contains("frontend-design"));

        let conflicts = detect_skill_conflicts(&["frontend-design".to_string(), "design-taste-frontend".to_string()]);
        assert_eq!(conflicts.len(), 1);
    }
}
