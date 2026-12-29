use crate::catalog::{compute_auditable_score, CatalogItem, ForkOrigin};
use crate::scanner::SkillEntry;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader, Cursor};
use std::path::Path;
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
}
