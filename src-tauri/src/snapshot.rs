use crate::catalog::{compute_auditable_score, CatalogItem, ForkOrigin};
use crate::full_catalog::{FullCatalogCardItem, FullCatalogPageResult, FullCatalogQuery};
use crate::scanner::SkillEntry;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::{BufRead, BufReader, Cursor};
use std::path::Path;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

const EMBEDDED_MANIFEST_JSON: &str = include_str!("../../snapshot-bundled/manifest.json");
const EMBEDDED_CATALOG_GZ: &[u8] = include_bytes!("../../snapshot-bundled/catalog.jsonl.gz");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotCounts {
    pub repositories_scanned: usize,
    pub skills_indexed: usize,
    #[serde(default)]
    pub skills_count: usize,
    #[serde(default)]
    pub plugins_count: usize,
    #[serde(default)]
    pub mods_count: usize,
    #[serde(default)]
    pub connectors_count: usize,
    pub risk_flagged: usize,
    #[serde(default)]
    pub uncategorized: usize,
    #[serde(default)]
    pub homonym_distinct_groups: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QaSampling {
    pub sample_size: usize,
    pub measured_false_positives: usize,
    pub measured_false_negatives_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeliveryStrategyInfo {
    pub mode: String,
    pub offline_fallback: bool,
    pub checksum_required: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotManifest {
    pub schema_version: String,
    pub method_version: String,
    pub mode: String,
    pub generated_at_utc: String,
    #[serde(default)]
    pub interrupted_by_rate_limit: bool,
    #[serde(default)]
    pub discovery_layers: BTreeMap<String, usize>,
    pub inclusion_criteria: Vec<String>,
    pub counts: SnapshotCounts,
    pub exclusion_counts_by_category: BTreeMap<String, usize>,
    pub grouped_exact_forks_count: usize,
    pub known_gaps: Vec<String>,
    pub qa_sampling_fp_fn: QaSampling,
    #[serde(default)]
    pub delivery_strategy: Option<DeliveryStrategyInfo>,
    pub catalog_file: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
struct RawSnapshotEntry {
    id: String,
    #[serde(default)]
    item_type: Option<String>,
    tab: String,
    data_origin: String,
    name: String,
    creator: String,
    #[serde(default)]
    repo: Option<String>,
    repo_url: String,
    #[serde(default)]
    repo_topics: Vec<String>,
    #[serde(default)]
    path: Option<String>,
    #[serde(default)]
    skill_path: Option<String>,
    short_desc_pt: String,
    short_desc_en: String,
    #[serde(default)]
    license: Option<String>,
    category: String,
    #[serde(default)]
    domain_category: Option<String>,
    #[serde(default)]
    secondary_categories: Vec<String>,
    #[serde(default)]
    subcategories: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    classification_confidence: Option<f64>,
    #[serde(default)]
    classification_source: Option<String>,
    #[serde(default)]
    classification_evidence: Vec<String>,
    cli_compat: Vec<String>,
    #[serde(default)]
    compat_badges: Vec<String>,
    #[serde(default)]
    compat_evidence: Vec<String>,
    #[serde(default)]
    compat_confidence: Option<f64>,
    #[serde(default)]
    description_from_metadata: bool,
    #[serde(default)]
    source_registry: Option<String>,
    #[serde(default)]
    safe_guide_pt: Option<String>,
    #[serde(default)]
    safe_guide_en: Option<String>,
    github_stars: Option<u64>,
    #[serde(default)]
    github_forks: Option<u64>,
    github_contributors: Option<u32>,
    #[serde(default)]
    pushed_at: Option<String>,
    recent_activity_days: Option<u32>,
    #[serde(default)]
    branch: Option<String>,
    #[serde(default)]
    commit_sha: Option<String>,
    external_audit_status: Option<String>,
    collected_at: String,
    prerequisites: Vec<String>,
    risk_flags: Vec<String>,
    #[serde(default)]
    quarantine_required: bool,
    #[serde(default)]
    homonym_distinct_count: Option<usize>,
    forks_grouped: Vec<ForkOrigin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadedSnapshot {
    pub ok: bool,
    pub checksum_verified: bool,
    pub source_dir: String,
    pub delivery_source: String, // "cache_local" | "bundled_fallback" | "direct"
    pub fallback_reason: Option<String>,
    pub load_ms: u128,
    pub manifest: SnapshotManifest,
    pub items: Vec<CatalogItem>,
}

pub fn sha256_bytes_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn sha256_file_hex(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("Falha ao ler arquivo para checksum: {e}"))?;
    Ok(sha256_bytes_hex(&bytes))
}

fn parse_snapshot_bytes(
    raw_man: &str,
    gz_bytes: &[u8],
    source_label: &str,
    delivery_source: &str,
    local_inventory: &[SkillEntry],
) -> Result<LoadedSnapshot, String> {
    let start = Instant::now();
    let manifest: SnapshotManifest = serde_json::from_str(raw_man)
        .map_err(|e| format!("manifest.json invalido: {e}"))?;

    let actual_sha = sha256_bytes_hex(gz_bytes);
    if actual_sha != manifest.sha256 {
        return Err(format!(
            "Checksum SHA-256 invalido para {}: esperado {}, obtido {}.",
            manifest.catalog_file, manifest.sha256, actual_sha
        ));
    }

    let reader = BufReader::new(GzDecoder::new(Cursor::new(gz_bytes)));

    let has_local = |needle: &str| {
        local_inventory
            .iter()
            .any(|e| e.name.to_lowercase() == needle.to_lowercase())
    };

    let mut items = Vec::new();
    for line in reader.lines() {
        let ln = line.map_err(|e| format!("Erro ao descomprimir linha do snapshot: {e}"))?;
        if ln.trim().is_empty() {
            continue;
        }
        let r: RawSnapshotEntry = serde_json::from_str(&ln)
            .map_err(|e| format!("Linha JSONL invalida no snapshot: {e}"))?;
        let installed = has_local(&r.name);
        let relation = if installed { "improves" } else { "adds" }.to_string();
        let relation_target = if installed { Some(r.name.clone()) } else { None };
        let relation_reason_pt = if installed {
            "Ja instalada localmente; recomendada para manter alinhamento com origem publica."
        } else {
            "Soma nova capacidade publica verificada do catalogo."
        }
        .to_string();
        let relation_reason_en = if installed {
            "Already installed locally; recommended to stay aligned with public origin."
        } else {
            "Adds verified public capability from the catalog."
        }
        .to_string();

        let score = compute_auditable_score(
            r.github_stars,
            r.github_contributors,
            r.recent_activity_days,
            r.external_audit_status.as_deref(),
            &r.collected_at,
        );
        let quarantine_required = r.quarantine_required || !r.risk_flags.is_empty();

        items.push(CatalogItem {
            id: r.id,
            item_type: r.item_type.or_else(|| Some("skill".to_string())),
            tab: r.tab,
            data_origin: r.data_origin,
            name: r.name,
            creator: r.creator,
            repo: r.repo,
            repo_url: r.repo_url,
            repo_topics: r.repo_topics,
            path: r.path.or(r.skill_path),
            short_desc_pt: r.short_desc_pt,
            short_desc_en: r.short_desc_en,
            license: r.license,
            category: r.category,
            domain_category: r.domain_category,
            secondary_categories: r.secondary_categories,
            subcategories: r.subcategories,
            tags: r.tags,
            classification_confidence: r.classification_confidence,
            classification_source: r.classification_source,
            classification_evidence: r.classification_evidence,
            relation,
            relation_target,
            relation_reason_pt,
            relation_reason_en,
            cli_compat: r.cli_compat,
            compat_badges: r.compat_badges,
            compat_evidence: r.compat_evidence,
            compat_confidence: r.compat_confidence,
            description_from_metadata: r.description_from_metadata,
            source_registry: r.source_registry,
            github_stars: r.github_stars,
            github_forks: r.github_forks,
            github_contributors: r.github_contributors,
            pushed_at: r.pushed_at,
            recent_activity_days: r.recent_activity_days,
            branch: r.branch,
            commit_sha: r.commit_sha,
            external_audit_status: r.external_audit_status,
            collected_at: r.collected_at,
            prerequisites: r.prerequisites,
            risk_flags: r.risk_flags,
            quarantine_required,
            homonym_distinct_count: r.homonym_distinct_count,
            forks_grouped: r.forks_grouped,
            safe_guide_pt: r.safe_guide_pt,
            safe_guide_en: r.safe_guide_en,
            score,
        });
    }

    // Rebaixamento padrao para itens com alerta de risco, sem remocao silenciosa (D7)
    items.sort_by(|a, b| {
        let a_risk = a.quarantine_required || !a.risk_flags.is_empty();
        let b_risk = b.quarantine_required || !b.risk_flags.is_empty();
        a_risk.cmp(&b_risk).then_with(|| {
            b.score
                .composite
                .unwrap_or(-1.0)
                .partial_cmp(&a.score.composite.unwrap_or(-1.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    Ok(LoadedSnapshot {
        ok: true,
        checksum_verified: true,
        source_dir: source_label.to_string(),
        delivery_source: delivery_source.to_string(),
        fallback_reason: None,
        load_ms: start.elapsed().as_millis(),
        manifest,
        items,
    })
}

pub fn load_embedded_bundled_snapshot(local_inventory: &[SkillEntry]) -> Result<LoadedSnapshot, String> {
    parse_snapshot_bytes(
        EMBEDDED_MANIFEST_JSON,
        EMBEDDED_CATALOG_GZ,
        "embedded://snapshot-bundled",
        "bundled_embedded",
        local_inventory,
    )
}

pub fn load_snapshot_from_dir(
    snapshot_dir: &Path,
    local_inventory: &[SkillEntry],
) -> Result<LoadedSnapshot, String> {
    let man_path = snapshot_dir.join("manifest.json");
    let raw_man = fs::read_to_string(&man_path)
        .map_err(|e| format!("Falha ao ler manifest.json do snapshot: {e}"))?;
    let manifest: SnapshotManifest = serde_json::from_str(&raw_man)
        .map_err(|e| format!("manifest.json invalido: {e}"))?;
    let cat_path = snapshot_dir.join(&manifest.catalog_file);
    let gz_bytes = fs::read(&cat_path)
        .map_err(|e| format!("Falha ao ler {}: {e}", manifest.catalog_file))?;
    parse_snapshot_bytes(
        &raw_man,
        &gz_bytes,
        &snapshot_dir.to_string_lossy(),
        "direct",
        local_inventory,
    )
}

fn schema_ver_tuple(v: &str) -> (u32, u32) {
    let mut parts = v.split('.');
    let maj = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    let min = parts.next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(0);
    (maj, min)
}

/// Carregamento padrao inteligente: compara cache local vs snapshot amplo embutido no binario.
/// So prefere cache_local se tiver checksum valido E schema/data iguais ou mais novos que o embutido.
pub fn load_snapshot_smart(
    cache_dir: &Path,
    local_inventory: &[SkillEntry],
) -> Result<LoadedSnapshot, String> {
    let mut embedded = load_embedded_bundled_snapshot(local_inventory)?;
    if cache_dir.join("manifest.json").is_file() {
        match load_snapshot_from_dir(cache_dir, local_inventory) {
            Ok(mut cached) => {
                let c_ver = schema_ver_tuple(&cached.manifest.schema_version);
                let e_ver = schema_ver_tuple(&embedded.manifest.schema_version);
                if c_ver > e_ver || (c_ver == e_ver && cached.manifest.generated_at_utc >= embedded.manifest.generated_at_utc) {
                    cached.delivery_source = "cache_local".to_string();
                    return Ok(cached);
                }
                embedded.fallback_reason = Some(format!(
                    "Cache local antigo (schema {}, {}) substituido pelo catalogo embutido mais novo (schema {}).",
                    cached.manifest.schema_version,
                    cached.manifest.generated_at_utc,
                    embedded.manifest.schema_version
                ));
                return Ok(embedded);
            }
            Err(cache_err) => {
                embedded.fallback_reason = Some(format!("Cache local rejeitado: {cache_err}"));
                return Ok(embedded);
            }
        }
    }
    Ok(embedded)
}

/// Estrategia hibrida de entrega: prioriza cache local validado (asset baixado/atualizado)
/// e cai com seguranca para o snapshot embutido valido quando offline ou se o cache estiver corrompido.
pub fn load_snapshot_with_fallback(
    cache_dir: &Path,
    bundled_dir: &Path,
    local_inventory: &[SkillEntry],
) -> Result<LoadedSnapshot, String> {
    if cache_dir.join("manifest.json").is_file() {
        match load_snapshot_from_dir(cache_dir, local_inventory) {
            Ok(mut loaded) => {
                loaded.delivery_source = "cache_local".to_string();
                return Ok(loaded);
            }
            Err(cache_err) => {
                if bundled_dir.join("manifest.json").is_file() {
                    let mut fb = load_snapshot_from_dir(bundled_dir, local_inventory)?;
                    fb.delivery_source = "bundled_fallback".to_string();
                    fb.fallback_reason = Some(format!("Cache local rejeitado: {cache_err}"));
                    return Ok(fb);
                }
                return Err(cache_err);
            }
        }
    }

    let mut fb = load_snapshot_from_dir(bundled_dir, local_inventory)?;
    fb.delivery_source = "bundled_fallback".to_string();
    fb.fallback_reason = Some("Cache local ainda nao baixado; usando snapshot embutido.".to_string());
    Ok(fb)
}

pub fn search_snapshot_items(items: &[CatalogItem], query: &str, tab: Option<&str>) -> Vec<CatalogItem> {
    let q = query.trim().to_lowercase();
    items
        .iter()
        .filter(|it| {
            if let Some(tb) = tab {
                if tb != "home" && it.tab != tb {
                    return false;
                }
            }
            if q.is_empty() {
                return true;
            }
            it.name.to_lowercase().contains(&q)
                || it.creator.to_lowercase().contains(&q)
                || it.short_desc_pt.to_lowercase().contains(&q)
                || it.short_desc_en.to_lowercase().contains(&q)
                || it.repo.as_deref().unwrap_or("").to_lowercase().contains(&q)
                || it.license.as_deref().unwrap_or("").to_lowercase().contains(&q)
                || it.domain_category.as_deref().unwrap_or("").to_lowercase().contains(&q)
                || it.item_type.as_deref().unwrap_or("").to_lowercase().contains(&q)
                || it.subcategories.iter().any(|s| s.to_lowercase().contains(&q))
                || it.tags.iter().any(|t| t.to_lowercase().contains(&q))
        })
        .cloned()
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotMetaSummary {
    pub ok: bool,
    pub checksum_verified: bool,
    pub source_dir: String,
    pub delivery_source: String,
    pub fallback_reason: Option<String>,
    pub load_ms: u128,
    pub total_items: usize,
    pub skills_count: usize,
    pub plugins_count: usize,
    pub mods_count: usize,
    pub connectors_count: usize,
    pub manifest: SnapshotManifest,
}

struct CachedBundledIndex {
    cache_key: String,
    meta: SnapshotMetaSummary,
    items: Vec<CatalogItem>,
    id_to_idx: HashMap<String, usize>,
    name_lows: Vec<String>,
    search_blobs: Vec<String>,
}

static BUNDLED_INDEX: OnceLock<Mutex<Option<CachedBundledIndex>>> = OnceLock::new();

pub fn invalidate_bundled_index() {
    if let Some(lock) = BUNDLED_INDEX.get() {
        if let Ok(mut guard) = lock.lock() {
            *guard = None;
        }
    }
}

fn counts_from_manifest(m: &SnapshotManifest) -> (usize, usize, usize, usize, usize) {
    let total = m.counts.skills_indexed;
    let plugins = m.counts.plugins_count;
    let mods = m.counts.mods_count;
    let connectors = m.counts.connectors_count;
    let skills = if m.counts.skills_count > 0 {
        m.counts.skills_count
    } else {
        total.saturating_sub(plugins + mods + connectors)
    };
    (total, skills, plugins, mods, connectors)
}

/// Carrega apenas metadados e valida SHA-256 do snapshot vencedor (cache local vs embutido)
/// sem descomprimir os 12.000 itens nem trafegar JSON pesado para o WebView.
pub fn load_snapshot_meta_smart(cache_dir: &Path) -> Result<SnapshotMetaSummary, String> {
    let start = Instant::now();
    let emb_manifest: SnapshotManifest = serde_json::from_str(EMBEDDED_MANIFEST_JSON)
        .map_err(|e| format!("manifest.json embutido invalido: {e}"))?;
    let emb_sha = sha256_bytes_hex(EMBEDDED_CATALOG_GZ);
    if emb_sha != emb_manifest.sha256 {
        return Err(format!(
            "Checksum SHA-256 invalido no snapshot embutido: esperado {}, obtido {}.",
            emb_manifest.sha256, emb_sha
        ));
    }

    let mut fallback_reason: Option<String> = None;
    let man_path = cache_dir.join("manifest.json");
    if man_path.is_file() {
        match fs::read_to_string(&man_path)
            .map_err(|e| format!("Falha ao ler manifest.json do cache: {e}"))
            .and_then(|raw| {
                serde_json::from_str::<SnapshotManifest>(&raw)
                    .map_err(|e| format!("manifest.json do cache invalido: {e}"))
            }) {
            Ok(cached_man) => {
                let c_ver = schema_ver_tuple(&cached_man.schema_version);
                let e_ver = schema_ver_tuple(&emb_manifest.schema_version);
                if c_ver > e_ver
                    || (c_ver == e_ver
                        && cached_man.generated_at_utc >= emb_manifest.generated_at_utc)
                {
                    let cat_path = cache_dir.join(&cached_man.catalog_file);
                    match sha256_file_hex(&cat_path) {
                        Ok(actual_sha) if actual_sha == cached_man.sha256 => {
                            let (tot, sk, pl, md, cn) = counts_from_manifest(&cached_man);
                            return Ok(SnapshotMetaSummary {
                                ok: true,
                                checksum_verified: true,
                                source_dir: cache_dir.to_string_lossy().to_string(),
                                delivery_source: "cache_local".to_string(),
                                fallback_reason: None,
                                load_ms: start.elapsed().as_millis(),
                                total_items: tot,
                                skills_count: sk,
                                plugins_count: pl,
                                mods_count: md,
                                connectors_count: cn,
                                manifest: cached_man,
                            });
                        }
                        Ok(actual_sha) => {
                            fallback_reason = Some(format!(
                                "Cache local rejeitado: Checksum SHA-256 invalido (esperado {}, obtido {}).",
                                cached_man.sha256, actual_sha
                            ));
                        }
                        Err(e) => {
                            fallback_reason = Some(format!("Cache local rejeitado: {e}"));
                        }
                    }
                } else {
                    fallback_reason = Some(format!(
                        "Cache local antigo (schema {}, {}) substituido pelo catalogo embutido mais novo (schema {}).",
                        cached_man.schema_version,
                        cached_man.generated_at_utc,
                        emb_manifest.schema_version
                    ));
                }
            }
            Err(e) => {
                fallback_reason = Some(format!("Cache local rejeitado: {e}"));
            }
        }
    }

    let (tot, sk, pl, md, cn) = counts_from_manifest(&emb_manifest);
    Ok(SnapshotMetaSummary {
        ok: true,
        checksum_verified: true,
        source_dir: "embedded://snapshot-bundled".to_string(),
        delivery_source: "bundled_embedded".to_string(),
        fallback_reason,
        load_ms: start.elapsed().as_millis(),
        total_items: tot,
        skills_count: sk,
        plugins_count: pl,
        mods_count: md,
        connectors_count: cn,
        manifest: emb_manifest,
    })
}

fn ensure_bundled_index(
    cache_dir: &Path,
    local_inventory: &[SkillEntry],
) -> Result<(), String> {
    let meta = load_snapshot_meta_smart(cache_dir)?;
    let desired_key = format!(
        "{}|{}|{}|{}",
        cache_dir.display(),
        meta.delivery_source,
        meta.manifest.sha256,
        local_inventory.len()
    );
    let lock = BUNDLED_INDEX.get_or_init(|| Mutex::new(None));
    {
        let guard = lock.lock().map_err(|_| "Lock do indice embutido falhou".to_string())?;
        if let Some(cached) = guard.as_ref() {
            if cached.cache_key == desired_key {
                return Ok(());
            }
        }
    }

    let loaded = if meta.delivery_source == "cache_local" {
        match load_snapshot_from_dir(cache_dir, local_inventory) {
            Ok(mut l) => {
                l.delivery_source = "cache_local".to_string();
                l
            }
            Err(_) => load_embedded_bundled_snapshot(local_inventory)?,
        }
    } else {
        load_embedded_bundled_snapshot(local_inventory)?
    };

    let mut id_to_idx = HashMap::with_capacity(loaded.items.len());
    let mut name_lows = Vec::with_capacity(loaded.items.len());
    let mut search_blobs = Vec::with_capacity(loaded.items.len());
    for (i, it) in loaded.items.iter().enumerate() {
        id_to_idx.insert(it.id.clone(), i);
        let nl = it.name.to_lowercase();
        let blob = format!(
            "{} {} {} {} {} {} {} {} {} {}",
            nl,
            it.creator.to_lowercase(),
            it.short_desc_pt.to_lowercase(),
            it.short_desc_en.to_lowercase(),
            it.repo.as_deref().unwrap_or("").to_lowercase(),
            it.license.as_deref().unwrap_or("").to_lowercase(),
            it.domain_category.as_deref().unwrap_or("").to_lowercase(),
            it.item_type.as_deref().unwrap_or("").to_lowercase(),
            it.subcategories.join(" ").to_lowercase(),
            it.tags.join(" ").to_lowercase(),
        );
        name_lows.push(nl);
        search_blobs.push(blob);
    }

    let mut actual_meta = meta;
    actual_meta.total_items = loaded.items.len();
    actual_meta.skills_count = loaded.items.iter().filter(|x| x.tab == "skills").count();
    actual_meta.plugins_count = loaded.items.iter().filter(|x| x.tab == "plugins").count();
    actual_meta.mods_count = loaded.items.iter().filter(|x| x.tab == "mods").count();
    actual_meta.connectors_count = loaded.items.iter().filter(|x| x.tab == "connectors").count();

    let mut guard = lock.lock().map_err(|_| "Lock do indice embutido falhou".to_string())?;
    *guard = Some(CachedBundledIndex {
        cache_key: desired_key,
        meta: actual_meta,
        items: loaded.items,
        id_to_idx,
        name_lows,
        search_blobs,
    });
    Ok(())
}

fn item_matches_cli(it: &CatalogItem, cli: &str) -> bool {
    if cli == "all" {
        return true;
    }
    if it.cli_compat.iter().any(|c| c.eq_ignore_ascii_case(cli)) {
        return true;
    }
    let has_todos = it.compat_badges.iter().any(|b| b.eq_ignore_ascii_case("TODOS"));
    match cli {
        "claude" => has_todos || it.compat_badges.iter().any(|b| b.eq_ignore_ascii_case("CLAUDE")),
        "agy" => has_todos || it.compat_badges.iter().any(|b| b.eq_ignore_ascii_case("AGY")),
        "codex" => has_todos || it.compat_badges.iter().any(|b| b.eq_ignore_ascii_case("CODEX")),
        "generic" => {
            it.compat_badges.iter().any(|b| {
                let u = b.to_uppercase();
                u == "GENÉRICO" || u == "GENERICO" || u == "GENERIC"
            })
        }
        _ => false,
    }
}

/// Consulta paginada sobre o catalogo embutido ou sincronizado (cache local),
/// retornando apenas uma pagina leve (48 cards) ao WebView.
pub fn query_bundled_catalog(
    cache_dir: &Path,
    local_inventory: &[SkillEntry],
    q: &FullCatalogQuery,
) -> FullCatalogPageResult {
    let t0 = Instant::now();
    if let Err(e) = ensure_bundled_index(cache_dir, local_inventory) {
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
            message: Some(e),
        };
    }

    let lock = BUNDLED_INDEX.get_or_init(|| Mutex::new(None));
    let guard = match lock.lock() {
        Ok(g) => g,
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
                message: Some("Falha de lock do catalogo embutido.".to_string()),
            };
        }
    };
    let idx = match guard.as_ref() {
        Some(i) => i,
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
                message: Some("Indice embutido nao inicializado.".to_string()),
            };
        }
    };

    let tab = if q.tab.is_empty() { "home" } else { q.tab.as_str() };
    let text_q = q.query.trim().to_lowercase();
    let cat = if q.category.is_empty() { "all" } else { q.category.as_str() };
    let sub = if q.subcategory.is_empty() { "all" } else { q.subcategory.as_str() };
    let tag_q = q.tag.trim().to_lowercase();
    let cli = if q.cli.is_empty() { "all" } else { q.cli.as_str() };
    let risk = if q.risk.is_empty() { "all" } else { q.risk.as_str() };
    let conf = if q.confidence.is_empty() { "all" } else { q.confidence.as_str() };

    let mut sub_set: BTreeSet<String> = BTreeSet::new();
    let mut matched_idx: Vec<usize> = Vec::with_capacity(256);

    for (i, it) in idx.items.iter().enumerate() {
        if tab != "home" && it.tab != tab {
            continue;
        }
        let dom = it.domain_category.as_deref().unwrap_or("uncategorized");
        if cat == "all" || dom == cat {
            for s in &it.subcategories {
                sub_set.insert(s.clone());
            }
        }
        if cat != "all" && dom != cat {
            continue;
        }
        if sub != "all" && !it.subcategories.iter().any(|s| s == sub) {
            continue;
        }
        if !item_matches_cli(it, cli) {
            continue;
        }
        let is_risk = it.quarantine_required || !it.risk_flags.is_empty();
        if risk == "clean" && is_risk {
            continue;
        }
        if risk == "quarantine" && !is_risk {
            continue;
        }
        if conf != "all" {
            let c = it.classification_confidence.unwrap_or(0.0);
            match conf {
                "high" if c < 0.80 => continue,
                "medium" if !(0.60..0.80).contains(&c) => continue,
                "low" if !(c > 0.0 && c < 0.60) => continue,
                "uncat" if dom != "uncategorized" => continue,
                _ => {}
            }
        }
        if !tag_q.is_empty() && !it.tags.iter().any(|t| t.to_lowercase().contains(&tag_q)) {
            continue;
        }
        if !text_q.is_empty() && !idx.search_blobs[i].contains(&text_q) {
            continue;
        }
        matched_idx.push(i);
    }

    match q.sort.as_str() {
        "stars" => matched_idx.sort_by(|&a, &b| {
            idx.items[b]
                .github_stars
                .unwrap_or(0)
                .cmp(&idx.items[a].github_stars.unwrap_or(0))
        }),
        "recent" => matched_idx.sort_by(|&a, &b| {
            idx.items[a]
                .recent_activity_days
                .unwrap_or(999_999)
                .cmp(&idx.items[b].recent_activity_days.unwrap_or(999_999))
        }),
        "name" => matched_idx.sort_by(|&a, &b| idx.name_lows[a].cmp(&idx.name_lows[b])),
        _ => matched_idx.sort_by(|&a, &b| {
            let ia = &idx.items[a];
            let ib = &idx.items[b];
            let ra = ia.quarantine_required || !ia.risk_flags.is_empty();
            let rb = ib.quarantine_required || !ib.risk_flags.is_empty();
            ra.cmp(&rb)
                .then_with(|| {
                    ib.score
                        .composite
                        .unwrap_or(-1.0)
                        .partial_cmp(&ia.score.composite.unwrap_or(-1.0))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .then_with(|| idx.name_lows[a].cmp(&idx.name_lows[b]))
        }),
    }

    let page_size = q.page_size.clamp(12, 100);
    let total_matched = matched_idx.len();
    let total_pages = ((total_matched + page_size - 1) / page_size).max(1);
    let page = q.page.clamp(1, total_pages);
    let start = (page - 1) * page_size;
    let end = (start + page_size).min(total_matched);

    let items: Vec<FullCatalogCardItem> = matched_idx[start..end]
        .iter()
        .map(|&i| {
            let it = &idx.items[i];
            FullCatalogCardItem {
                id: it.id.clone(),
                item_type: it.item_type.clone(),
                tab: it.tab.clone(),
                data_origin: it.data_origin.clone(),
                name: it.name.clone(),
                creator: it.creator.clone(),
                repo: it.repo.clone(),
                repo_url: it.repo_url.clone(),
                short_desc_pt: it.short_desc_pt.clone(),
                short_desc_en: it.short_desc_en.clone(),
                category: it.category.clone(),
                domain_category: it.domain_category.clone(),
                subcategories: it.subcategories.clone(),
                tags: it.tags.clone(),
                classification_confidence: it.classification_confidence,
                cli_compat: it.cli_compat.clone(),
                compat_badges: it.compat_badges.clone(),
                github_stars: it.github_stars,
                recent_activity_days: it.recent_activity_days.map(u64::from),
                quarantine_required: it.quarantine_required,
                risk_flags: it.risk_flags.clone(),
                score: it.score.clone(),
            }
        })
        .collect();

    FullCatalogPageResult {
        ok: true,
        total_full_items: idx.meta.total_items,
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

/// Retorna 1 unico CatalogItem completo sob demanda a partir do indice embutido/sincronizado.
pub fn get_bundled_item_detail(
    cache_dir: &Path,
    local_inventory: &[SkillEntry],
    item_id: &str,
) -> Result<CatalogItem, String> {
    ensure_bundled_index(cache_dir, local_inventory)?;
    let lock = BUNDLED_INDEX.get_or_init(|| Mutex::new(None));
    let guard = lock.lock().map_err(|_| "Lock do indice embutido falhou".to_string())?;
    let idx = guard
        .as_ref()
        .ok_or_else(|| "Indice embutido nao inicializado.".to_string())?;
    let pos = idx
        .id_to_idx
        .get(item_id)
        .copied()
        .ok_or_else(|| format!("Item {} nao encontrado no catalogo.", item_id))?;
    Ok(idx.items[pos].clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    use tempfile::TempDir;

    fn write_fixture_snapshot(dir: &Path, corrupt_sha: bool) {
        let cat_path = dir.join("catalog.jsonl.gz");
        let entry1 = serde_json::json!({
            "id": "snap-1", "item_type": "skill", "tab": "skills", "data_origin": "real_github_verified",
            "name": "domain-modeling", "creator": "mattpocock",
            "repo": "mattpocock/skills", "repo_url": "https://github.com/mattpocock/skills",
            "path": "domain-modeling/SKILL.md", "license": "MIT",
            "short_desc_pt": "Modelagem de dominio", "short_desc_en": "Domain modeling",
            "category": "be3", "domain_category": "backend-data",
            "subcategories": ["architecture"], "tags": ["ddd", "glossary"],
            "classification_confidence": 0.85,
            "cli_compat": ["claude", "agy", "codex"],
            "github_stars": 359381, "github_forks": 420, "github_contributors": 12,
            "pushed_at": "2026-12-28T00:00:00Z", "recent_activity_days": 5,
            "branch": "main", "commit_sha": "abc1234",
            "external_audit_status": null, "collected_at": "2026-12-29",
            "prerequisites": [], "risk_flags": [], "quarantine_required": false,
            "homonym_distinct_count": 2,
            "forks_grouped": [{"repo": "mattpocock/skills", "is_canonical": true, "basis": "primary"}]
        });
        let entry2 = serde_json::json!({
            "id": "snap-2", "item_type": "skill", "tab": "skills", "data_origin": "real_github_verified",
            "name": "risky-shell-helper", "creator": "other",
            "repo": "other/risky", "repo_url": "https://github.com/other/risky",
            "path": "SKILL.md", "license": null,
            "short_desc_pt": "Helper com curl", "short_desc_en": "Helper with curl",
            "category": "sec4", "domain_category": "security-ops",
            "subcategories": ["devops-ci"], "tags": ["shell"],
            "classification_confidence": 0.60,
            "cli_compat": ["claude"],
            "github_stars": 999999, "github_forks": 10, "github_contributors": null,
            "pushed_at": "2026-12-28T00:00:00Z", "recent_activity_days": 1,
            "branch": "main", "commit_sha": "def5678",
            "external_audit_status": null, "collected_at": "2026-12-29",
            "prerequisites": [], "risk_flags": ["Padrao sensivel: curl"], "quarantine_required": true,
            "homonym_distinct_count": 1,
            "forks_grouped": []
        });
        let f = fs::File::create(&cat_path).unwrap();
        let mut enc = GzEncoder::new(f, Compression::default());
        writeln!(enc, "{}", entry1).unwrap();
        writeln!(enc, "{}", entry2).unwrap();
        enc.finish().unwrap();

        let sha = if corrupt_sha {
            "0000000000000000000000000000000000000000000000000000000000000000".to_string()
        } else {
            sha256_file_hex(&cat_path).unwrap()
        };
        let manifest = serde_json::json!({
            "schema_version": "2.0", "method_version": "skillupe-crawler-v2.0.0", "mode": "controlled",
            "generated_at_utc": "2026-12-29T12:00:00Z",
            "interrupted_by_rate_limit": false,
            "discovery_layers": {"seed": 2, "search_repositories": 10},
            "inclusion_criteria": ["SKILL.md valido"],
            "counts": {"repositories_scanned": 2, "skills_indexed": 2, "risk_flagged": 1, "homonym_distinct_groups": 1},
            "exclusion_counts_by_category": {"no_valid_frontmatter": 1, "empty_or_template": 0},
            "grouped_exact_forks_count": 1,
            "known_gaps": ["arquivos >= 384 KB"],
            "qa_sampling_fp_fn": {"sample_size": 2, "measured_false_positives": 0, "measured_false_negatives_note": "ok"},
            "delivery_strategy": {"mode": "hybrid_bundled_plus_release_asset", "offline_fallback": true, "checksum_required": "SHA-256"},
            "catalog_file": "catalog.jsonl.gz",
            "sha256": sha
        });
        fs::write(dir.join("manifest.json"), serde_json::to_string_pretty(&manifest).unwrap()).unwrap();
    }

    #[test]
    fn test_snapshot_loads_verifies_checksum_and_demotes_risky_items() {
        let tmp = TempDir::new().unwrap();
        write_fixture_snapshot(tmp.path(), false);
        let loaded = load_snapshot_from_dir(tmp.path(), &[]).unwrap();
        assert!(loaded.ok);
        assert!(loaded.checksum_verified);
        assert_eq!(loaded.items.len(), 2);
        // Item com alerta de risco fica visivel, mas rebaixado por padrao abaixo do limpo
        assert_eq!(loaded.items[0].name, "domain-modeling");
        assert_eq!(loaded.items[0].license.as_deref(), Some("MIT"));
        assert_eq!(loaded.items[0].domain_category.as_deref(), Some("backend-data"));
        assert_eq!(loaded.items[0].tags, vec!["ddd", "glossary"]);
        assert_eq!(loaded.items[1].name, "risky-shell-helper");
        assert!(loaded.items[1].quarantine_required);
        assert_eq!(loaded.manifest.exclusion_counts_by_category.get("no_valid_frontmatter"), Some(&1));

        // Busca por nome, tag, subcategoria e licenca
        assert_eq!(search_snapshot_items(&loaded.items, "domain", Some("skills")).len(), 1);
        assert_eq!(search_snapshot_items(&loaded.items, "glossary", Some("skills")).len(), 1);
        assert_eq!(search_snapshot_items(&loaded.items, "architecture", None).len(), 1);
        assert_eq!(search_snapshot_items(&loaded.items, "MIT", None).len(), 1);
    }

    #[test]
    fn test_snapshot_rejects_corrupted_checksum() {
        let tmp = TempDir::new().unwrap();
        write_fixture_snapshot(tmp.path(), true);
        let res = load_snapshot_from_dir(tmp.path(), &[]);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("Checksum SHA-256 invalido"));
    }

    #[test]
    fn test_snapshot_offline_fallback_when_cache_corrupted() {
        let cache = TempDir::new().unwrap();
        let bundled = TempDir::new().unwrap();
        write_fixture_snapshot(cache.path(), true);
        write_fixture_snapshot(bundled.path(), false);

        let loaded = load_snapshot_with_fallback(cache.path(), bundled.path(), &[]).unwrap();
        assert!(loaded.ok);
        assert!(loaded.checksum_verified);
        assert_eq!(loaded.delivery_source, "bundled_fallback");
        assert!(loaded.fallback_reason.unwrap_or_default().contains("Checksum SHA-256 invalido"));
        assert_eq!(loaded.items.len(), 2);
    }

    #[test]
    fn test_embedded_bundled_snapshot_loads_large_ecosystem_by_default() {
        let loaded = load_embedded_bundled_snapshot(&[]).unwrap();
        assert!(loaded.ok);
        assert!(loaded.checksum_verified);
        assert_eq!(loaded.delivery_source, "bundled_embedded");
        assert!(loaded.items.len() >= 7000);
        assert!(loaded.manifest.counts.skills_count >= 6000);
        assert!(loaded.manifest.counts.plugins_count >= 500);
        assert!(loaded.manifest.counts.mods_count >= 50);
        assert!(loaded.manifest.counts.connectors_count >= 200);
    }

    #[test]
    fn test_smart_loader_overrides_stale_v1_cache_with_newer_embedded() {
        let cache = TempDir::new().unwrap();
        write_fixture_snapshot(cache.path(), false);
        let man_p = cache.path().join("manifest.json");
        let raw = fs::read_to_string(&man_p).unwrap().replace("\"2.0\"", "\"1.0\"");
        fs::write(&man_p, raw).unwrap();

        let loaded = load_snapshot_smart(cache.path(), &[]).unwrap();
        assert_eq!(loaded.delivery_source, "bundled_embedded");
        assert!(loaded.items.len() >= 7000);
        assert!(loaded.fallback_reason.unwrap_or_default().contains("Cache local antigo"));
    }

    #[test]
    fn test_snapshot_meta_smart_verifies_sha256_without_full_items() {
        let empty_cache = TempDir::new().unwrap();
        let meta = load_snapshot_meta_smart(empty_cache.path()).unwrap();
        assert!(meta.ok);
        assert!(meta.checksum_verified);
        assert_eq!(meta.delivery_source, "bundled_embedded");
        assert_eq!(meta.total_items, 12000);
        assert!(meta.skills_count >= 10000);
        assert!(meta.plugins_count >= 1000);
        assert!(meta.mods_count >= 100);
        assert!(meta.connectors_count >= 300);
    }

    #[test]
    fn test_bundled_paginated_query_filters_sorts_and_detail_lookup() {
        let empty_cache = TempDir::new().unwrap();
        invalidate_bundled_index();
        let q = FullCatalogQuery {
            tab: "skills".to_string(),
            query: "docker".to_string(),
            category: "all".to_string(),
            subcategory: "all".to_string(),
            tag: String::new(),
            cli: "claude".to_string(),
            risk: "clean".to_string(),
            confidence: "all".to_string(),
            sort: "stars".to_string(),
            page: 1,
            page_size: 48,
        };
        let p1 = query_bundled_catalog(empty_cache.path(), &[], &q);
        assert!(p1.ok);
        assert_eq!(p1.total_full_items, 12000);
        assert!(p1.total_matched > 0);
        assert!(p1.items.len() <= 48);
        assert!(p1.items.iter().all(|x| !x.quarantine_required && x.tab == "skills"));

        // Consulta quente e lookup de detalhe sob demanda
        let t_warm = Instant::now();
        let p2 = query_bundled_catalog(empty_cache.path(), &[], &q);
        let warm_ms = t_warm.elapsed().as_millis();
        assert!(p2.ok);
        assert_eq!(p2.total_matched, p1.total_matched);

        let first_id = &p1.items[0].id;
        let t_det = Instant::now();
        let detail = get_bundled_item_detail(empty_cache.path(), &[], first_id).unwrap();
        let det_ms = t_det.elapsed().as_millis();
        assert_eq!(detail.id, *first_id);
        eprintln!(
            "BENCH_BUNDLED_12K: total={} matched_docker_clean={} cold_ms={} warm_ms={} detail_ms={}",
            p1.total_full_items, p1.total_matched, p1.elapsed_ms, warm_ms, det_ms
        );
    }

    #[test]
    fn test_bundled_cache_invalidation_picks_up_synced_snapshot() {
        let cache = TempDir::new().unwrap();
        write_fixture_snapshot(cache.path(), false);
        // Promover schema_version para 9.9 para simular snapshot sincronizado mais novo
        let man_p = cache.path().join("manifest.json");
        let raw = fs::read_to_string(&man_p).unwrap().replace("\"2.0\"", "\"9.9\"");
        fs::write(&man_p, raw).unwrap();

        invalidate_bundled_index();
        let meta = load_snapshot_meta_smart(cache.path()).unwrap();
        assert_eq!(meta.delivery_source, "cache_local");
        assert_eq!(meta.total_items, 2);

        let page = query_bundled_catalog(
            cache.path(),
            &[],
            &FullCatalogQuery {
                tab: "home".to_string(),
                query: "domain-modeling".to_string(),
                category: "all".to_string(),
                subcategory: "all".to_string(),
                tag: String::new(),
                cli: "all".to_string(),
                risk: "all".to_string(),
                confidence: "all".to_string(),
                sort: "score".to_string(),
                page: 1,
                page_size: 48,
            },
        );
        assert!(page.ok);
        assert_eq!(page.total_full_items, 2);
        assert_eq!(page.total_matched, 1);
        assert_eq!(page.items[0].id, "snap-1");

        let detail = get_bundled_item_detail(cache.path(), &[], "snap-1").unwrap();
        assert_eq!(detail.name, "domain-modeling");
    }
}
