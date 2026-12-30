pub mod catalog;
pub mod full_catalog;
pub mod hooks;
pub mod packager;
pub mod queue;
pub mod scanner;
pub mod snapshot;
pub mod supabase_client;
pub mod updater;

use serde::Serialize;
use std::env;
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, Serialize)]
pub struct RuntimeInfo {
    pub app_version: String,
    pub session_type: String,
    pub detected_clis: Vec<String>,
}

fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
}

fn cache_dir_with_legacy_fallback(sub: &str) -> PathBuf {
    let primary = home_dir().join(".cache/skillupe").join(sub);
    if primary.exists() {
        return primary;
    }
    // Fallback seguro de leitura/migracao a partir do codinome historico ~/.cache/lupuz sem apagar dados antigos
    let legacy = home_dir().join(".cache/lupuz").join(sub);
    if legacy.exists() {
        let _ = std::fs::create_dir_all(&primary);
        for entry in walkdir::WalkDir::new(&legacy).into_iter().flatten() {
            let rel = entry.path().strip_prefix(&legacy).unwrap();
            let dst = primary.join(rel);
            if entry.file_type().is_dir() {
                let _ = std::fs::create_dir_all(&dst);
            } else if entry.file_type().is_file() && !dst.exists() {
                if let Some(p) = dst.parent() {
                    let _ = std::fs::create_dir_all(p);
                }
                let _ = std::fs::copy(entry.path(), &dst);
            }
        }
    }
    primary
}

fn sandbox_dir() -> PathBuf {
    cache_dir_with_legacy_fallback("updater-sandbox")
}

fn queue_store_dir() -> PathBuf {
    cache_dir_with_legacy_fallback("queue-store")
}

fn queue_sandbox_dir() -> PathBuf {
    cache_dir_with_legacy_fallback("queue-sandbox")
}

fn cli_exists(bin: &str, fallback_paths: &[PathBuf]) -> bool {
    if Command::new("which")
        .arg(bin)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
    {
        return true;
    }
    fallback_paths.iter().any(|p| p.is_file())
}

#[tauri::command]
fn scan_local_inventory() -> scanner::InventoryReport {
    scanner::scan_default_inventory()
}

#[tauri::command]
fn get_runtime_info() -> RuntimeInfo {
    let home = home_dir();
    let mut clis = Vec::new();
    if cli_exists("claude", &[home.join(".local/bin/claude")]) {
        clis.push("Claude Code".to_string());
    }
    if cli_exists("agy", &[home.join(".local/bin/agy")]) {
        clis.push("Antigravity".to_string());
    }
    if cli_exists("codex", &[]) {
        clis.push("Codex".to_string());
    }
    RuntimeInfo {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        session_type: env::var("XDG_SESSION_TYPE").unwrap_or_else(|_| "unknown".to_string()),
        detected_clis: clis,
    }
}

#[tauri::command]
fn preview_skill_package(request: packager::PackageRequest) -> packager::PackagePreview {
    packager::preview_package(&home_dir(), &request)
}

#[tauri::command]
fn write_skill_package(request: packager::PackageRequest) -> packager::PackageWriteResult {
    packager::write_package_atomic(&home_dir(), &request)
}

#[tauri::command]
fn get_cli_hook_status(cli: String) -> hooks::HookStatus {
    hooks::get_hook_status(&home_dir(), &cli)
}

#[tauri::command]
fn install_cli_hook(cli: String, consent_confirmed: bool) -> hooks::HookActionResult {
    hooks::install_hook(&home_dir(), &cli, consent_confirmed)
}

#[tauri::command]
fn remove_cli_hook(cli: String) -> hooks::HookActionResult {
    hooks::remove_hook(&home_dir(), &cli)
}

#[tauri::command]
fn cleanup_cli_orphan_sessions() -> usize {
    hooks::cleanup_orphan_sessions(&home_dir(), 24 * 3600)
}

#[tauri::command]
fn get_updater_overview() -> updater::UpdaterOverview {
    updater::load_or_init_sandbox(&sandbox_dir())
}

#[tauri::command]
fn reset_updater_sandbox() -> updater::UpdaterOverview {
    updater::init_sandbox(&sandbox_dir())
}

