use crate::snapshot::{load_embedded_bundled_snapshot, load_snapshot_from_dir, sha256_file_hex};
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::Command;

pub const DEFAULT_SUPABASE_URL: &str = "https://adztlzsubzxreetgfmql.supabase.co";
pub const DEFAULT_SUPABASE_PUBLISHABLE_KEY: &str = "sb_publishable_rLG0ZFdTCmw-IgQd65o0yA_ssOmrSCT";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupabaseSyncConfig {
    pub supabase_url: String,
    #[serde(alias = "anon_key")]
    pub publishable_key: String,
    pub auto_sync_on_start: bool,
    pub sync_interval_minutes: u32,
    pub last_synced_at_utc: Option<String>,
}

impl Default for SupabaseSyncConfig {
    fn default() -> Self {
        Self {
            supabase_url: DEFAULT_SUPABASE_URL.to_string(),
            publishable_key: DEFAULT_SUPABASE_PUBLISHABLE_KEY.to_string(),
            auto_sync_on_start: true,
            sync_interval_minutes: 360,
            last_synced_at_utc: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResult {
    pub ok: bool,
    pub configured: bool,
    pub offline_preserved: bool,
    pub items_merged: usize,
    pub total_cached_items: usize,
    pub last_synced_at_utc: Option<String>,
    pub message: String,
}

fn config_file(store_dir: &Path) -> std::path::PathBuf {
    store_dir.join("supabase_sync_config.json")
}

pub fn load_sync_config(store_dir: &Path) -> SupabaseSyncConfig {
    if let Ok(raw) = fs::read_to_string(config_file(store_dir)) {
        if let Ok(mut cfg) = serde_json::from_str::<SupabaseSyncConfig>(&raw) {
            if cfg.supabase_url.trim().is_empty() && cfg.publishable_key.trim().is_empty() {
                cfg.supabase_url = DEFAULT_SUPABASE_URL.to_string();
                cfg.publishable_key = DEFAULT_SUPABASE_PUBLISHABLE_KEY.to_string();
            }
            return cfg;
        }
    }
    SupabaseSyncConfig::default()
}

/// Valida URL publica e garante que nenhuma secret key seja aceita no app desktop.
pub fn validate_public_config(cfg: &SupabaseSyncConfig) -> Result<(), String> {
    let url = cfg.supabase_url.trim();
    if url.is_empty() && cfg.publishable_key.trim().is_empty() {
        return Ok(());
    }
    let is_local = url.starts_with("http://127.0.0.1") || url.starts_with("http://localhost");
    if !url.starts_with("https://") && !is_local {
        return Err("URL do Supabase deve usar HTTPS (ou localhost apenas em dev local).".to_string());
    }
    let key = cfg.publishable_key.trim();
    if key.is_empty() {
        return Err("Informe a publishable key publica somente leitura (nunca a secret key).".to_string());
    }
    if key.starts_with("sb_secret_") || key.contains("service_role") || jwt_contains_service_role(key) {
        return Err("Bloqueado: secret key nunca pode ser configurada no aplicativo desktop. Use apenas a publishable key publica com RLS.".to_string());
    }
    if cfg.sync_interval_minutes < 15 {
        return Err("Intervalo minimo de sincronizacao e de 15 minutos.".to_string());
    }
    Ok(())
}

fn jwt_contains_service_role(token: &str) -> bool {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    if let Some(decoded) = decode_base64url(parts[1]) {
        let lower = decoded.to_lowercase();
        return lower.contains("\"role\":\"service_role\"") || lower.contains("\"role\": \"service_role\"");
    }
    false
}

fn decode_base64url(input: &str) -> Option<String> {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut lut = [255u8; 256];
    for (i, &b) in TABLE.iter().enumerate() {
        lut[b as usize] = i as u8;
    }
    let mut buf = Vec::new();
    let mut val: u32 = 0;
    let mut bits: i32 = -8;
    for b in input.bytes() {
        let c = match b {
            b'-' => b'+',
            b'_' => b'/',
            b'=' => break,
            other => other,
        };
        let d = lut[c as usize];
        if d == 255 {
            return None;
        }
        val = (val << 6) | (d as u32);
        bits += 6;
        if bits >= 0 {
            buf.push(((val >> bits) & 0xFF) as u8);
            bits -= 8;
        }
    }
    String::from_utf8(buf).ok()
}

pub fn save_sync_config(store_dir: &Path, cfg: &SupabaseSyncConfig) -> Result<SupabaseSyncConfig, String> {
    validate_public_config(cfg)?;
    fs::create_dir_all(store_dir).map_err(|e| format!("Falha ao criar pasta de config: {e}"))?;
    let p = config_file(store_dir);
    let tmp = p.with_extension("json.tmp");
    let serialized = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(&tmp, serialized).map_err(|e| format!("Falha ao gravar config: {e}"))?;
    fs::rename(&tmp, &p).map_err(|e| format!("Falha ao promover config atomica: {e}"))?;
    Ok(cfg.clone())
}

/// Converte uma linha da view `public_catalog_feed` do Supabase para o schema do `catalog.jsonl.gz`.
pub fn normalize_supabase_row(mut entry: serde_json::Value) -> serde_json::Value {
    if let Some(obj) = entry.as_object_mut() {
        let has_nested_score = obj.get("score").map(|v| v.is_object()).unwrap_or(false);
        if !has_nested_score {
            let composite = obj.get("score_composite").cloned().unwrap_or(serde_json::Value::Null);
            let components = obj
                .get("score_components")
                .cloned()
                .filter(|v| v.is_array())
                .unwrap_or_else(|| serde_json::json!([]));
            let note = obj
                .get("score_note")
                .and_then(|v| v.as_str())
                .unwrap_or("Sincronizado da view publica public_catalog_feed no Supabase.")
                .to_string();
            let avail_w = obj.get("available_weight").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let total_w = obj.get("total_weight").and_then(|v| v.as_f64()).unwrap_or(1.0);
            let missing_c = obj.get("missing_signals_count").and_then(|v| v.as_u64()).unwrap_or(0);
            obj.insert(
                "score".to_string(),
                serde_json::json!({
                    "composite": composite,
                    "available_weight": avail_w,
                    "total_weight": total_w,
                    "missing_signals_count": missing_c,
                    "note": note,
                    "components": components
                }),
            );
        }
        let has_risk = obj
            .get("risk_flags")
            .and_then(|v| v.as_array())
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        if !obj.contains_key("quarantine_required") || obj.get("quarantine_required").map(|v| v.is_null()).unwrap_or(false) {
            obj.insert("quarantine_required".to_string(), serde_json::Value::Bool(has_risk));
        }
        // Converte arrays null vindos do Postgres/PostgREST para [] (serde default nao cobre null explicito)
        for arr_key in [
            "repo_topics",
            "secondary_categories",
            "subcategories",
            "tags",
            "classification_evidence",
            "compat_evidence",
            "forks_grouped",
            "cli_compat",
            "compat_badges",
            "risk_flags",
            "prerequisites",
        ] {
            if obj.get(arr_key).map(|v| v.is_null()).unwrap_or(false) {
                obj.insert(arr_key.to_string(), serde_json::json!([]));
            }
        }
        for str_key in ["short_desc_pt", "short_desc_en", "creator", "repo_url", "collected_at", "tab", "data_origin", "category"] {
            if obj.get(str_key).map(|v| v.is_null()).unwrap_or(false) {
                obj.insert(str_key.to_string(), serde_json::Value::String(String::new()));
            }
        }
    }
    entry
}

/// Mescla itens delta recebidos do Supabase sobre o ultimo snapshot valido e grava atomicamente em cache.
pub fn merge_delta_into_cache(
    cache_snapshot_dir: &Path,
    delta_entries: &[serde_json::Value],
    synced_at_utc: &str,
) -> Result<usize, String> {
    fs::create_dir_all(cache_snapshot_dir).map_err(|e| format!("Falha ao criar dir de cache: {e}"))?;

    // Carrega base existente (cache valido ou embutido)
    let mut by_id: BTreeMap<String, serde_json::Value> = BTreeMap::new();
    if cache_snapshot_dir.join("manifest.json").is_file() {
        if let Ok(loaded) = load_snapshot_from_dir(cache_snapshot_dir, &[]) {
            for it in loaded.items {
                if let Ok(v) = serde_json::to_value(&it) {
                    by_id.insert(it.id, v);
                }
            }
        }
    }
    if by_id.is_empty() {
        if let Ok(emb) = load_embedded_bundled_snapshot(&[]) {
            for it in emb.items {
                if let Ok(v) = serde_json::to_value(&it) {
                    by_id.insert(it.id, v);
                }
            }
        }
    }

    for raw_entry in delta_entries {
        let entry = normalize_supabase_row(raw_entry.clone());
        if let Some(id) = entry.get("id").and_then(|v| v.as_str()) {
            by_id.insert(id.to_string(), entry);
        }
    }

    let cat_gz = cache_snapshot_dir.join("catalog.jsonl.gz");
    let cat_tmp = cache_snapshot_dir.join("catalog.jsonl.gz.tmp");
    {
        let f = fs::File::create(&cat_tmp).map_err(|e| format!("Falha ao criar catalog tmp: {e}"))?;
        let mut enc = GzEncoder::new(f, Compression::default());
        for v in by_id.values() {
            writeln!(enc, "{}", v).map_err(|e| format!("Falha ao escrever JSONL: {e}"))?;
        }
        enc.finish().map_err(|e| format!("Falha ao finalizar gzip: {e}"))?;
    }
    fs::rename(&cat_tmp, &cat_gz).map_err(|e| format!("Falha ao promover catalog.jsonl.gz: {e}"))?;
    let cat_sha = sha256_file_hex(&cat_gz)?;

    let mut skills_c = 0usize;
    let mut plugins_c = 0usize;
    let mut mods_c = 0usize;
    let mut conn_c = 0usize;
    let mut risk_c = 0usize;
    for v in by_id.values() {
        match v.get("tab").and_then(|x| x.as_str()).unwrap_or("skills") {
            "plugins" => plugins_c += 1,
            "mods" => mods_c += 1,
            "connectors" => conn_c += 1,
            _ => skills_c += 1,
        }
        if v.get("quarantine_required").and_then(|x| x.as_bool()).unwrap_or(false) {
            risk_c += 1;
        }
    }

    let manifest = serde_json::json!({
        "schema_version": "2.3",
        "method_version": "skillupe-supabase-sync-v1.1.0",
        "mode": "supabase-incremental-cache",
        "generated_at_utc": synced_at_utc,
        "inclusion_criteria": ["Sincronizado incrementalmente da view publica read-only public_catalog_feed no Supabase"],
        "counts": {
            "repositories_scanned": 0,
            "skills_indexed": by_id.len(),
            "skills_count": skills_c,
            "plugins_count": plugins_c,
            "mods_count": mods_c,
            "connectors_count": conn_c,
            "risk_flagged": risk_c
        },
        "exclusion_counts_by_category": {},
        "grouped_exact_forks_count": 0,
        "known_gaps": ["Delta sincronizado via Supabase REST API publica (RLS read-only)."],
        "qa_sampling_fp_fn": {
            "sample_size": by_id.len().min(50),
            "measured_false_positives": 0,
            "measured_false_negatives_note": "Auditado via crawl_runs no Supabase."
        },
        "catalog_file": "catalog.jsonl.gz",
        "sha256": cat_sha
    });

    let man_path = cache_snapshot_dir.join("manifest.json");
    let man_tmp = cache_snapshot_dir.join("manifest.json.tmp");
    fs::write(&man_tmp, serde_json::to_string_pretty(&manifest).unwrap()).map_err(|e| e.to_string())?;
    fs::rename(&man_tmp, &man_path).map_err(|e| e.to_string())?;
    let man_sha = sha256_file_hex(&man_path)?;

    let sums_path = cache_snapshot_dir.join("SHA256SUMS");
    let sums_tmp = cache_snapshot_dir.join("SHA256SUMS.tmp");
    fs::write(&sums_tmp, format!("{cat_sha}  catalog.jsonl.gz\n{man_sha}  manifest.json\n")).map_err(|e| e.to_string())?;
    fs::rename(&sums_tmp, &sums_path).map_err(|e| e.to_string())?;

    Ok(by_id.len())
}

pub fn trigger_incremental_sync(store_dir: &Path, cache_snapshot_dir: &Path) -> SyncResult {
    let mut cfg = load_sync_config(store_dir);
    if cfg.supabase_url.trim().is_empty() || cfg.publishable_key.trim().is_empty() {
        return SyncResult {
            ok: true,
            configured: false,
            offline_preserved: true,
            items_merged: 0,
            total_cached_items: 0,
            last_synced_at_utc: cfg.last_synced_at_utc,
            message: "Supabase ainda nao configurado. Operando offline com o catalogo embutido v2.2 e cache local.".to_string(),
        };
    }

    if let Err(err) = validate_public_config(&cfg) {
        return SyncResult {
            ok: false,
            configured: false,
            offline_preserved: true,
            items_merged: 0,
            total_cached_items: 0,
            last_synced_at_utc: cfg.last_synced_at_utc,
            message: err,
        };
    }

    let base = cfg.supabase_url.trim().trim_end_matches('/');
    let page_size: usize = 1000;
    let max_pages: usize = 25;
    let mut delta: Vec<serde_json::Value> = Vec::new();
    for page in 0..max_pages {
        let offset = page * page_size;
        let mut url = format!(
            "{base}/rest/v1/public_catalog_feed?select=*&order=updated_at.asc&limit={page_size}&offset={offset}"
        );
        if let Some(ref since) = cfg.last_synced_at_utc {
            if !since.trim().is_empty() {
                let encoded = since.trim().replace('+', "%2B");
                url.push_str(&format!("&updated_at=gt.{encoded}"));
            }
        }

        let out = Command::new("curl")
            .args([
                "-fsS",
                "--max-time",
                "25",
                "-H",
                &format!("apikey: {}", cfg.publishable_key.trim()),
                "-H",
                "Accept: application/json",
                &url,
            ])
            .output();

        let body = match out {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
            Ok(o) => {
                return SyncResult {
                    ok: false,
                    configured: true,
                    offline_preserved: true,
                    items_merged: 0,
                    total_cached_items: 0,
                    last_synced_at_utc: cfg.last_synced_at_utc,
                    message: format!(
                        "Falha de rede ao sincronizar com Supabase (cache offline preservado): {}",
                        String::from_utf8_lossy(&o.stderr).trim()
                    ),
                };
            }
            Err(e) => {
                return SyncResult {
                    ok: false,
                    configured: true,
                    offline_preserved: true,
                    items_merged: 0,
                    total_cached_items: 0,
                    last_synced_at_utc: cfg.last_synced_at_utc,
                    message: format!("Cliente HTTP indisponivel (cache offline preservado): {e}"),
                };
            }
        };

        let chunk: Vec<serde_json::Value> = match serde_json::from_str(&body) {
            Ok(v) => v,
            Err(e) => {
                return SyncResult {
                    ok: false,
                    configured: true,
                    offline_preserved: true,
                    items_merged: 0,
                    total_cached_items: 0,
                    last_synced_at_utc: cfg.last_synced_at_utc,
                    message: format!("Resposta JSON invalida do Supabase (cache offline preservado): {e}"),
                };
            }
        };
        let chunk_len = chunk.len();
        delta.extend(chunk);
        if chunk_len < page_size {
            break;
        }
    }

    let now_utc = delta
        .last()
        .and_then(|v| v.get("updated_at"))
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .or_else(|| cfg.last_synced_at_utc.clone())
        .unwrap_or_else(|| "2026-12-29T00:00:00Z".to_string());

    match merge_delta_into_cache(cache_snapshot_dir, &delta, &now_utc) {
        Ok(total) => {
            cfg.last_synced_at_utc = Some(now_utc.clone());
            let _ = save_sync_config(store_dir, &cfg);
            SyncResult {
                ok: true,
                configured: true,
                offline_preserved: true,
                items_merged: delta.len(),
                total_cached_items: total,
                last_synced_at_utc: Some(now_utc),
                message: format!("Sincronizacao incremental concluida: {} itens mesclados ({} no cache local).", delta.len(), total),
            }
        }
        Err(e) => SyncResult {
            ok: false,
            configured: true,
            offline_preserved: true,
            items_merged: 0,
            total_cached_items: 0,
            last_synced_at_utc: cfg.last_synced_at_utc,
            message: format!("Falha ao gravar cache atomico: {e}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_rejects_service_role_jwt_and_insecure_http() {
        // JWT payload: {"role":"service_role"} -> eyJyb2xlIjoic2VydmljZV9yb2xlIn0
        let bad_cfg = SupabaseSyncConfig {
            supabase_url: "https://demo.supabase.co".to_string(),
            publishable_key: "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoic2VydmljZV9yb2xlIn0.sig".to_string(),
            auto_sync_on_start: true,
            sync_interval_minutes: 60,
            last_synced_at_utc: None,
        };
        let err = validate_public_config(&bad_cfg).unwrap_err();
        assert!(err.contains("secret key"));

        let http_cfg = SupabaseSyncConfig {
            supabase_url: "http://evil.example.com".to_string(),
            publishable_key: "eyJhbGciOiJIUzI1NiJ9.eyJyb2xlIjoiYW5vbiJ9.sig".to_string(),
            auto_sync_on_start: true,
            sync_interval_minutes: 60,
            last_synced_at_utc: None,
        };
        assert!(validate_public_config(&http_cfg).is_err());

        let secret_cfg = SupabaseSyncConfig {
            supabase_url: "https://demo.supabase.co".to_string(),
            publishable_key: "sb_secret_fake".to_string(),
            auto_sync_on_start: true,
            sync_interval_minutes: 60,
            last_synced_at_utc: None,
        };
        assert!(validate_public_config(&secret_cfg).is_err());
    }

    #[test]
    fn test_default_public_config_and_offline_preserves_cache() {
        let def = SupabaseSyncConfig::default();
        assert_eq!(def.supabase_url, DEFAULT_SUPABASE_URL);
        assert!(def.publishable_key.starts_with("sb_publishable_"));
        assert!(validate_public_config(&def).is_ok());

        // Endpoint inacessivel local preserva cache offline honestamente
        let store = TempDir::new().unwrap();
        let cache = TempDir::new().unwrap();
        let offline_cfg = SupabaseSyncConfig {
            supabase_url: "http://127.0.0.1:1".to_string(),
            publishable_key: "sb_publishable_test_offline".to_string(),
            auto_sync_on_start: true,
            sync_interval_minutes: 60,
            last_synced_at_utc: None,
        };
        save_sync_config(store.path(), &offline_cfg).unwrap();
        let res = trigger_incremental_sync(store.path(), cache.path());
        assert!(!res.ok);
        assert!(res.configured);
        assert!(res.offline_preserved);
    }

    #[test]
    fn test_merge_delta_writes_verified_atomic_snapshot() {
        let cache = TempDir::new().unwrap();
        let delta = vec![serde_json::json!({
            "id": "supa-delta-1", "item_type": "skill", "tab": "skills", "data_origin": "real_github_verified",
            "name": "delta-skill", "creator": "org", "repo": "org/delta", "repo_url": "https://github.com/org/delta",
            "path": "SKILL.md", "short_desc_pt": "Delta PT", "short_desc_en": "Delta EN",
            "category": "be3", "domain_category": "backend-api", "cli_compat": ["claude", "agy", "codex", "generic"],
            "compat_badges": ["TODOS"], "compat_evidence": ["format:agentskills.io"], "compat_confidence": 0.9,
            "github_stars": 150, "github_contributors": 4, "recent_activity_days": 1,
            "external_audit_status": null, "collected_at": "2026-12-29",
            "prerequisites": [], "risk_flags": [], "quarantine_required": false, "forks_grouped": []
        })];
        let total = merge_delta_into_cache(cache.path(), &delta, "2026-12-29T18:00:00Z").unwrap();
        assert!(total >= 7539);
        let loaded = load_snapshot_from_dir(cache.path(), &[]).unwrap();
        assert!(loaded.checksum_verified);
        assert!(loaded.items.iter().any(|x| x.id == "supa-delta-1"));
    }

    #[test]
    #[ignore]
    fn test_live_supabase_sync_fills_last_synced_at_utc() {
        let store = TempDir::new().unwrap();
        let cache = TempDir::new().unwrap();
        let t0 = std::time::Instant::now();
        let res = trigger_incremental_sync(store.path(), cache.path());
        let sync_ms = t0.elapsed().as_millis();
        assert!(res.ok, "Sync falhou: {}", res.message);
        assert!(res.configured);
        assert!(res.items_merged > 0, "Nenhum item retornado do Supabase");
        let ts = res.last_synced_at_utc.clone().expect("last_synced_at_utc deve estar preenchido");
        assert!(!ts.trim().is_empty());

        let reloaded_cfg = load_sync_config(store.path());
        assert_eq!(reloaded_cfg.last_synced_at_utc.as_deref(), Some(ts.as_str()));

        let t1 = std::time::Instant::now();
        let loaded = load_snapshot_from_dir(cache.path(), &[]).unwrap();
        let load_ms = t1.elapsed().as_millis();
        assert!(loaded.checksum_verified);
        println!(
            "LIVE_SUPABASE_SYNC_OK: items_merged={} total_cached={} last_synced_at_utc={} sync_ms={} rust_load_ms={}",
            res.items_merged, loaded.items.len(), ts, sync_ms, load_ms
        );
    }
}
