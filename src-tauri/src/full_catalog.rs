use crate::catalog::AuditableScore;
use crate::snapshot::sha256_file_hex;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

pub const DEFAULT_FULL_CATALOG_RELEASE_BASE: &str =
    "https://github.com/epzlo/skillupe/releases/download/v0.1.0-alpha";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullCatalogStatus {
    pub installed: bool,
    pub checksum_verified: bool,
    pub total_items: usize,
    pub skills_count: usize,
    pub plugins_count: usize,
    pub mods_count: usize,
    pub connectors_count: usize,
    pub uncategorized_count: usize,
    pub generated_at_utc: Option<String>,
    pub sha256: Option<String>,
    pub compressed_bytes: u64,
    pub cache_dir: String,
    pub release_url: String,
    pub index_loaded: bool,
    pub last_load_ms: Option<u64>,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FullCatalogQuery {
    #[serde(default)]
    pub tab: String, // "home" | "skills" | "plugins" | "mods" | "connectors"
    #[serde(default)]
    pub query: String,
    #[serde(default)]
    pub category: String, // "all" | domain_category
    #[serde(default)]
    pub subcategory: String, // "all" | subcat
    #[serde(default)]
    pub tag: String,
    #[serde(default)]
    pub cli: String, // "all" | "claude" | "agy" | "codex" | "generic"
    #[serde(default)]
    pub risk: String, // "all" | "clean" | "quarantine"
    #[serde(default)]
    pub confidence: String, // "all" | "high" | "medium" | "low" | "uncat"
    #[serde(default)]
    pub sort: String, // "score" | "stars" | "recent" | "name"
    #[serde(default = "default_page")]
    pub page: usize,
    #[serde(default = "default_page_size")]
    pub page_size: usize,
}

fn default_page() -> usize {
    1
}
fn default_page_size() -> usize {
    48
}

#[derive(Debug, Clone, Serialize)]
pub struct FullCatalogPageResult {
    pub ok: bool,
    pub total_full_items: usize,
    pub total_matched: usize,
    pub page: usize,
    pub total_pages: usize,
    pub page_size: usize,
    pub elapsed_ms: u64,
    pub subcategories: Vec<String>,
    pub items: Vec<FullCatalogCardItem>,
    pub message: Option<String>,
}

/// Representacao leve para cards da pagina (evita trafegar 564 MB para o WebView).
#[derive(Debug, Clone, Serialize)]
pub struct FullCatalogCardItem {
    pub id: String,
    pub item_type: Option<String>,
    pub tab: String,
    pub data_origin: String,
    pub name: String,
    pub creator: String,
    pub repo: Option<String>,
    pub repo_url: String,
    pub short_desc_pt: String,
    pub short_desc_en: String,
    pub category: String,
    pub domain_category: Option<String>,
    pub subcategories: Vec<String>,
    pub tags: Vec<String>,
    pub classification_confidence: Option<f64>,
    pub cli_compat: Vec<String>,
    pub compat_badges: Vec<String>,
    pub github_stars: Option<u64>,
    pub recent_activity_days: Option<u64>,
    pub quarantine_required: bool,
    pub risk_flags: Vec<String>,
    pub score: AuditableScore,
}

#[derive(Debug, Deserialize)]
struct LightJsonRow {
    id: String,
    #[serde(default)]
    item_type: Option<String>,
    #[serde(default = "default_tab")]
    tab: String,
    #[serde(default = "default_origin")]
    data_origin: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    creator: String,
    #[serde(default)]
    repo: Option<String>,
    #[serde(default)]
    repo_url: String,
    #[serde(default)]
    short_desc_pt: String,
    #[serde(default)]
    short_desc_en: String,
    #[serde(default = "default_cat")]
    category: String,
    #[serde(default)]
    domain_category: Option<String>,
    #[serde(default)]
    subcategories: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    classification_confidence: Option<f64>,
    #[serde(default)]
    cli_compat: Vec<String>,
    #[serde(default)]
    compat_badges: Vec<String>,
    #[serde(default)]
    github_stars: Option<u64>,
    #[serde(default)]
    recent_activity_days: Option<u64>,
    #[serde(default)]
    quarantine_required: bool,
    #[serde(default)]
    risk_flags: Vec<String>,
    #[serde(default)]
    score: Option<LightScore>,
}

#[derive(Debug, Deserialize)]
struct LightScore {
    #[serde(default)]
    composite: Option<f64>,
}

fn default_tab() -> String {
    "skills".to_string()
}
fn default_origin() -> String {
    "real_github_verified".to_string()
}
fn default_cat() -> String {
    "be3".to_string()
}

struct CompactRow {
    id: String,
    item_type: String,
    tab: String,
    data_origin: String,
    name: String,
    name_low: String,
    creator: String,
    repo: String,
    repo_url: String,
    short_desc_pt: String,
    short_desc_en: String,
    search_blob: String,
    category: String,
    domain_category: String,
    subcategories: Vec<String>,
    tags: Vec<String>,
    classification_confidence: f64,
    cli_compat: Vec<String>,
    compat_badges: Vec<String>,
    github_stars: Option<u64>,
    recent_activity_days: Option<u64>,
    quarantine_required: bool,
    score_composite: Option<f64>,
}

struct CachedFullIndex {
    cache_dir: PathBuf,
    sha256: String,
    load_ms: u64,
    rows: Vec<CompactRow>,
}

static FULL_INDEX_CACHE: OnceLock<Mutex<Option<CachedFullIndex>>> = OnceLock::new();

fn index_lock() -> &'static Mutex<Option<CachedFullIndex>> {
    FULL_INDEX_CACHE.get_or_init(|| Mutex::new(None))
}