#[tauri::command]
fn check_sandbox_updates(auto_apply_clean: bool) -> updater::UpdateActionResult {
    updater::check_updates(&sandbox_dir(), auto_apply_clean)
}

#[tauri::command]
fn apply_sandbox_update(
    skill_id: String,
    approve_quarantine: bool,
    force_even_if_in_use: bool,
) -> updater::UpdateActionResult {
    updater::apply_single_update(&sandbox_dir(), &skill_id, approve_quarantine, force_even_if_in_use, false)
}

#[tauri::command]
fn resolve_sandbox_local_edit(skill_id: String, choice: String) -> updater::UpdateActionResult {
    updater::resolve_local_edit(&sandbox_dir(), &skill_id, &choice)
}

#[tauri::command]
fn ignore_sandbox_version(skill_id: String) -> updater::UpdateActionResult {
    updater::ignore_bad_version(&sandbox_dir(), &skill_id)
}

#[tauri::command]
fn rollback_sandbox_skill(skill_id: String) -> updater::UpdateActionResult {
    updater::rollback_skill(&sandbox_dir(), &skill_id)
}

#[tauri::command]
fn set_sandbox_network_mode(mode: String) -> updater::UpdaterOverview {
    updater::set_network_mode(&sandbox_dir(), &mode)
}

#[tauri::command]
fn get_catalog_snapshot_meta() -> Result<snapshot::SnapshotMetaSummary, String> {
    let cache = cache_dir_with_legacy_fallback("snapshot");
    snapshot::load_snapshot_meta_smart(&cache)
}

#[tauri::command]
fn query_bundled_catalog(query: full_catalog::FullCatalogQuery) -> full_catalog::FullCatalogPageResult {
    let inv = scanner::scan_default_inventory();
    let cache = cache_dir_with_legacy_fallback("snapshot");
    snapshot::query_bundled_catalog(&cache, &inv.entries, &query)
}

#[tauri::command]
fn get_bundled_catalog_item_detail(item_id: String) -> Result<catalog::CatalogItem, String> {
    let inv = scanner::scan_default_inventory();
    let cache = cache_dir_with_legacy_fallback("snapshot");
    snapshot::get_bundled_item_detail(&cache, &inv.entries, &item_id)
}

#[tauri::command]
fn get_catalog_snapshot() -> Result<snapshot::LoadedSnapshot, String> {
    let inv = scanner::scan_default_inventory();
    let cache = cache_dir_with_legacy_fallback("snapshot");
    let loaded = snapshot::load_snapshot_smart(&cache, &inv.entries)?;
    Ok(loaded)
}

#[tauri::command]
fn get_stage4_catalog() -> Vec<catalog::CatalogItem> {
    let inv = scanner::scan_default_inventory();
    let cache = cache_dir_with_legacy_fallback("snapshot");
    if let Ok(loaded) = snapshot::load_snapshot_smart(&cache, &inv.entries) {
        return loaded.items;
    }
    catalog::build_stage4_catalog(&inv.entries)
}

#[tauri::command]
fn get_supabase_sync_config() -> supabase_client::SupabaseSyncConfig {
    supabase_client::load_sync_config(&cache_dir_with_legacy_fallback("sync-store"))
}

#[tauri::command]
fn save_supabase_sync_config(config: supabase_client::SupabaseSyncConfig) -> Result<supabase_client::SupabaseSyncConfig, String> {
    supabase_client::save_sync_config(&cache_dir_with_legacy_fallback("sync-store"), &config)
}

#[tauri::command]
fn trigger_supabase_sync() -> supabase_client::SyncResult {
    let res = supabase_client::trigger_incremental_sync(
        &cache_dir_with_legacy_fallback("sync-store"),
        &cache_dir_with_legacy_fallback("snapshot"),
    );
    if res.ok {
        snapshot::invalidate_bundled_index();
    }
    res
}

#[tauri::command]
fn get_staging_queue() -> queue::QueueState {
    queue::load_queue(&queue_store_dir(), &queue_sandbox_dir())
}

#[tauri::command]
fn queue_add_item(item: catalog::CatalogItem) -> queue::QueueState {
    queue::add_to_queue(&queue_store_dir(), &queue_sandbox_dir(), &item)
}

