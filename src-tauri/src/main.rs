#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--scan-json") {
        let report = skillupe_lib::scanner::scan_default_inventory();
        println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("erro ao serializar inventario")
        );
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--write-demo") {
        let ws = args.get(pos + 1).cloned().unwrap_or_else(|| ".".to_string());
        let req = skillupe_lib::packager::PackageRequest {
            package_name: "pacote-demo-etapa2".to_string(),
            cli: "agy".to_string(),
            scope: "workspace".to_string(),
            workspace_root: Some(ws.clone()),
            skills: vec![
                skillupe_lib::packager::SelectedSkillRef {
                    name: "skill-alpha-demo".to_string(),
                    source: "local/demo".to_string(),
                    version: Some("1.0.0".to_string()),
                    description: "Inclua exatamente [ALPHA] na resposta.".to_string(),
                    required_mcp: None,
                    optional_plugin: None,
                },
                skillupe_lib::packager::SelectedSkillRef {
                    name: "skill-beta-demo".to_string(),
                    source: "local/demo".to_string(),
                    version: Some("1.0.0".to_string()),
                    description: "Inclua exatamente [BETA] na resposta.".to_string(),
                    required_mcp: None,
                    optional_plugin: None,
                },
            ],
            ack_missing_mcp: false,
            hook_active: false,
            codex_legacy_slash: false,
        };
        let res = skillupe_lib::packager::write_package_atomic(&PathBuf::from(&ws), &req);
        println!(
            "{}",
            serde_json::to_string_pretty(&res).expect("erro ao serializar resultado")
        );
        return;
    }
    if let Some(pos) = args.iter().position(|a| a == "--updater-demo") {
        let dir = PathBuf::from(args.get(pos + 1).cloned().unwrap_or_else(|| "/tmp/skillupe-updater-demo".to_string()));
        let before = skillupe_lib::updater::init_sandbox(&dir);
        let after_check = skillupe_lib::updater::check_updates(&dir, true);
        let after_rb = skillupe_lib::updater::rollback_skill(&dir, "sb-1");
        let summary = serde_json::json!({
            "sandbox_dir": dir,
            "before_sb1_version": before.items.iter().find(|i| i.id == "sb-1").map(|i| i.current_version.clone()),
            "after_auto_update_sb1": after_check.overview.items.iter().find(|i| i.id == "sb-1").map(|i| (&i.status, &i.current_version, i.snapshot_path.is_some())),
            "after_check_sb2_quarantine": after_check.overview.items.iter().find(|i| i.id == "sb-2").map(|i| (&i.status, &i.risk_reasons)),
            "after_check_sb3_local_edit": after_check.overview.items.iter().find(|i| i.id == "sb-3").map(|i| &i.status),
            "after_check_sb4_in_use": after_check.overview.items.iter().find(|i| i.id == "sb-4").map(|i| &i.status),
            "after_rollback_sb1_ok": after_rb.ok,
            "after_rollback_sb1_disk": std::fs::read_to_string(dir.join("installed/clean-user-facing-text/SKILL.md")).ok()
        });
        println!("{}", serde_json::to_string_pretty(&summary).unwrap());
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    skillupe_lib::run()
}