fn parse_sha256sums(path: &Path) -> Result<HashMap<String, String>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("Falha ao ler SHA256SUMS: {e}"))?;
    let mut map = HashMap::new();
    for line in raw.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(hash), Some(fname)) = (parts.next(), parts.next()) {
            let clean = fname.trim_start_matches('*');
            map.insert(clean.to_string(), hash.to_lowercase());
        }
    }
    Ok(map)
}

fn verify_full_catalog_dir(dir: &Path) -> Result<(String, serde_json::Value, u64), String> {
    let cat_path = dir.join("catalog-full.jsonl.gz");
    let man_path = dir.join("manifest-full.json");
    let sums_path = dir.join("SHA256SUMS");
    if !cat_path.is_file() || !man_path.is_file() || !sums_path.is_file() {
        return Err("Catalogo completo nao instalado localmente.".to_string());
    }
    let sums = parse_sha256sums(&sums_path)?;
    let expected_cat = sums
        .get("catalog-full.jsonl.gz")
        .ok_or_else(|| "SHA256SUMS sem entrada para catalog-full.jsonl.gz.".to_string())?;
    let actual_cat = sha256_file_hex(&cat_path)?;
    if &actual_cat != expected_cat {
        return Err(format!(
            "Checksum SHA-256 invalido para catalog-full.jsonl.gz (esperado {}, obtido {}).",
            &expected_cat[..expected_cat.len().min(12)],
            &actual_cat[..actual_cat.len().min(12)]
        ));
    }
    if let Some(expected_man) = sums.get("manifest-full.json") {
        let actual_man = sha256_file_hex(&man_path)?;
        if &actual_man != expected_man {
            return Err("Checksum SHA-256 invalido para manifest-full.json.".to_string());
        }
    }
    let man_raw = fs::read_to_string(&man_path).map_err(|e| format!("Falha ao ler manifest-full.json: {e}"))?;
    let man: serde_json::Value = serde_json::from_str(&man_raw).map_err(|e| format!("manifest-full.json invalido: {e}"))?;
    let size_bytes = fs::metadata(&cat_path).map(|m| m.len()).unwrap_or(0);
    Ok((actual_cat, man, size_bytes))
}