#[tauri::command]
fn queue_remove_item(item_id: String) -> queue::QueueState {
    queue::remove_from_queue(&queue_store_dir(), &queue_sandbox_dir(), &item_id)
}

#[tauri::command]
fn queue_install_sandbox(item_ids: Vec<String>, confirmed: bool) -> queue::QueueInstallResult {
    queue::install_from_queue_sandbox(&queue_store_dir(), &queue_sandbox_dir(), &item_ids, confirmed)
}

#[tauri::command]
fn queue_rollback_replaced(item_id: String) -> queue::QueueInstallResult {
    queue::rollback_replaced_item(&queue_store_dir(), &queue_sandbox_dir(), &item_id)
}

pub fn validate_external_url(raw: &str) -> Result<String, String> {
    let url = raw.trim();
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Apenas links http:// ou https:// são permitidos.".to_string());
    }
    if url.len() > 2048 || url.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL inválida ou com caracteres não permitidos.".to_string());
    }
    Ok(url.to_string())
}

fn full_catalog_cache_dir() -> PathBuf {
    cache_dir_with_legacy_fallback("full-catalog")
}

#[tauri::command]
fn get_full_catalog_status() -> full_catalog::FullCatalogStatus {
    full_catalog::get_status(&full_catalog_cache_dir())
}

#[tauri::command]
fn download_full_catalog_release(release_url: Option<String>) -> Result<full_catalog::FullCatalogStatus, String> {
    full_catalog::download_from_release(release_url.as_deref(), &full_catalog_cache_dir())
}

#[tauri::command]
fn import_full_catalog_local(source_dir: String) -> Result<full_catalog::FullCatalogStatus, String> {
    full_catalog::import_from_local_dir(std::path::Path::new(&source_dir), &full_catalog_cache_dir())
}

#[tauri::command]
fn remove_full_catalog_cache() -> full_catalog::FullCatalogStatus {
    full_catalog::remove_cache(&full_catalog_cache_dir())
}

#[tauri::command]
fn query_full_catalog(query: full_catalog::FullCatalogQuery) -> full_catalog::FullCatalogPageResult {
    full_catalog::query_paginated(&full_catalog_cache_dir(), &query)
}

#[tauri::command]
fn get_full_catalog_item_detail(item_id: String) -> Result<serde_json::Value, String> {
    full_catalog::get_item_detail(&full_catalog_cache_dir(), &item_id)
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let valid = validate_external_url(&url)?;
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(&valid);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(&valid);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = std::process::Command::new("cmd");
        c.args(["/C", "start", "", &valid]);
        c
    };
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("Não foi possível abrir o navegador padrão: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod external_url_tests {
    use super::validate_external_url;

    #[test]
    fn test_validate_external_url_allows_https_and_blocks_unsafe_schemes() {
        assert!(validate_external_url("https://github.com/epzlo/skillupe").is_ok());
        assert!(validate_external_url("http://example.com/docs").is_ok());
        assert!(validate_external_url("file:///etc/passwd").is_err());
        assert!(validate_external_url("javascript:alert(1)").is_err());
        assert!(validate_external_url("https://github.com/epzlo/skillupe; rm -rf /").is_err());
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            scan_local_inventory,
            get_runtime_info,
            preview_skill_package,
            write_skill_package,
            get_cli_hook_status,
            install_cli_hook,
            remove_cli_hook,
            cleanup_cli_orphan_sessions,
            get_updater_overview,
            reset_updater_sandbox,
            check_sandbox_updates,
            apply_sandbox_update,
            resolve_sandbox_local_edit,
            ignore_sandbox_version,
            rollback_sandbox_skill,
            set_sandbox_network_mode,
            get_catalog_snapshot_meta,
            query_bundled_catalog,
            get_bundled_catalog_item_detail,
            get_catalog_snapshot,
            get_stage4_catalog,
            get_supabase_sync_config,
            save_supabase_sync_config,
            trigger_supabase_sync,
            get_staging_queue,
            queue_add_item,
            queue_remove_item,
            queue_install_sandbox,
            queue_rollback_replaced,
            get_full_catalog_status,
            download_full_catalog_release,
            import_full_catalog_local,
            remove_full_catalog_cache,
            query_full_catalog,
            get_full_catalog_item_detail,
            open_external_url
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o aplicativo Skillupe");
}
