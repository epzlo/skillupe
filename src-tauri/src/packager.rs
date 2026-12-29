use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectedSkillRef {
    pub name: String,
    pub source: String,
    pub version: Option<String>,
    pub description: String,
    pub required_mcp: Option<String>,
    pub optional_plugin: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrerequisiteItem {
    pub name: String,
    pub kind: String,
    pub required: bool,
    pub installed: bool,
    pub compatible: bool,
    pub by_skills: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageRequest {
    pub package_name: String,
    pub cli: String,
    pub scope: String,
    pub workspace_root: Option<String>,
    pub skills: Vec<SelectedSkillRef>,
    pub ack_missing_mcp: bool,
    pub hook_active: bool,
    pub codex_legacy_slash: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackagePreview {
    pub valid: bool,
    pub validation_errors: Vec<String>,
    pub target_path: String,
    pub scope_supported: bool,
    pub compatibility_note: String,
    pub collision_exists: bool,
    pub homonym_paths: Vec<String>,
    pub precedence_note: String,
    pub prerequisites: Vec<PrerequisiteItem>,
    pub missing_required_mcp: bool,
    pub secret_blocked: bool,
    pub markdown: String,
    pub activation_command: String,
    pub activation_mention: String,
    pub stop_phrase: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageWriteResult {
    pub ok: bool,
    pub status: String, // "draft" | "generated_pending" | "ready"
    pub target_path: String,
    pub backup_path: Option<String>,
    pub verified: bool,
    pub pending_reasons: Vec<String>,
    pub error: Option<String>,
    pub activation_command: String,
    pub activation_mention: String,
    pub stop_phrase: String,
}

pub fn validate_package_name(name: &str) -> Result<(), String> {
    if name.len() < 2 || name.len() > 63 {
        return Err("Nome do pacote deve ter entre 2 e 63 caracteres.".to_string());
    }
    if name.contains("..") || name.contains('/') || name.contains('\\') {
        return Err("Nome do pacote nao pode conter separadores de caminho.".to_string());
    }
    let bytes = name.as_bytes();
    if !bytes[0].is_ascii_lowercase() && !bytes[0].is_ascii_digit() {
        return Err("Nome deve comecar com letra minuscula ou digito.".to_string());
    }
    if !bytes.iter().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-') {
        return Err("Use apenas letras minusculas, digitos e hifen (-).".to_string());
    }
    if name.ends_with('-') || name.contains("--") {
        return Err("Nome nao pode terminar com hifen nem conter hifens duplos.".to_string());
    }
    Ok(())
}

pub fn contains_secret_pattern(text: &str) -> bool {
    let lower = text.to_lowercase();
    let markers = [
        "sk-",
        "ghp_",
        "gho_",
        "github_pat_",
        "aiza",
        "akia",
        "-----begin private key-----",
        "-----begin rsa private key-----",
        "-----begin openssh private key-----",
        "xoxb-",
        "xoxp-",
    ];
    if markers.iter().any(|m| lower.contains(m)) {
        return true;
    }
    for line in lower.lines() {
        if (line.contains("api_key=") || line.contains("apikey=") || line.contains("bearer "))
            && line.len() > 24
        {
            return true;
        }
    }
    false
}

pub fn resolve_target_path(
    home: &Path,
    cli: &str,
    scope: &str,
    workspace_root: Option<&Path>,
    pack_name: &str,
) -> (PathBuf, bool, String) {
    match cli {
        "claude" => {
            if scope == "workspace" {
                let ws = workspace_root.unwrap_or_else(|| Path::new("."));
                (
                    ws.join(".claude/skills").join(pack_name).join("SKILL.md"),
                    true,
                    "Suporte completo comprovado (Claude Code workspace .claude/skills).".to_string(),
                )
            } else {
                (
                    home.join(".claude/skills").join(pack_name).join("SKILL.md"),
                    true,
                    "Suporte completo comprovado (Claude Code global ~/.claude/skills).".to_string(),
                )
            }
        }
        "agy" => {
            if scope == "workspace" {
                let ws = workspace_root.unwrap_or_else(|| Path::new("."));
                (
                    ws.join(".agents/skills").join(pack_name).join("SKILL.md"),
                    true,
                    "Suporte completo comprovado (Antigravity workspace .agents/skills).".to_string(),
                )
            } else {
                (
                    home.join(".gemini/config/skills").join(pack_name).join("SKILL.md"),
                    true,
                    "Suporte completo comprovado (Antigravity global ~/.gemini/config/skills).".to_string(),
                )
            }
        }
        "codex" => {
            if scope == "workspace" {
                let ws = workspace_root.unwrap_or_else(|| Path::new("."));
                (
                    ws.join(".agents/skills").join(pack_name).join("SKILL.md"),
                    true,
                    "Suporte completo comprovado (Codex REPO .agents/skills).".to_string(),
                )
            } else {
                (
                    home.join(".agents/skills").join(pack_name).join("SKILL.md"),
                    true,
                    "Suporte completo comprovado (Codex USER ~/.agents/skills).".to_string(),
                )
            }
        }
        _ => {
            if scope == "workspace" {
                (
                    home.join(".agents/skills").join(pack_name).join("SKILL.md"),
                    false,
                    "Perfil generico .agents/skills: escopo de workspace nao comprovado; gravacao limitada ao destino padrao.".to_string(),
                )
            } else {
                (
                    home.join(".agents/skills").join(pack_name).join("SKILL.md"),
                    true,
                    "Perfil generico .agents/skills: gera apenas SKILL.md; persistencia pos-compactacao depende do cliente.".to_string(),
                )
            }
        }
    }
}

fn detect_installed_mcps(home: &Path, cli: &str) -> Vec<String> {
    let mut found = Vec::new();
    let candidates: Vec<PathBuf> = match cli {
        "claude" => vec![home.join(".claude.json"), home.join(".claude/settings.json")],
        "agy" => vec![
            home.join(".gemini/antigravity-cli/mcp_config.json"),
            home.join(".gemini/config/mcp_config.json"),
        ],
        "codex" => vec![home.join(".codex/config.toml")],
        _ => vec![],
    };

    for path in candidates {
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        if path.extension().and_then(|e| e.to_str()) == Some("json") {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(obj) = v.get("mcpServers").and_then(|m| m.as_object()) {
                    for k in obj.keys() {
                        if !found.contains(k) {
                            found.push(k.clone());
                        }
                    }
                }
            }
        } else {
            // TOML simples: [mcp_servers.<nome>]
            for line in raw.lines() {
                let t = line.trim();
                if let Some(rest) = t.strip_prefix("[mcp_servers.") {
                    if let Some(name) = rest.strip_suffix(']') {
                        let clean = name.split('.').next().unwrap_or(name).trim_matches('"').to_string();
                        if !clean.is_empty() && !found.contains(&clean) {
                            found.push(clean);
                        }
                    }
                }
            }
        }
    }
    found
}

fn build_prerequisites(home: &Path, cli: &str, skills: &[SelectedSkillRef]) -> Vec<PrerequisiteItem> {
    let installed_mcps = detect_installed_mcps(home, cli);
    let mut items: Vec<PrerequisiteItem> = Vec::new();

    for sk in skills {
        if let Some(mcp) = &sk.required_mcp {
            if !mcp.trim().is_empty() {
                if let Some(existing) = items.iter_mut().find(|i| i.name == *mcp && i.kind == "mcp") {
                    existing.by_skills.push(sk.name.clone());
                } else {
                    let inst = installed_mcps.iter().any(|m| m.to_lowercase().contains(&mcp.to_lowercase()));
                    items.push(PrerequisiteItem {
                        name: mcp.clone(),
                        kind: "mcp".to_string(),
                        required: true,
                        installed: inst,
                        compatible: cli != "generic",
                        by_skills: vec![sk.name.clone()],
                    });
                }
            }
        }
        if let Some(plg) = &sk.optional_plugin {
            if !plg.trim().is_empty() {
                if let Some(existing) = items.iter_mut().find(|i| i.name == *plg && i.kind == "plugin") {
                    existing.by_skills.push(sk.name.clone());
                } else {
                    items.push(PrerequisiteItem {
                        name: plg.clone(),
                        kind: "plugin".to_string(),
                        required: false,
                        installed: false,
                        compatible: cli != "generic",
                        by_skills: vec![sk.name.clone()],
                    });
                }
            }
        }
    }
    items
}

fn find_homonyms(home: &Path, pack_name: &str, target_path: &Path) -> Vec<String> {
    let roots = [
        home.join(".claude/skills"),
        home.join(".gemini/config/skills"),
        home.join(".gemini/antigravity-cli/skills"),
        home.join(".agents/skills"),
        home.join(".codex/skills"),
    ];
    let target_canon = fs::canonicalize(target_path).unwrap_or_else(|_| target_path.to_path_buf());
    let mut out = Vec::new();
    for r in roots {
        let cand = r.join(pack_name).join("SKILL.md");
        if cand.is_file() {
            let cand_canon = fs::canonicalize(&cand).unwrap_or_else(|_| cand.clone());
            if cand_canon != target_canon {
                out.push(cand.to_string_lossy().to_string());
            }
        }
    }
    out
}

pub fn build_markdown(req: &PackageRequest, prereqs: &[PrerequisiteItem]) -> (String, String, String, String) {
    let skill_names: Vec<&str> = req.skills.iter().map(|s| s.name.as_str()).collect();
    let (act_cmd, act_mention) = match req.cli.as_str() {
        "claude" | "agy" => (
            format!("/{}", req.package_name),
            format!("use o pacote {}", req.package_name),
        ),
        "codex" => {
            if req.codex_legacy_slash {
                (
                    format!("${} (oficial) ou /{} (legado opcional)", req.package_name, req.package_name),
                    format!("use o pacote {}", req.package_name),
                )
            } else {
                (
                    format!("${}", req.package_name),
                    format!("use o pacote {}", req.package_name),
                )
            }
        }
        _ => (
            format!("mencao: {}", req.package_name),
            format!("use o pacote {}", req.package_name),
        ),
    };
    let stop_phrase = format!("pare de usar o pacote {}", req.package_name);

    let mut manifest_lines = String::new();
    for s in &req.skills {
        let ver = s.version.as_deref().unwrap_or("local/unversioned");
        manifest_lines.push_str(&format!(
            "- `{}` (origem: `{}`, versao: `{}`): {}\n",
            s.name, s.source, ver, s.description
        ));
    }

    let mut prereq_lines = String::new();
    if prereqs.is_empty() {
        prereq_lines.push_str("- Nenhum pre-requisito externo declarado.\n");
    } else {
        for p in prereqs {
            let level = if p.required { "obrigatorio" } else { "opcional" };
            let st = if p.installed { "detectado" } else { "ausente" };
            prereq_lines.push_str(&format!(
                "- `{}` ({}, {}, estado: {})\n",
                p.name, p.kind, level, st
            ));
        }
    }

    let md = format!(
        "---\n\
name: {name}\n\
description: Pacote de skills Skillupe ({count} skills) para uso conjunto continuo na sessao.\n\
---\n\n\
# Pacote de Skills: {name}\n\n\
Este arquivo define um **pacote orquestrador de skills** gerado pelo Skillupe.\n\n\
## Regra de Sessao (Uso Conjunto Continuo)\n\
1. Ao ativar este pacote uma unica vez (`{act_cmd}` ou mencao \"{act_mention}\"), aplique **todas as {count} skills selecionadas juntas** ({joined}) em todos os proximos pedidos desta sessao.\n\
2. Mantenha todas as skills do pacote ativas em conjunto durante toda a sessao ate o usuario pedir explicitamente para parar (ex.: \"{stop_phrase}\").\n\
3. Ao receber pedido explicito de parada, encerre imediatamente o uso continuo deste pacote.\n\n\
## Manifesto de Skills ({count})\n\
{manifest}\n\
## Pre-requisitos Declarados\n\
{prereqs}\n\
## Seguranca\n\
- Nenhum segredo ou chave de API deve ser gravado neste arquivo ou em logs.\n",
        name = req.package_name,
        count = req.skills.len(),
        act_cmd = act_cmd,
        act_mention = act_mention,
        joined = skill_names.join(", "),
        stop_phrase = stop_phrase,
        manifest = manifest_lines,
        prereqs = prereq_lines
    );

    (md, act_cmd, act_mention, stop_phrase)
}

pub fn preview_package(home: &Path, req: &PackageRequest) -> PackagePreview {
    let mut errors = Vec::new();
    if let Err(e) = validate_package_name(&req.package_name) {
        errors.push(e);
    }
    if req.skills.is_empty() {
        errors.push("Inclua ao menos 1 skill no pacote.".to_string());
    }

    let ws_path = req
        .workspace_root
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from);
    let (target_buf, scope_supported, compatibility_note) =
        resolve_target_path(home, &req.cli, &req.scope, ws_path.as_deref(), &req.package_name);
    if !scope_supported {
        errors.push("Escopo escolhido nao comprovado para o CLI selecionado.".to_string());
    }

    let prereqs = build_prerequisites(home, &req.cli, &req.skills);
    let missing_required_mcp = prereqs.iter().any(|p| p.required && !p.installed);
    let (markdown, activation_command, activation_mention, stop_phrase) =
        build_markdown(req, &prereqs);

    let secret_blocked = contains_secret_pattern(&markdown)
        || contains_secret_pattern(&req.package_name)
        || req
            .skills
            .iter()
            .any(|s| contains_secret_pattern(&s.description) || contains_secret_pattern(&s.source));
    if secret_blocked {
        errors.push("Conteudo bloqueado: padrao de segredo ou chave de API detectado.".to_string());
    }

    let collision_exists = target_buf.is_file();
    let homonym_paths = find_homonyms(home, &req.package_name, &target_buf);
    let precedence_note = if req.scope == "workspace" {
        "Escopo de workspace tem precedencia sobre o escopo global dentro deste projeto.".to_string()
    } else {
        "Escopo global vale para todas as sessoes do CLI sem sobrescrever skills de workspace.".to_string()
    };

    PackagePreview {
        valid: errors.is_empty(),
        validation_errors: errors,
        target_path: target_buf.to_string_lossy().to_string(),
        scope_supported,
        compatibility_note,
        collision_exists,
        homonym_paths,
        precedence_note,
        prerequisites: prereqs,
        missing_required_mcp,
        secret_blocked,
        markdown,
        activation_command,
        activation_mention,
        stop_phrase,
    }
}

pub fn write_package_atomic(home: &Path, req: &PackageRequest) -> PackageWriteResult {
    let prev = preview_package(home, req);
    if !prev.valid {
        return PackageWriteResult {
            ok: false,
            status: "draft".to_string(),
            target_path: prev.target_path,
            backup_path: None,
            verified: false,
            pending_reasons: vec![],
            error: Some(prev.validation_errors.join(" ")),
            activation_command: prev.activation_command,
            activation_mention: prev.activation_mention,
            stop_phrase: prev.stop_phrase,
        };
    }

    if prev.missing_required_mcp && !req.ack_missing_mcp {
        return PackageWriteResult {
            ok: false,
            status: "draft".to_string(),
            target_path: prev.target_path,
            backup_path: None,
            verified: false,
            pending_reasons: vec!["Pre-requisito MCP obrigatorio ausente sem ciencia confirmada.".to_string()],
            error: Some("Confirme ciencia do MCP obrigatorio ausente antes de gravar.".to_string()),
            activation_command: prev.activation_command,
            activation_mention: prev.activation_mention,
            stop_phrase: prev.stop_phrase,
        };
    }

    let target = PathBuf::from(&prev.target_path);
    if let Some(parent) = target.parent() {
        if let Err(e) = fs::create_dir_all(parent) {
            return PackageWriteResult {
                ok: false,
                status: "draft".to_string(),
                target_path: prev.target_path,
                backup_path: None,
                verified: false,
                pending_reasons: vec![],
                error: Some(format!("Falha ao criar diretorio de destino: {e}")),
                activation_command: prev.activation_command,
                activation_mention: prev.activation_mention,
                stop_phrase: prev.stop_phrase,
            };
        }
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let mut backup_path: Option<String> = None;
    if target.is_file() {
        let bak = target.with_file_name(format!("SKILL.md.bak.{ts}"));
        if let Err(e) = fs::copy(&target, &bak) {
            return PackageWriteResult {
                ok: false,
                status: "draft".to_string(),
                target_path: prev.target_path,
                backup_path: None,
                verified: false,
                pending_reasons: vec![],
                error: Some(format!("Falha ao criar backup antes de sobrescrever: {e}")),
                activation_command: prev.activation_command,
                activation_mention: prev.activation_mention,
                stop_phrase: prev.stop_phrase,
            };
        }
        backup_path = Some(bak.to_string_lossy().to_string());
    }

    let tmp_file = target.with_file_name(format!(".SKILL.md.tmp.{}.{ts}", std::process::id()));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = fs::File::create(&tmp_file)?;
        f.write_all(prev.markdown.as_bytes())?;
        f.sync_all()?;
        fs::rename(&tmp_file, &target)?;
        Ok(())
    })();

    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_file);
        return PackageWriteResult {
            ok: false,
            status: "draft".to_string(),
            target_path: prev.target_path,
            backup_path,
            verified: false,
            pending_reasons: vec![],
            error: Some(format!("Falha na gravacao atomica: {e}")),
            activation_command: prev.activation_command,
            activation_mention: prev.activation_mention,
            stop_phrase: prev.stop_phrase,
        };
    }

    let verified = fs::read_to_string(&target)
        .map(|disk| disk == prev.markdown)
        .unwrap_or(false);

    let mut pending_reasons = Vec::new();
    if prev.missing_required_mcp {
        pending_reasons.push("MCP obrigatorio ausente no CLI alvo.".to_string());
    }
    if req.cli == "generic" {
        pending_reasons.push("Perfil generico .agents/skills: persistencia pos-compactacao nao assegurada.".to_string());
    } else if !req.hook_active {
        pending_reasons.push("Hook leve de sessao inativo neste CLI.".to_string());
    }

    let status = if !verified {
        "draft"
    } else if !pending_reasons.is_empty() {
        "generated_pending"
    } else {
        "ready"
    };

    PackageWriteResult {
        ok: verified,
        status: status.to_string(),
        target_path: prev.target_path,
        backup_path,
        verified,
        pending_reasons,
        error: if verified { None } else { Some("Falha na verificacao pos-gravacao.".to_string()) },
        activation_command: prev.activation_command,
        activation_mention: prev.activation_mention,
        stop_phrase: prev.stop_phrase,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn sample_skill(name: &str, mcp: Option<&str>) -> SelectedSkillRef {
        SelectedSkillRef {
            name: name.to_string(),
            source: "local/autoral".to_string(),
            version: Some("1.0.0".to_string()),
            description: "Skill de teste".to_string(),
            required_mcp: mcp.map(|s| s.to_string()),
            optional_plugin: None,
        }
    }

    #[test]
    fn test_invalid_package_names_rejected() {
        assert!(validate_package_name("a").is_err());
        assert!(validate_package_name("PacoteSite").is_err());
        assert!(validate_package_name("../escape").is_err());
        assert!(validate_package_name("meu--pack").is_err());
        assert!(validate_package_name("pacote-site-completo").is_ok());
    }

    #[test]
    fn test_secret_pattern_is_blocked() {
        let tmp = TempDir::new().unwrap();
        let mut sk = sample_skill("frontend-design", None);
        sk.description = format!("Token teste {}{}", "ghp_", "00000000000000000000");
        let req = PackageRequest {
            package_name: "pacote-seguro".to_string(),
            cli: "claude".to_string(),
            scope: "global".to_string(),
            workspace_root: None,
            skills: vec![sk],
            ack_missing_mcp: false,
            hook_active: true,
            codex_legacy_slash: false,
        };
        let prev = preview_package(tmp.path(), &req);
        assert!(prev.secret_blocked);
        assert!(!prev.valid);
        let res = write_package_atomic(tmp.path(), &req);
        assert!(!res.ok);
    }

    #[test]
    fn test_atomic_write_backup_collision_and_homonym() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        // Homonima em outro CLI
        let other = home.join(".agents/skills/pacote-site/SKILL.md");
        fs::create_dir_all(other.parent().unwrap()).unwrap();
        fs::write(&other, "old other cli").unwrap();

        let req = PackageRequest {
            package_name: "pacote-site".to_string(),
            cli: "claude".to_string(),
            scope: "global".to_string(),
            workspace_root: None,
            skills: vec![sample_skill("frontend-design", None), sample_skill("revisao-design", None)],
            ack_missing_mcp: false,
            hook_active: true,
            codex_legacy_slash: false,
        };

        let prev1 = preview_package(home, &req);
        assert!(prev1.valid);
        assert!(!prev1.collision_exists);
        assert_eq!(prev1.homonym_paths.len(), 1);

        let w1 = write_package_atomic(home, &req);
        assert!(w1.ok);
        assert!(w1.verified);
        assert_eq!(w1.status, "ready");
        assert!(w1.backup_path.is_none());

        // Segunda gravacao cria backup e marca colisao
        let prev2 = preview_package(home, &req);
        assert!(prev2.collision_exists);
        let w2 = write_package_atomic(home, &req);
        assert!(w2.ok);
        assert!(w2.backup_path.is_some());
        assert!(PathBuf::from(w2.backup_path.unwrap()).is_file());
    }

    #[test]
    fn test_missing_mcp_requires_ack_and_produces_generated_pending() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        let mut req = PackageRequest {
            package_name: "pacote-mcp".to_string(),
            cli: "agy".to_string(),
            scope: "global".to_string(),
            workspace_root: None,
            skills: vec![sample_skill("cookie-debugging", Some("chrome-devtools"))],
            ack_missing_mcp: false,
            hook_active: true,
            codex_legacy_slash: false,
        };

        let blocked = write_package_atomic(home, &req);
        assert!(!blocked.ok);
        assert_eq!(blocked.status, "draft");

        req.ack_missing_mcp = true;
        let pending = write_package_atomic(home, &req);
        assert!(pending.ok);
        assert!(pending.verified);
        assert_eq!(pending.status, "generated_pending");
        assert!(!pending.pending_reasons.is_empty());
    }

    #[test]
    fn test_generic_scope_workspace_rejected_and_codex_syntax() {
        let tmp = TempDir::new().unwrap();
        let req_gen = PackageRequest {
            package_name: "pacote-gen".to_string(),
            cli: "generic".to_string(),
            scope: "workspace".to_string(),
            workspace_root: Some(tmp.path().to_string_lossy().to_string()),
            skills: vec![sample_skill("frontend-design", None)],
            ack_missing_mcp: false,
            hook_active: false,
            codex_legacy_slash: false,
        };
        let p_gen = preview_package(tmp.path(), &req_gen);
        assert!(!p_gen.scope_supported);
        assert!(!p_gen.valid);

        let req_codex = PackageRequest {
            package_name: "pacote-codex".to_string(),
            cli: "codex".to_string(),
            scope: "global".to_string(),
            workspace_root: None,
            skills: vec![sample_skill("frontend-design", None)],
            ack_missing_mcp: false,
            hook_active: false,
            codex_legacy_slash: false,
        };
        let p_codex = preview_package(tmp.path(), &req_codex);
        assert!(p_codex.valid);
        assert_eq!(p_codex.activation_command, "$pacote-codex");
    }
}