pub fn get_status(cache_dir: &Path) -> FullCatalogStatus {
    let loaded_meta = index_lock()
        .lock()
        .ok()
        .and_then(|g| g.as_ref().filter(|c| c.cache_dir == cache_dir).map(|c| (true, Some(c.load_ms))));
    let (index_loaded, last_load_ms) = loaded_meta.unwrap_or((false, None));

    match verify_full_catalog_dir(cache_dir) {
        Ok((sha, man, bytes)) => {
            let counts = man.get("counts");
            let total = counts.and_then(|c| c.get("skills_indexed")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let skills = counts.and_then(|c| c.get("skills_count")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let plugins = counts.and_then(|c| c.get("plugins_count")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let mods = counts.and_then(|c| c.get("mods_count")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let conns = counts.and_then(|c| c.get("connectors_count")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let uncat = counts.and_then(|c| c.get("uncategorized")).and_then(|v| v.as_u64()).unwrap_or(0) as usize;
            let gen_at = man.get("generated_at_utc").and_then(|v| v.as_str()).map(|s| s.to_string());
            FullCatalogStatus {
                installed: true,
                checksum_verified: true,
                total_items: total,
                skills_count: skills,
                plugins_count: plugins,
                mods_count: mods,
                connectors_count: conns,
                uncategorized_count: uncat,
                generated_at_utc: gen_at,
                sha256: Some(sha),
                compressed_bytes: bytes,
                cache_dir: cache_dir.to_string_lossy().to_string(),
                release_url: DEFAULT_FULL_CATALOG_RELEASE_BASE.to_string(),
                index_loaded,
                last_load_ms,
                message: format!("Catalogo completo verificado por SHA-256 ({total} itens)."),
            }
        }
        Err(reason) => FullCatalogStatus {
            installed: false,
            checksum_verified: false,
            total_items: 0,
            skills_count: 0,
            plugins_count: 0,
            mods_count: 0,
            connectors_count: 0,
            uncategorized_count: 0,
            generated_at_utc: None,
            sha256: None,
            compressed_bytes: 0,
            cache_dir: cache_dir.to_string_lossy().to_string(),
            release_url: DEFAULT_FULL_CATALOG_RELEASE_BASE.to_string(),
            index_loaded: false,
            last_load_ms: None,
            message: reason,
        },
    }
}

/// Importa catalogo completo de uma pasta local validando SHA-256 e promovendo atomicamente.
pub fn import_from_local_dir(source_dir: &Path, cache_dir: &Path) -> Result<FullCatalogStatus, String> {
    let (_sha, _man, _bytes) = verify_full_catalog_dir(source_dir)?;
    fs::create_dir_all(cache_dir).map_err(|e| format!("Falha ao criar cache do catalogo completo: {e}"))?;

    for fname in ["catalog-full.jsonl.gz", "manifest-full.json", "SHA256SUMS"] {
        let src = source_dir.join(fname);
        let tmp = cache_dir.join(format!(".{fname}.tmp"));
        let dst = cache_dir.join(fname);
        fs::copy(&src, &tmp).map_err(|e| format!("Falha ao copiar {fname}: {e}"))?;
        fs::rename(&tmp, &dst).map_err(|e| format!("Falha ao promover {fname} atomicamente: {e}"))?;
    }
    if let Ok(mut g) = index_lock().lock() {
        *g = None;
    }
    let st = get_status(cache_dir);
    if !st.installed || !st.checksum_verified {
        return Err(st.message);
    }
    Ok(st)
}

/// Baixa catalog-full.jsonl.gz + manifest-full.json + SHA256SUMS da release via HTTPS e valida SHA-256 antes de promover.
pub fn download_from_release(release_base_url: Option<&str>, cache_dir: &Path) -> Result<FullCatalogStatus, String> {
    let base = release_base_url
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_FULL_CATALOG_RELEASE_BASE)
        .trim_end_matches('/');

    let is_local_test = base.starts_with("http://127.0.0.1") || base.starts_with("http://localhost");
    if !base.starts_with("https://") && !is_local_test {
        return Err("URL de download do catalogo completo deve usar HTTPS.".to_string());
    }

    fs::create_dir_all(cache_dir).map_err(|e| format!("Falha ao criar pasta de cache: {e}"))?;
    let stage = cache_dir.join(format!(".stage-download-{}", std::process::id()));
    let _ = fs::remove_dir_all(&stage);
    fs::create_dir_all(&stage).map_err(|e| format!("Falha ao criar pasta temporaria: {e}"))?;

    let download_file = |fname: &str| -> Result<(), String> {
        let url = format!("{base}/{fname}");
        let dst = stage.join(fname);
        let out = Command::new("curl")
            .args(["-fsSL", "--max-time", "180", &url, "-o", &dst.to_string_lossy()])
            .output()
            .map_err(|e| format!("Cliente curl indisponivel: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "Falha ao baixar {fname} (cache embutido preservado): {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(())
    };

    let res = (|| -> Result<FullCatalogStatus, String> {
        download_file("SHA256SUMS")?;
        download_file("manifest-full.json")?;
        download_file("catalog-full.jsonl.gz")?;
        verify_full_catalog_dir(&stage)?;
        import_from_local_dir(&stage, cache_dir)
    })();

    let _ = fs::remove_dir_all(&stage);
    res
}

pub fn remove_cache(cache_dir: &Path) -> FullCatalogStatus {
    for fname in ["catalog-full.jsonl.gz", "manifest-full.json", "SHA256SUMS"] {
        let _ = fs::remove_file(cache_dir.join(fname));
    }
    if let Ok(mut g) = index_lock().lock() {
        *g = None;
    }
    get_status(cache_dir)
}

fn ensure_index_loaded(cache_dir: &Path) -> Result<(), String> {
    let (sha, _man, _bytes) = verify_full_catalog_dir(cache_dir)?;
    {
        let g = index_lock().lock().map_err(|_| "Lock corrompido".to_string())?;
        if let Some(ref c) = *g {
            if c.cache_dir == cache_dir && c.sha256 == sha {
                return Ok(());
            }
        }
    }

    let t0 = Instant::now();
    let f = fs::File::open(cache_dir.join("catalog-full.jsonl.gz"))
        .map_err(|e| format!("Falha ao abrir catalog-full.jsonl.gz: {e}"))?;
    let reader = BufReader::with_capacity(256 * 1024, GzDecoder::new(f));
    let mut rows: Vec<CompactRow> = Vec::with_capacity(160_000);

    for line_res in reader.lines() {
        let ln = match line_res {
            Ok(s) if !s.trim().is_empty() => s,
            _ => continue,
        };
        if let Ok(r) = serde_json::from_str::<LightJsonRow>(&ln) {
            let dom = r.domain_category.unwrap_or_else(|| "uncategorized".to_string());
            let repo = r.repo.unwrap_or_default();
            let name_low = r.name.to_lowercase();
            let search_blob = format!(
                "{} {} {} {} {} {} {}",
                name_low,
                r.short_desc_pt.to_lowercase(),
                r.short_desc_en.to_lowercase(),
                r.creator.to_lowercase(),
                repo.to_lowercase(),
                dom.to_lowercase(),
                r.tags.join(" ").to_lowercase()
            );
            rows.push(CompactRow {
                id: r.id,
                item_type: r.item_type.unwrap_or_else(|| "skill".to_string()),
                tab: r.tab,
                data_origin: r.data_origin,
                name: r.name,
                name_low,
                creator: r.creator,
                repo,
                repo_url: r.repo_url,
                short_desc_pt: r.short_desc_pt,
                short_desc_en: r.short_desc_en,
                search_blob,
                category: r.category,
                domain_category: dom,
                subcategories: r.subcategories,
                tags: r.tags,
                classification_confidence: r.classification_confidence.unwrap_or(0.0),
                cli_compat: r.cli_compat,
                compat_badges: r.compat_badges,
                github_stars: r.github_stars,
                recent_activity_days: r.recent_activity_days,
                quarantine_required: r.quarantine_required || !r.risk_flags.is_empty(),
                score_composite: r.score.and_then(|s| s.composite),
            });
        }
    }

    let load_ms = t0.elapsed().as_millis() as u64;
    let mut g = index_lock().lock().map_err(|_| "Lock corrompido".to_string())?;
    *g = Some(CachedFullIndex {
        cache_dir: cache_dir.to_path_buf(),
        sha256: sha,
        load_ms,
        rows,
    });
    Ok(())
}

pub fn query_paginated(cache_dir: &Path, q: &FullCatalogQuery) -> FullCatalogPageResult {
    let t0 = Instant::now();
    if let Err(err) = ensure_index_loaded(cache_dir) {
        return FullCatalogPageResult {
            ok: false,
            total_full_items: 0,
            total_matched: 0,
            page: 1,
            total_pages: 1,
            page_size: q.page_size.clamp(12, 100),
            elapsed_ms: t0.elapsed().as_millis() as u64,
            subcategories: vec![],
            items: vec![],
            message: Some(err),
        };
    }

    let g = match index_lock().lock() {
        Ok(guard) => guard,
        Err(_) => {
            return FullCatalogPageResult {
                ok: false,
                total_full_items: 0,
                total_matched: 0,
                page: 1,
                total_pages: 1,
                page_size: 48,
                elapsed_ms: 0,
                subcategories: vec![],
                items: vec![],
                message: Some("Erro interno ao acessar indice.".to_string()),
            }
        }
    };
    let idx = match g.as_ref() {
        Some(c) => c,
        None => {
            return FullCatalogPageResult {
                ok: false,
                total_full_items: 0,
                total_matched: 0,
                page: 1,
                total_pages: 1,
                page_size: 48,
                elapsed_ms: 0,
                subcategories: vec![],
                items: vec![],
                message: Some("Indice vazio.".to_string()),
            }
        }
    };

    let tab = q.tab.trim();
    let cat = if q.category.trim().is_empty() { "all" } else { q.category.trim() };
    let sub = if q.subcategory.trim().is_empty() { "all" } else { q.subcategory.trim() };
    let cli = if q.cli.trim().is_empty() { "all" } else { q.cli.trim() };
    let risk = if q.risk.trim().is_empty() { "all" } else { q.risk.trim() };
    let conf = if q.confidence.trim().is_empty() { "all" } else { q.confidence.trim() };
    let tag_q = q.tag.trim().to_lowercase();
    let text_q = q.query.trim().to_lowercase();

    let mut sub_set = std::collections::BTreeSet::new();
    let mut matched_idx: Vec<usize> = Vec::new();

    for (i, r) in idx.rows.iter().enumerate() {
        if !tab.is_empty() && tab != "home" && r.tab != tab {
            continue;
        }
        if cat == "all" || r.domain_category == cat {
            for s in &r.subcategories {
                sub_set.insert(s.clone());
            }
        }
        if cat != "all" && r.domain_category != cat {
            continue;
        }
        if sub != "all" && !r.subcategories.iter().any(|s| s == sub) {
            continue;
        }
        if cli != "all" && !r.cli_compat.iter().any(|c| c == cli) {
            continue;
        }
        if risk == "clean" && r.quarantine_required {
            continue;
        }
        if risk == "quarantine" && !r.quarantine_required {
            continue;
        }
        if conf != "all" {
            match conf {
                "high" if r.classification_confidence < 0.80 => continue,
                "medium" if !(0.60..0.80).contains(&r.classification_confidence) => continue,
                "low" if !(r.classification_confidence > 0.0 && r.classification_confidence < 0.60) => continue,
                "uncat" if r.domain_category != "uncategorized" => continue,
                _ => {}
            }
        }
        if !tag_q.is_empty() && !r.tags.iter().any(|t| t.to_lowercase().contains(&tag_q)) {
            continue;
        }
        if !text_q.is_empty() && !r.search_blob.contains(&text_q) {
            continue;
        }
        matched_idx.push(i);
    }

    match q.sort.as_str() {
        "stars" => matched_idx.sort_by(|&a, &b| {
            idx.rows[b].github_stars.unwrap_or(0).cmp(&idx.rows[a].github_stars.unwrap_or(0))
        }),
        "recent" => matched_idx.sort_by(|&a, &b| {
            idx.rows[a]
                .recent_activity_days
                .unwrap_or(999_999)
                .cmp(&idx.rows[b].recent_activity_days.unwrap_or(999_999))
        }),
        "name" => matched_idx.sort_by(|&a, &b| idx.rows[a].name_low.cmp(&idx.rows[b].name_low)),
        _ => matched_idx.sort_by(|&a, &b| {
            let ra = &idx.rows[a];
            let rb = &idx.rows[b];
            ra.quarantine_required
                .cmp(&rb.quarantine_required)
                .then_with(|| {
                    rb.score_composite
                        .unwrap_or(-1.0)
                        .partial_cmp(&ra.score_composite.unwrap_or(-1.0))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| ra.name_low.cmp(&rb.name_low))
        }),
    }

    let page_size = q.page_size.clamp(12, 100);
    let total_matched = matched_idx.len();
    let total_pages = (total_matched + page_size - 1).max(1) / page_size;
    let total_pages = total_pages.max(1);
    let page = q.page.clamp(1, total_pages);
    let start = (page - 1) * page_size;
    let end = (start + page_size).min(total_matched);

    let items: Vec<FullCatalogCardItem> = matched_idx[start..end]
        .iter()
        .map(|&i| {
            let r = &idx.rows[i];
            FullCatalogCardItem {
                id: r.id.clone(),
                item_type: Some(r.item_type.clone()),
                tab: r.tab.clone(),
                data_origin: r.data_origin.clone(),
                name: r.name.clone(),
                creator: r.creator.clone(),
                repo: if r.repo.is_empty() { None } else { Some(r.repo.clone()) },
                repo_url: r.repo_url.clone(),
                short_desc_pt: r.short_desc_pt.clone(),
                short_desc_en: r.short_desc_en.clone(),
                category: r.category.clone(),
                domain_category: Some(r.domain_category.clone()),
                subcategories: r.subcategories.clone(),
                tags: r.tags.clone(),
                classification_confidence: Some(r.classification_confidence),
                cli_compat: r.cli_compat.clone(),
                compat_badges: r.compat_badges.clone(),
                github_stars: r.github_stars,
                recent_activity_days: r.recent_activity_days,
                quarantine_required: r.quarantine_required,
                risk_flags: if r.quarantine_required {
                    vec!["Verifique detalhes de quarentena antes de instalar.".to_string()]
                } else {
                    vec![]
                },
                score: AuditableScore {
                    composite: r.score_composite,
                    available_weight: 0.0,
                    total_weight: 1.0,
                    missing_signals_count: 0,
                    note: "Carregue o detalhe para auditoria completa dos componentes do score.".to_string(),
                    components: vec![],
                },
            }
        })
        .collect();

    FullCatalogPageResult {
        ok: true,
        total_full_items: idx.rows.len(),
        total_matched,
        page,
        total_pages,
        page_size,
        elapsed_ms: t0.elapsed().as_millis() as u64,
        subcategories: sub_set.into_iter().collect(),
        items,
        message: None,
    }
}

/// Busca detalhe completo de 1 item por ID via streaming no .jsonl.gz sem carregar 564 MB na RAM.
pub fn get_item_detail(cache_dir: &Path, item_id: &str) -> Result<serde_json::Value, String> {
    verify_full_catalog_dir(cache_dir)?;
    let f = fs::File::open(cache_dir.join("catalog-full.jsonl.gz"))
        .map_err(|e| format!("Falha ao abrir catalog-full.jsonl.gz: {e}"))?;
    let reader = BufReader::with_capacity(256 * 1024, GzDecoder::new(f));
    let needle = format!("\"id\":\"{}\"", item_id);
    let needle_spaced = format!("\"id\": \"{}\"", item_id);

    for line_res in reader.lines() {
        let ln = match line_res {
            Ok(s) => s,
            Err(_) => continue,
        };
        if !ln.contains(&needle) && !ln.contains(&needle_spaced) {
            continue;
        }
        if let Ok(mut val) = serde_json::from_str::<serde_json::Value>(&ln) {
            if val.get("id").and_then(|v| v.as_str()) == Some(item_id) {
                if let Some(obj) = val.as_object_mut() {
                    obj.entry("relation").or_insert_with(|| serde_json::json!("adds"));
                    obj.entry("relation_reason_pt").or_insert_with(|| {
                        serde_json::json!("Soma nova capacidade verificada do catalogo completo.")
                    });
                    obj.entry("relation_reason_en").or_insert_with(|| {
                        serde_json::json!("Adds verified capability from the full catalog.")
                    });
                    obj.entry("prerequisites").or_insert_with(|| serde_json::json!([]));
                    obj.entry("risk_flags").or_insert_with(|| serde_json::json!([]));
                    obj.entry("forks_grouped").or_insert_with(|| serde_json::json!([]));
                }
                return Ok(val);
            }
        }
    }
    Err(format!("Item {item_id} nao encontrado no catalogo completo."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    use tempfile::TempDir;

    fn write_sample_full_bundle(dir: &Path, count: usize, corrupt_checksum: bool) {
        let cat_p = dir.join("catalog-full.jsonl.gz");
        {
            let f = fs::File::create(&cat_p).unwrap();
            let mut enc = GzEncoder::new(f, Compression::default());
            for i in 0..count {
                let row = serde_json::json!({
                    "id": format!("full-item-{i}"),
                    "item_type": if i % 5 == 0 { "plugin" } else { "skill" },
                    "tab": if i % 5 == 0 { "plugins" } else { "skills" },
                    "data_origin": "real_github_verified",
                    "name": format!("skill-sample-{i}"),
                    "creator": "epzlo",
                    "repo": "epzlo/sample",
                    "repo_url": "https://github.com/epzlo/sample",
                    "short_desc_pt": format!("Descricao PT {i} sobre seguranca"),
                    "short_desc_en": format!("English desc {i} about security"),
                    "category": "sec4",
                    "domain_category": if i % 2 == 0 { "security" } else { "frontend" },
                    "subcategories": ["appsec"],
                    "tags": ["owasp", "audit"],
                    "classification_confidence": 0.9,
                    "cli_compat": ["claude", "agy", "codex"],
                    "compat_badges": ["TODOS"],
                    "github_stars": 100 + i as u64,
                    "recent_activity_days": 2,
                    "quarantine_required": false,
                    "risk_flags": [],
                    "collected_at": "2026-12-29",
                    "prerequisites": [],
                    "forks_grouped": [],
                    "score": {
                        "composite": 80.0 + (i % 10) as f64,
                        "available_weight": 0.6,
                        "total_weight": 1.0,
                        "missing_signals_count": 1,
                        "note": "ok",
                        "components": []
                    }
                });
                writeln!(enc, "{}", row).unwrap();
            }
            enc.finish().unwrap();
        }
        let man_p = dir.join("manifest-full.json");
        let cat_sha = sha256_file_hex(&cat_p).unwrap();
        let man = serde_json::json!({
            "schema_version": "2.3",
            "generated_at_utc": "2026-12-29T20:00:00Z",
            "counts": {
                "skills_indexed": count,
                "skills_count": count,
                "plugins_count": 0,
                "mods_count": 0,
                "connectors_count": 0,
                "uncategorized": 0
            },
            "sha256": cat_sha
        });
        fs::write(&man_p, serde_json::to_string_pretty(&man).unwrap()).unwrap();
        let man_sha = sha256_file_hex(&man_p).unwrap();
        let written_sha = if corrupt_checksum {
            "0000000000000000000000000000000000000000000000000000000000000000".to_string()
        } else {
            cat_sha
        };
        fs::write(
            dir.join("SHA256SUMS"),
            format!("{written_sha}  catalog-full.jsonl.gz\n{man_sha}  manifest-full.json\n"),
        )
        .unwrap();
    }

    #[test]
    fn test_import_rejects_corrupted_sha256_and_preserves_fallback() {
        let src = TempDir::new().unwrap();
        let cache = TempDir::new().unwrap();
        write_sample_full_bundle(src.path(), 10, true);
        let err = import_from_local_dir(src.path(), cache.path());
        assert!(err.is_err());
        let st = get_status(cache.path());
        assert!(!st.installed);
    }

    #[test]
    fn test_import_query_paginated_and_streaming_detail() {
        let src = TempDir::new().unwrap();
        let cache = TempDir::new().unwrap();
        write_sample_full_bundle(src.path(), 120, false);
        let st = import_from_local_dir(src.path(), cache.path()).unwrap();
        assert!(st.installed);
        assert!(st.checksum_verified);
        assert_eq!(st.total_items, 120);

        let page1 = query_paginated(
            cache.path(),
            &FullCatalogQuery {
                tab: "home".to_string(),
                query: "seguranca".to_string(),
                category: "security".to_string(),
                subcategory: "all".to_string(),
                tag: "".to_string(),
                cli: "all".to_string(),
                risk: "all".to_string(),
                confidence: "all".to_string(),
                sort: "stars".to_string(),
                page: 1,
                page_size: 20,
            },
        );
        assert!(page1.ok);
        assert_eq!(page1.total_full_items, 120);
        assert_eq!(page1.total_matched, 60);
        assert_eq!(page1.items.len(), 20);
        assert_eq!(page1.total_pages, 3);

        let det = get_item_detail(cache.path(), "full-item-42").unwrap();
        assert_eq!(det.get("name").and_then(|v| v.as_str()), Some("skill-sample-42"));

        let removed = remove_cache(cache.path());
        assert!(!removed.installed);
    }

    #[test]
    #[ignore]
    fn test_benchmark_real_155k_full_catalog() {
        let real_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../dist/catalog-full");
        assert!(real_dir.join("catalog-full.jsonl.gz").is_file(), "dist/catalog-full ausente");
        let t0 = Instant::now();
        let p1 = query_paginated(
            &real_dir,
            &FullCatalogQuery {
                tab: "home".to_string(),
                query: "docker".to_string(),
                category: "devops-cloud".to_string(),
                subcategory: "all".to_string(),
                tag: "".to_string(),
                cli: "all".to_string(),
                risk: "clean".to_string(),
                confidence: "all".to_string(),
                sort: "score".to_string(),
                page: 1,
                page_size: 48,
            },
        );
        let first_ms = t0.elapsed().as_millis();
        assert!(p1.ok);
        assert!(p1.total_full_items >= 155_000);
        assert_eq!(p1.items.len(), 48);

        let t1 = Instant::now();
        let p2 = query_paginated(
            &real_dir,
            &FullCatalogQuery {
                tab: "skills".to_string(),
                query: "security".to_string(),
                category: "security".to_string(),
                subcategory: "all".to_string(),
                tag: "".to_string(),
                cli: "claude".to_string(),
                risk: "all".to_string(),
                confidence: "all".to_string(),
                sort: "stars".to_string(),
                page: 1,
                page_size: 48,
            },
        );
        let warm_ms = t1.elapsed().as_millis();
        assert!(p2.ok);

        let t2 = Instant::now();
        let sample_id = p1.items[0].id.clone();
        let det = get_item_detail(&real_dir, &sample_id).unwrap();
        let detail_ms = t2.elapsed().as_millis();
        assert_eq!(det.get("id").and_then(|v| v.as_str()), Some(sample_id.as_str()));

        let rss_kb = fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| s.lines().find(|l| l.starts_with("VmRSS:")).map(|l| l.to_string()))
            .unwrap_or_default();
        println!(
            "BENCH_REAL_155K: total={} cold_load_and_query_ms={} warm_query_ms={} detail_stream_ms={} matched_docker={} matched_sec={} {}",
            p1.total_full_items, first_ms, warm_ms, detail_ms, p1.total_matched, p2.total_matched, rss_kb
        );
    }
}
