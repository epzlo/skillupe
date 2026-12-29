use crate::catalog::CatalogItem;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedItem {
    pub id: String,
    pub tab: String,
    pub name: String,
    pub creator: String,
    #[serde(default)]
    pub repo: Option<String>,
    pub repo_url: String,
    #[serde(default)]
    pub item_type: Option<String>,
    #[serde(default)]
    pub domain_category: Option<String>,
    pub data_origin: String,
    pub relation: String,
    pub relation_target: Option<String>,
    pub relation_reason_pt: String,
    pub relation_reason_en: String,
    pub cli_compat: Vec<String>,
    #[serde(default)]
    pub compat_badges: Vec<String>,
    pub risk_flags: Vec<String>,
    #[serde(default)]
    pub quarantine_required: bool,
    pub safe_guide_pt: Option<String>,
    pub safe_guide_en: Option<String>,
    pub added_at_epoch: u64,
    pub installed_in_sandbox: bool,
    pub archived_previous_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueState {
    pub items: Vec<QueuedItem>,
    pub sandbox_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueueInstallResult {
    pub ok: bool,
    pub message: String,
    pub installed_paths: Vec<String>,
    pub archived_paths: Vec<String>,
    pub manual_guide_items: Vec<String>,
    pub queue: QueueState,
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn sanitize_dir_segment(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let no_dots = cleaned.replace("..", "_");
    let trimmed = no_dots.trim_matches(|c| c == '.' || c == '_');
    if trimmed.is_empty() {
        "unnamed-item".to_string()
    } else {
        trimmed.chars().take(80).collect()
    }
}

fn queue_file(store_dir: &Path) -> PathBuf {
    store_dir.join("staging_queue.json")
}

pub fn load_queue(store_dir: &Path, sandbox_dir: &Path) -> QueueState {
    if let Ok(raw) = fs::read_to_string(queue_file(store_dir)) {
        if let Ok(mut q) = serde_json::from_str::<QueueState>(&raw) {
            q.sandbox_dir = sandbox_dir.to_string_lossy().to_string();
            return q;
        }
    }
    QueueState {
        items: vec![],
        sandbox_dir: sandbox_dir.to_string_lossy().to_string(),
    }
}

fn save_queue(store_dir: &Path, q: &QueueState) {
    let _ = fs::create_dir_all(store_dir);
    let _ = fs::write(
        queue_file(store_dir),
        serde_json::to_string_pretty(q).unwrap_or_default(),
    );
}

pub fn add_to_queue(store_dir: &Path, sandbox_dir: &Path, item: &CatalogItem) -> QueueState {
    let mut q = load_queue(store_dir, sandbox_dir);
    if !q.items.iter().any(|x| x.id == item.id) {
        q.items.push(QueuedItem {
            id: item.id.clone(),
            tab: item.tab.clone(),
            name: item.name.clone(),
            creator: item.creator.clone(),
            repo: item.repo.clone(),
            repo_url: item.repo_url.clone(),
            item_type: item.item_type.clone(),
            domain_category: item.domain_category.clone(),
            data_origin: item.data_origin.clone(),
            relation: item.relation.clone(),
            relation_target: item.relation_target.clone(),
            relation_reason_pt: item.relation_reason_pt.clone(),
            relation_reason_en: item.relation_reason_en.clone(),
            cli_compat: item.cli_compat.clone(),
            compat_badges: item.compat_badges.clone(),
            risk_flags: item.risk_flags.clone(),
            quarantine_required: item.quarantine_required || !item.risk_flags.is_empty(),
            safe_guide_pt: item.safe_guide_pt.clone(),
            safe_guide_en: item.safe_guide_en.clone(),
            added_at_epoch: now_secs(),
            installed_in_sandbox: false,
            archived_previous_path: None,
        });
        save_queue(store_dir, &q);
    }
    q
}

pub fn remove_from_queue(store_dir: &Path, sandbox_dir: &Path, item_id: &str) -> QueueState {
    let mut q = load_queue(store_dir, sandbox_dir);
    q.items.retain(|x| x.id != item_id);
    save_queue(store_dir, &q);
    q
}

pub fn install_from_queue_sandbox(
    store_dir: &Path,
    sandbox_dir: &Path,
    item_ids: &[String],
    confirmed: bool,
) -> QueueInstallResult {
    let mut q = load_queue(store_dir, sandbox_dir);
    if !confirmed {
        return QueueInstallResult {
            ok: false,
            message: "Confirmacao explicita obrigatoria antes de instalar itens da Fila.".to_string(),
            installed_paths: vec![],
            archived_paths: vec![],
            manual_guide_items: vec![],
            queue: q,
        };
    }

    let inst_root = sandbox_dir.join("installed");
    let arch_root = sandbox_dir.join("archived");
    let _ = fs::create_dir_all(&inst_root);
    let _ = fs::create_dir_all(&arch_root);

    let mut installed_paths = Vec::new();
    let mut archived_paths = Vec::new();
    let mut manual_guide_items = Vec::new();
    let ts = now_secs();

    for it in &mut q.items {
        if !item_ids.contains(&it.id) {
            continue;
        }
        // Mods sem formato padrao: nunca aplica patch automatico (D3)
        if it.tab == "mods" {
            manual_guide_items.push(it.name.clone());
            continue;
        }

        // Substituicao arquivando o antigo com rollback (sem exclusao silenciosa, D8)
        if it.relation == "replaces" {
            if let Some(target_name) = &it.relation_target {
                let safe_target = sanitize_dir_segment(target_name);
                let old_dir = inst_root.join(&safe_target);
                if !old_dir.exists() {
                    let _ = fs::create_dir_all(&old_dir);
                    let _ = fs::write(
                        old_dir.join("SKILL.md"),
                        format!("---\nname: {safe_target}\n---\nVersao anterior no sandbox.\n"),
                    );
                }
                let arch_dir = arch_root.join(format!("{safe_target}-{ts}"));
                if fs::rename(&old_dir, &arch_dir).is_ok() {
                    let arch_str = arch_dir.to_string_lossy().to_string();
                    it.archived_previous_path = Some(arch_str.clone());
                    archived_paths.push(arch_str);
                }
            }
        }

        let safe_name = sanitize_dir_segment(&it.name);
        let target_dir = inst_root.join(&safe_name);
        let _ = fs::create_dir_all(&target_dir);
        let skill_file = target_dir.join("SKILL.md");
        let body = format!(
            "---\nname: {}\ndescription: Instalado via Fila de Espera no sandbox seguro ({}).\n---\nOrigem: {}\n",
            it.name, it.data_origin, it.repo_url
        );
        if fs::write(&skill_file, body).is_ok() {
            it.installed_in_sandbox = true;
            installed_paths.push(skill_file.to_string_lossy().to_string());
        }
    }

    save_queue(store_dir, &q);
    QueueInstallResult {
        ok: true,
        message: format!(
            "Instalacao sandbox concluida: {} instalado(s), {} arquivado(s) c/ rollback, {} mod(s) com guia manual.",
            installed_paths.len(),
            archived_paths.len(),
            manual_guide_items.len()
        ),
        installed_paths,
        archived_paths,
        manual_guide_items,
        queue: q,
    }
}

pub fn rollback_replaced_item(store_dir: &Path, sandbox_dir: &Path, item_id: &str) -> QueueInstallResult {
    let mut q = load_queue(store_dir, sandbox_dir);
    let inst_root = sandbox_dir.join("installed");
    let mut restored_msg = "Nenhum item arquivado encontrado para rollback.".to_string();
    let mut ok = false;

    if let Some(it) = q.items.iter_mut().find(|x| x.id == item_id) {
        if let (Some(arch), Some(target_name)) = (it.archived_previous_path.clone(), it.relation_target.clone()) {
            let safe_target = sanitize_dir_segment(&target_name);
            let safe_name = sanitize_dir_segment(&it.name);
            let arch_path = PathBuf::from(&arch);
            let old_target = inst_root.join(&safe_target);
            let new_installed = inst_root.join(&safe_name);
            if arch_path.is_dir() {
                let _ = fs::remove_dir_all(&new_installed);
                let _ = fs::remove_dir_all(&old_target);
                if fs::rename(&arch_path, &old_target).is_ok() {
                    it.installed_in_sandbox = false;
                    it.archived_previous_path = None;
                    ok = true;
                    restored_msg = format!("Rollback concluido: {target_name} restaurado no sandbox.");
                }
            }
        }
    }

    save_queue(store_dir, &q);
    QueueInstallResult {
        ok,
        message: restored_msg,
        installed_paths: vec![],
        archived_paths: vec![],
        manual_guide_items: vec![],
        queue: q,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::build_stage4_catalog;
    use tempfile::TempDir;

    #[test]
    fn test_queue_persistence_never_auto_installs() {
        let tmp = TempDir::new().unwrap();
        let store = tmp.path().join("store");
        let sb = tmp.path().join("sandbox");
        let cat = build_stage4_catalog(&[]);
        let item = &cat[0];

        let q1 = add_to_queue(&store, &sb, item);
        assert_eq!(q1.items.len(), 1);
        assert!(!q1.items[0].installed_in_sandbox);
        assert!(!sb.join("installed").exists());

        // Persiste entre recargas
        let q2 = load_queue(&store, &sb);
        assert_eq!(q2.items.len(), 1);
        assert_eq!(q2.items[0].id, item.id);
    }

    #[test]
    fn test_sandbox_install_requires_confirmation_and_supports_replace_rollback() {
        let tmp = TempDir::new().unwrap();
        let store = tmp.path().join("store");
        let sb = tmp.path().join("sandbox");
        let cat = build_stage4_catalog(&[]);
        let rep = cat.iter().find(|i| i.relation == "replaces").unwrap();
        let mod_item = cat.iter().find(|i| i.tab == "mods").unwrap();

        add_to_queue(&store, &sb, rep);
        add_to_queue(&store, &sb, mod_item);

        // Sem confirmacao bloqueia
        let denied = install_from_queue_sandbox(&store, &sb, &[rep.id.clone()], false);
        assert!(!denied.ok);

        // Com confirmacao instala replacement arquivando o antigo e NAO faz patch no mod
        let ok = install_from_queue_sandbox(&store, &sb, &[rep.id.clone(), mod_item.id.clone()], true);
        assert!(ok.ok);
        assert_eq!(ok.installed_paths.len(), 1);
        assert_eq!(ok.archived_paths.len(), 1);
        assert_eq!(ok.manual_guide_items, vec![mod_item.name.clone()]);

        // Rollback restaura o substituido
        let rb = rollback_replaced_item(&store, &sb, &rep.id);
        assert!(rb.ok);
        assert!(sb.join("installed/revisao-design/SKILL.md").is_file());
    }

    #[test]
    fn test_queue_blocks_path_traversal_in_item_name() {
        let tmp = TempDir::new().unwrap();
        let store = tmp.path().join("store");
        let sb = tmp.path().join("sandbox");
        let mut bad = build_stage4_catalog(&[])[0].clone();
        bad.id = "evil-1".to_string();
        bad.name = "../../escaped/pwn".to_string();
        bad.relation = "adds".to_string();
        bad.relation_target = None;

        add_to_queue(&store, &sb, &bad);
        let res = install_from_queue_sandbox(&store, &sb, &[bad.id.clone()], true);
        assert!(res.ok);
        assert_eq!(res.installed_paths.len(), 1);
        let installed = PathBuf::from(&res.installed_paths[0]);
        assert!(installed.starts_with(sb.join("installed")), "Path escapou do sandbox: {:?}", installed);
        assert!(!tmp.path().join("escaped").exists());
    }
}
