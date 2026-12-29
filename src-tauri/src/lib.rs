pub mod catalog;
pub mod hooks;
pub mod packager;
pub mod queue;
pub mod scanner;
pub mod snapshot;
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

fn default_snapshot_dir() -> PathBuf {
    let cache = cache_dir_with_legacy_fallback("snapshot");
    if cache.join("manifest.json").is_file() {
        return cache;
    }
    let repo_demo = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(|p| p.join("snapshot-demo"))
        .unwrap_or_else(|| PathBuf::from("snapshot-demo"));
    if repo_demo.join("manifest.json").is_file() {
        return repo_demo;
    }
    cache
}

#[tauri::command]
fn get_catalog_snapshot() -> Result<snapshot::LoadedSnapshot, String> {
    let inv = scanner::scan_default_inventory();
    let dir = default_snapshot_dir();
    let mut loaded = snapshot::load_snapshot_from_dir(&dir, &inv.entries)?;
    // Mantem itens base de Mods/Conectores/exemplo de substituicao sem duplicar skills ja trazidas pelo snapshot
    for base in catalog::build_stage4_catalog(&inv.entries) {
        if !loaded.items.iter().any(|x| x.name.eq_ignore_ascii_case(&base.name) && x.tab == base.tab) {
            loaded.items.push(base);
        }
    }
    Ok(loaded)
}

#[tauri::command]
fn get_stage4_catalog() -> Vec<catalog::CatalogItem> {
    let inv = scanner::scan_default_inventory();
    let dir = default_snapshot_dir();
    if let Ok(mut loaded) = snapshot::load_snapshot_from_dir(&dir, &inv.entries) {
        for base in catalog::build_stage4_catalog(&inv.entries) {
            if !loaded.items.iter().any(|x| x.name.eq_ignore_ascii_case(&base.name) && x.tab == base.tab) {
                loaded.items.push(base);
            }
        }
        return loaded.items;
    }
    catalog::build_stage4_catalog(&inv.entries)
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
            get_catalog_snapshot,
            get_stage4_catalog,
            get_staging_queue,
            queue_add_item,
            queue_remove_item,
            queue_install_sandbox,
            queue_rollback_replaced
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o aplicativo Skillupe");
}
