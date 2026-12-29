use crate::catalog::{compute_auditable_score, CatalogItem, ForkOrigin};
use crate::scanner::SkillEntry;
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotCounts {
    pub repositories_scanned: usize,
    pub skills_indexed: usize,
    pub risk_flagged: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QaSampling {
    pub sample_size: usize,
    pub measured_false_positives: usize,
    pub measured_false_negatives_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotManifest {
    pub schema_version: String,
    pub method_version: String,
    pub mode: String,
    pub generated_at_utc: String,
    pub inclusion_criteria: Vec<String>,
    pub counts: SnapshotCounts,
    pub exclusion_counts_by_category: BTreeMap<String, usize>,
    pub grouped_exact_forks_count: usize,
    pub known_gaps: Vec<String>,
    pub qa_sampling_fp_fn: QaSampling,
    pub catalog_file: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Deserialize)]
struct RawSnapshotEntry {
    id: String,
    tab: String,
    data_origin: String,
    name: String,
    creator: String,
    repo_url: String,
    short_desc_pt: String,
    short_desc_en: String,
    category: String,
    cli_compat: Vec<String>,
    github_stars: Option<u64>,
    github_contributors: Option<u32>,
    recent_activity_days: Option<u32>,
    external_audit_status: Option<String>,
    collected_at: String,
    prerequisites: Vec<String>,
    risk_flags: Vec<String>,
    forks_grouped: Vec<ForkOrigin>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadedSnapshot {
    pub ok: bool,
    pub checksum_verified: bool,
    pub source_dir: String,
    pub load_ms: u128,
    pub manifest: SnapshotManifest,
    pub items: Vec<CatalogItem>,
}

pub fn sha256_file_hex(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("Falha ao ler arquivo para checksum: {e}"))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hasher.finalize();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

pub fn load_snapshot_from_dir(
    snapshot_dir: &Path,
    local_inventory: &[SkillEntry],
) -> Result<LoadedSnapshot, String> {
    let start = Instant::now();
    let man_path = snapshot_dir.join("manifest.json");
    let raw_man = fs::read_to_string(&man_path)
        .map_err(|e| format!("Falha ao ler manifest.json do snapshot: {e}"))?;
    let manifest: SnapshotManifest = serde_json::from_str(&raw_man)
        .map_err(|e| format!("manifest.json invalido: {e}"))?;

    let cat_path = snapshot_dir.join(&manifest.catalog_file);
    let actual_sha = sha256_file_hex(&cat_path)?;
    if actual_sha != manifest.sha256 {
        return Err(format!(
            "Checksum SHA-256 invalido para {}: esperado {}, obtido {}.",
            manifest.catalog_file, manifest.sha256, actual_sha
        ));
    }

    let file = fs::File::open(&cat_path)
        .map_err(|e| format!("Falha ao abrir {}: {e}", manifest.catalog_file))?;
    let reader = BufReader::new(GzDecoder::new(file));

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
            "Soma nova capacidade publica verificada do snapshot GitHub."
        }
        .to_string();
        let relation_reason_en = if installed {
            "Already installed locally; recommended to stay aligned with public origin."
        } else {
            "Adds verified public capability from the GitHub snapshot."
        }
        .to_string();

        let score = compute_auditable_score(
            r.github_stars,
            r.github_contributors,
            r.recent_activity_days,
            r.external_audit_status.as_deref(),
            &r.collected_at,
        );

        items.push(CatalogItem {
            id: r.id,
            tab: r.tab,
            data_origin: r.data_origin,
            name: r.name,
            creator: r.creator,
            repo_url: r.repo_url,
            short_desc_pt: r.short_desc_pt,
            short_desc_en: r.short_desc_en,
            category: r.category,
            relation,
            relation_target,
            relation_reason_pt,
            relation_reason_en,
            cli_compat: r.cli_compat,
            github_stars: r.github_stars,
            github_contributors: r.github_contributors,
            recent_activity_days: r.recent_activity_days,
            external_audit_status: r.external_audit_status,
            collected_at: r.collected_at,
            prerequisites: r.prerequisites,
            risk_flags: r.risk_flags,
            forks_grouped: r.forks_grouped,
            safe_guide_pt: None,
            safe_guide_en: None,
            score,
        });
    }

    // Rebaixamento padrao para itens com alerta de risco, sem remocao silenciosa (D7)
    items.sort_by(|a, b| {
        let a_risk = !a.risk_flags.is_empty();
        let b_risk = !b.risk_flags.is_empty();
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
        source_dir: snapshot_dir.to_string_lossy().to_string(),
        load_ms: start.elapsed().as_millis(),
        manifest,
        items,
    })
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
            "id": "snap-1", "tab": "skills", "data_origin": "real_github_verified",
            "name": "domain-modeling", "creator": "mattpocock", "repo_url": "https://github.com/mattpocock/skills",
            "short_desc_pt": "Modelagem de dominio", "short_desc_en": "Domain modeling",
            "category": "be3", "cli_compat": ["claude", "agy", "codex"],
            "github_stars": 359381, "github_contributors": null, "recent_activity_days": 5,
            "external_audit_status": null, "collected_at": "2026-12-29",
            "prerequisites": [], "risk_flags": [],
            "forks_grouped": [{"repo": "mattpocock/skills", "is_canonical": true, "basis": "primary"}]
        });
        let entry2 = serde_json::json!({
            "id": "snap-2", "tab": "skills", "data_origin": "real_github_verified",
            "name": "risky-shell-helper", "creator": "other", "repo_url": "https://github.com/other/risky",
            "short_desc_pt": "Helper com curl", "short_desc_en": "Helper with curl",
            "category": "sec4", "cli_compat": ["claude"],
            "github_stars": 999999, "github_contributors": null, "recent_activity_days": 1,
            "external_audit_status": null, "collected_at": "2026-12-29",
            "prerequisites": [], "risk_flags": ["Padrao sensivel: curl"],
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
            "schema_version": "1.0", "method_version": "skillupe-crawler-v1.0.0", "mode": "demo",
            "generated_at_utc": "2026-12-29T12:00:00Z",
            "inclusion_criteria": ["SKILL.md valido"],
            "counts": {"repositories_scanned": 2, "skills_indexed": 2, "risk_flagged": 1},
            "exclusion_counts_by_category": {"no_valid_frontmatter": 1, "empty_or_template": 0},
            "grouped_exact_forks_count": 1,
            "known_gaps": ["arquivos >= 384 KB"],
            "qa_sampling_fp_fn": {"sample_size": 2, "measured_false_positives": 0, "measured_false_negatives_note": "ok"},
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
        assert_eq!(loaded.items[1].name, "risky-shell-helper");
        assert_eq!(loaded.manifest.exclusion_counts_by_category.get("no_valid_frontmatter"), Some(&1));

        let found = search_snapshot_items(&loaded.items, "domain", Some("skills"));
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn test_snapshot_rejects_corrupted_checksum() {
        let tmp = TempDir::new().unwrap();
        write_fixture_snapshot(tmp.path(), true);
        let res = load_snapshot_from_dir(tmp.path(), &[]);
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("Checksum SHA-256 invalido"));
    }
}
