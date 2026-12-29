use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const SKILLUPE_HOOK_KEY: &str = "skillupe-pack-session";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookStatus {
    pub cli: String,
    pub supported: bool,
    pub installed: bool,
    pub config_path: String,
    pub hook_script_path: String,
    pub permissions_summary: String,
    pub active_sessions: usize,
    pub orphan_sessions: usize,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookActionResult {
    pub ok: bool,
    pub message: String,
    pub status: HookStatus,
}

fn hook_script_content(state_file: &Path) -> String {
    format!(
        "#!/usr/bin/env python3\n\
import json, os, sys, time\n\
STATE = {state:?}\n\
os.makedirs(os.path.dirname(STATE), exist_ok=True)\n\
raw = sys.stdin.read()\n\
try:\n\
    ev = json.loads(raw) if raw.strip() else {{}}\n\
except Exception:\n\
    ev = {{}}\n\
sid = str(ev.get('session_id') or ev.get('conversation_id') or '').strip()\n\
prompt = str(ev.get('prompt') or ev.get('user_prompt') or '').strip()\n\
if not sid:\n\
    sys.exit(0)\n\
st = {{}}\n\
if os.path.exists(STATE):\n\
    try:\n\
        st = json.load(open(STATE, encoding='utf-8'))\n\
    except Exception:\n\
        st = {{}}\n\
low = prompt.lower()\n\
if 'pare de usar o pacote' in low or 'stop using bundle' in low:\n\
    if sid in st:\n\
        st.pop(sid, None)\n\
        json.dump(st, open(STATE, 'w', encoding='utf-8'))\n\
        print(json.dumps({{'additionalContext': '[Skillupe] Pacote encerrado nesta sessao.'}}))\n\
    sys.exit(0)\n\
active = st.get(sid)\n\
if isinstance(active, dict) and active.get('pack'):\n\
    active['updated_at'] = int(time.time())\n\
    json.dump(st, open(STATE, 'w', encoding='utf-8'))\n\
    print(json.dumps({{'additionalContext': f\"[Skillupe] Pacote ativo nesta sessao: {{active['pack']}}. Mantenha todas as skills do pacote juntas ate pedido explicito de parada.\"}}))\n",
        state = state_file.to_string_lossy()
    )
}

fn config_path_for_cli(home: &Path, cli: &str) -> Option<PathBuf> {
    match cli {
        "claude" => Some(home.join(".claude/settings.json")),
        "agy" => Some(home.join(".gemini/config/hooks.json")),
        "codex" => Some(home.join(".codex/hooks.json")),
        _ => None,
    }
}

fn state_paths(home: &Path) -> (PathBuf, PathBuf) {
    let base = home.join(".config/skillupe");
    (
        base.join("hooks/skillupe_session_hook.py"),
        base.join("sessions/active_sessions.json"),
    )
}

fn count_sessions(state_file: &Path, max_age_secs: u64) -> (usize, usize) {
    let Ok(raw) = fs::read_to_string(state_file) else {
        return (0, 0);
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return (0, 0);
    };
    let Some(map) = val.as_object() else {
        return (0, 0);
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut active = 0usize;
    let mut orphan = 0usize;
    for v in map.values() {
        let updated = v.get("updated_at").and_then(|x| x.as_u64()).unwrap_or(0);
        if now.saturating_sub(updated) > max_age_secs {
            orphan += 1;
        } else {
            active += 1;
        }
    }
    (active, orphan)
}

fn is_installed_in_config(cli: &str, cfg_path: &Path) -> bool {
    let Ok(raw) = fs::read_to_string(cfg_path) else {
        return false;
    };
    let Ok(v) = serde_json::from_str::<Value>(&raw) else {
        return false;
    };
    match cli {
        "claude" => raw.contains("skillupe_session_hook.py"),
        "agy" | "codex" => v.get(SKILLUPE_HOOK_KEY).is_some(),
        _ => false,
    }
}

pub fn get_hook_status(home: &Path, cli: &str) -> HookStatus {
    let (script_path, state_file) = state_paths(home);
    let (active_sessions, orphan_sessions) = count_sessions(&state_file, 24 * 3600);
    let Some(cfg_path) = config_path_for_cli(home, cli) else {
        return HookStatus {
            cli: cli.to_string(),
            supported: false,
            installed: false,
            config_path: "-".to_string(),
            hook_script_path: "-".to_string(),
            permissions_summary: "Perfil generico .agents/skills nao padroniza hooks de sessao.".to_string(),
            active_sessions,
            orphan_sessions,
            note: "Persistencia pos-compactacao depende do cliente.".to_string(),
        };
    };

    let installed = is_installed_in_config(cli, &cfg_path);
    HookStatus {
        cli: cli.to_string(),
        supported: true,
        installed,
        config_path: cfg_path.to_string_lossy().to_string(),
        hook_script_path: script_path.to_string_lossy().to_string(),
        permissions_summary: "Le apenas session_id e prompt do turno atual; grava estado somente em ~/.config/skillupe/sessions/; sem rede e sem segredos.".to_string(),
        active_sessions,
        orphan_sessions,
        note: "Instalar o hook no CLI e separado de ativar um pacote numa sessao. Comportamento alvo testavel (nao garantia absoluta).".to_string(),
    }
}

fn backup_if_exists(path: &Path) -> std::io::Result<()> {
    if path.is_file() {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let bak = path.with_file_name(format!(
            "{}.skillupe.bak.{ts}",
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        fs::copy(path, bak)?;
    }
    Ok(())
}

pub fn install_hook(home: &Path, cli: &str, consent_confirmed: bool) -> HookActionResult {
    let cur = get_hook_status(home, cli);
    if !cur.supported {
        return HookActionResult {
            ok: false,
            message: "Hook indisponivel para o perfil generico .agents/skills.".to_string(),
            status: cur,
        };
    }
    if !consent_confirmed {
        return HookActionResult {
            ok: false,
            message: "Consentimento explicito obrigatorio antes de alterar a configuracao do CLI.".to_string(),
            status: cur,
        };
    }

    let (script_path, state_file) = state_paths(home);
    if let Some(p) = script_path.parent() {
        if let Err(e) = fs::create_dir_all(p) {
            return HookActionResult {
                ok: false,
                message: format!("Falha ao criar pasta de hook: {e}"),
                status: cur,
            };
        }
    }
    if let Err(e) = fs::write(&script_path, hook_script_content(&state_file)) {
        return HookActionResult {
            ok: false,
            message: format!("Falha ao gravar script do hook: {e}"),
            status: cur,
        };
    }

    let cfg_path = config_path_for_cli(home, cli).unwrap();
    if let Some(p) = cfg_path.parent() {
        let _ = fs::create_dir_all(p);
    }
    let _ = backup_if_exists(&cfg_path);

    let mut root: Value = fs::read_to_string(&cfg_path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(|| json!({}));
    if !root.is_object() {
        root = json!({});
    }

    let cmd = format!("python3 {}", script_path.to_string_lossy());
    match cli {
        "claude" => {
            let hooks = root
                .as_object_mut()
                .unwrap()
                .entry("hooks")
                .or_insert_with(|| json!({}));
            if !hooks.is_object() {
                *hooks = json!({});
            }
            let arr = hooks
                .as_object_mut()
                .unwrap()
                .entry("UserPromptSubmit")
                .or_insert_with(|| json!([]));
            if let Some(list) = arr.as_array_mut() {
                let already = list
                    .iter()
                    .any(|item| item.to_string().contains("skillupe_session_hook.py"));
                if !already {
                    list.push(json!({
                        "hooks": [{ "type": "command", "command": cmd }]
                    }));
                }
            }
        }
        "agy" => {
            root.as_object_mut().unwrap().insert(
                SKILLUPE_HOOK_KEY.to_string(),
                json!({
                    "PreInvocation": [{
                        "hooks": [{ "type": "command", "command": cmd, "timeout": 10 }]
                    }]
                }),
            );
        }
        "codex" => {
            root.as_object_mut().unwrap().insert(
                SKILLUPE_HOOK_KEY.to_string(),
                json!({
                    "UserPromptSubmit": [{
                        "hooks": [{ "type": "command", "command": cmd, "timeout": 10 }]
                    }]
                }),
            );
        }
        _ => {}
    }

    if let Err(e) = fs::write(&cfg_path, serde_json::to_string_pretty(&root).unwrap()) {
        return HookActionResult {
            ok: false,
            message: format!("Falha ao gravar configuracao do hook: {e}"),
            status: get_hook_status(home, cli),
        };
    }

    HookActionResult {
        ok: true,
        message: format!("Hook leve do Skillupe instalado em {}.", cfg_path.to_string_lossy()),
        status: get_hook_status(home, cli),
    }
}

pub fn remove_hook(home: &Path, cli: &str) -> HookActionResult {
    let cur = get_hook_status(home, cli);
    if !cur.supported {
        return HookActionResult {
            ok: false,
            message: "Hook indisponivel neste perfil.".to_string(),
            status: cur,
        };
    }
    let cfg_path = config_path_for_cli(home, cli).unwrap();
    if !cfg_path.is_file() {
        return HookActionResult {
            ok: true,
            message: "Nenhum arquivo de configuracao encontrado; hook ja inativo.".to_string(),
            status: get_hook_status(home, cli),
        };
    }
    let _ = backup_if_exists(&cfg_path);
    let Ok(raw) = fs::read_to_string(&cfg_path) else {
        return HookActionResult {
            ok: false,
            message: "Falha ao ler configuracao do CLI.".to_string(),
            status: cur,
        };
    };
    let Ok(mut root) = serde_json::from_str::<Value>(&raw) else {
        return HookActionResult {
            ok: false,
            message: "JSON de configuracao invalido; remocao abortada sem alterar arquivo.".to_string(),
            status: cur,
        };
    };

    match cli {
        "claude" => {
            if let Some(arr) = root
                .get_mut("hooks")
                .and_then(|h| h.get_mut("UserPromptSubmit"))
                .and_then(|u| u.as_array_mut())
            {
                arr.retain(|item| !item.to_string().contains("skillupe_session_hook.py"));
            }
        }
        "agy" | "codex" => {
            if let Some(obj) = root.as_object_mut() {
                obj.remove(SKILLUPE_HOOK_KEY);
            }
        }
        _ => {}
    }

    if let Err(e) = fs::write(&cfg_path, serde_json::to_string_pretty(&root).unwrap()) {
        return HookActionResult {
            ok: false,
            message: format!("Falha ao salvar configuracao apos remover hook: {e}"),
            status: get_hook_status(home, cli),
        };
    }

    HookActionResult {
        ok: true,
        message: "Hook do Skillupe removido preservando seus demais hooks pessoais.".to_string(),
        status: get_hook_status(home, cli),
    }
}

pub fn cleanup_orphan_sessions(home: &Path, max_age_secs: u64) -> usize {
    let (_, state_file) = state_paths(home);
    let Ok(raw) = fs::read_to_string(&state_file) else {
        return 0;
    };
    let Ok(mut val) = serde_json::from_str::<Value>(&raw) else {
        return 0;
    };
    let Some(map) = val.as_object_mut() else {
        return 0;
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let before = map.len();
    map.retain(|_, v| {
        let updated = v.get("updated_at").and_then(|x| x.as_u64()).unwrap_or(0);
        now.saturating_sub(updated) <= max_age_secs
    });
    let removed = before.saturating_sub(map.len());
    if removed > 0 {
        let _ = fs::write(&state_file, serde_json::to_string_pretty(&val).unwrap());
    }
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_install_requires_consent_and_preserves_personal_hooks() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        let cfg = home.join(".claude/settings.json");
        fs::create_dir_all(cfg.parent().unwrap()).unwrap();
        fs::write(
            &cfg,
            r#"{"hooks":{"UserPromptSubmit":[{"hooks":[{"type":"command","command":"echo personal"}]}]}}"#,
        )
        .unwrap();

        let denied = install_hook(home, "claude", false);
        assert!(!denied.ok);
        assert!(!denied.status.installed);

        let ok = install_hook(home, "claude", true);
        assert!(ok.ok);
        assert!(ok.status.installed);
        let after_install = fs::read_to_string(&cfg).unwrap();
        assert!(after_install.contains("echo personal"));
        assert!(after_install.contains("skillupe_session_hook.py"));

        let rem = remove_hook(home, "claude");
        assert!(rem.ok);
        assert!(!rem.status.installed);
        let after_remove = fs::read_to_string(&cfg).unwrap();
        assert!(after_remove.contains("echo personal"));
        assert!(!after_remove.contains("skillupe_session_hook.py"));
    }

    #[test]
    fn test_cleanup_orphan_sessions_removes_only_expired() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        let (_, state_file) = state_paths(home);
        fs::create_dir_all(state_file.parent().unwrap()).unwrap();
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        let data = json!({
            "sess-old": { "pack": "site", "updated_at": now.saturating_sub(100_000) },
            "sess-fresh": { "pack": "site", "updated_at": now }
        });
        fs::write(&state_file, data.to_string()).unwrap();

        let removed = cleanup_orphan_sessions(home, 3600);
        assert_eq!(removed, 1);
        let left: Value = serde_json::from_str(&fs::read_to_string(&state_file).unwrap()).unwrap();
        assert!(left.get("sess-old").is_none());
        assert!(left.get("sess-fresh").is_some());
    }

    #[test]
    fn test_generic_cli_hook_unavailable() {
        let tmp = TempDir::new().unwrap();
        let st = get_hook_status(tmp.path(), "generic");
        assert!(!st.supported);
        let res = install_hook(tmp.path(), "generic", true);
        assert!(!res.ok);
    }
}
