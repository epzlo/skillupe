use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanRoot {
    pub path: PathBuf,
    pub display_path: String,
    pub clis: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExcludedRoot {
    pub path: PathBuf,
    pub display_path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootSummary {
    pub display_path: String,
    pub clis: Vec<String>,
    pub exists: bool,
    pub entries_found: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub source: String,
    pub is_local: bool,
    pub state: String,
    pub real_path: String,
    pub scanned_via: Vec<String>,
    pub clis: Vec<String>,
    pub deduplicated: bool,
    pub separate_copy: bool,
    pub target_in_excluded_root: bool,
    pub excluded_root_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryReport {
    pub entries: Vec<SkillEntry>,
    pub scanned_roots: Vec<RootSummary>,
    pub excluded_roots: Vec<String>,
    pub total_entries: usize,
    pub tracked_count: usize,
    pub local_count: usize,
    pub homonymous_count: usize,
    pub excluded_target_count: usize,
    pub scan_duration_ms: u128,
}

fn contract_home(path: &Path, home: &Path) -> String {
    if let Ok(rel) = path.strip_prefix(home) {
        if rel.as_os_str().is_empty() {
            "~".to_string()
        } else {
            format!("~/{}", rel.to_string_lossy())
        }
    } else {
        path.to_string_lossy().to_string()
    }
}

pub fn default_scan_roots(home: &Path) -> Vec<ScanRoot> {
    vec![
        ScanRoot {
            path: home.join(".claude/skills"),
            display_path: "~/.claude/skills".to_string(),
            clis: vec!["Claude Code".to_string()],
        },
        ScanRoot {
            path: home.join(".gemini/config/skills"),
            display_path: "~/.gemini/config/skills".to_string(),
            clis: vec!["Antigravity".to_string()],
        },
        ScanRoot {
            path: home.join(".gemini/antigravity-cli/skills"),
            display_path: "~/.gemini/antigravity-cli/skills".to_string(),
            clis: vec!["Antigravity".to_string()],
        },
        ScanRoot {
            path: home.join(".agents/skills"),
            display_path: "~/.agents/skills".to_string(),
            clis: vec!["Codex (USER)".to_string(), ".agents/skills".to_string()],
        },
        ScanRoot {
            path: home.join(".codex/skills"),
            display_path: "~/.codex/skills".to_string(),
            clis: vec!["Codex".to_string()],
        },
    ]
}

pub fn default_excluded_roots(home: &Path) -> Vec<ExcludedRoot> {
    vec![
        ExcludedRoot {
            path: home.join(".claude/plugins"),
            display_path: "~/.claude/plugins".to_string(),
            reason: "Raiz de plugins do Claude Code (fora da varredura recursiva da Etapa 1)".to_string(),
        },
        ExcludedRoot {
            path: home.join(".gemini/config/plugins"),
            display_path: "~/.gemini/config/plugins".to_string(),
            reason: "Raiz de plugins do Antigravity (fora da varredura recursiva da Etapa 1)".to_string(),
        },
        ExcludedRoot {
            path: home.join(".gemini/antigravity-cli/builtin/skills"),
            display_path: "~/.gemini/antigravity-cli/builtin/skills".to_string(),
            reason: "Skills embutidas do Antigravity (fora da varredura recursiva da Etapa 1)".to_string(),
        },
    ]
}

fn load_skill_lock(lock_path: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(raw) = fs::read_to_string(lock_path) else {
        return map;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return map;
    };
    if let Some(skills) = val.get("skills").and_then(|v| v.as_object()) {
        for (name, obj) in skills {
            if let Some(src) = obj
                .get("source")
                .or_else(|| obj.get("repo"))
                .and_then(|v| v.as_str())
            {
                map.insert(name.clone(), src.to_string());
            }
        }
    }
    map
}

fn detect_git_remote(dir: &Path) -> Option<String> {
    let git_cfg = dir.join(".git/config");
    let raw = fs::read_to_string(git_cfg).ok()?;
    for line in raw.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("url = ") {
            let clean = rest
                .trim()
                .trim_end_matches(".git")
                .replace("https://github.com/", "")
                .replace("git@github.com:", "");
            if !clean.is_empty() {
                return Some(clean);
            }
        }
    }
    None
}

fn parse_frontmatter(skill_md_path: &Path) -> (Option<String>, Option<String>) {
    let Ok(raw) = fs::read_to_string(skill_md_path) else {
        return (None, None);
    };
    let mut lines = raw.lines();
    if lines.next().map(|l| l.trim()) != Some("---") {
        return (None, None);
    }
    let mut name: Option<String> = None;
    let mut desc: Option<String> = None;
    for line in lines {
        let t = line.trim();
        if t == "---" {
            break;
        }
        if let Some(v) = t.strip_prefix("name:") {
            let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
            if !val.is_empty() {
                name = Some(val);
            }
        } else if let Some(v) = t.strip_prefix("description:") {
            let val = v.trim().trim_matches('"').trim_matches('\'').to_string();
            if !val.is_empty() && val != "|" && val != ">" {
                desc = Some(val);
            }
        }
    }
    (name, desc)
}

fn has_skill_file(dir: &Path) -> Option<PathBuf> {
    let upper = dir.join("SKILL.md");
    if upper.is_file() {
        return Some(upper);
    }
    let lower = dir.join("skill.md");
    if lower.is_file() {
        return Some(lower);
    }
    None
}

pub fn scan_inventory(
    home: &Path,
    roots: &[ScanRoot],
    excluded_roots: &[ExcludedRoot],
    lock_path: Option<&Path>,
) -> InventoryReport {
    let start = Instant::now();
    let lock_map = lock_path.map(load_skill_lock).unwrap_or_default();

    let canonical_excluded: Vec<(PathBuf, String)> = excluded_roots
        .iter()
        .map(|er| {
            let canon = fs::canonicalize(&er.path).unwrap_or_else(|_| er.path.clone());
            (canon, er.display_path.clone())
        })
        .collect();

    struct Accumulator {
        name: String,
        description: String,
        real_path: PathBuf,
        scanned_via: BTreeSet<String>,
        clis: BTreeSet<String>,
    }

    let mut by_realpath: BTreeMap<PathBuf, Accumulator> = BTreeMap::new();
    let mut root_summaries: Vec<RootSummary> = Vec::new();

    for root in roots {
        if !root.path.is_dir() {
            root_summaries.push(RootSummary {
                display_path: root.display_path.clone(),
                clis: root.clis.clone(),
                exists: false,
                entries_found: 0,
            });
            continue;
        }

        let mut found_in_root = 0usize;
        if let Ok(rd) = fs::read_dir(&root.path) {
            for entry in rd.flatten() {
                let entry_path = entry.path();
                let dir_name = entry.file_name().to_string_lossy().to_string();
                if dir_name.starts_with('.') {
                    continue;
                }
                let Ok(canon) = fs::canonicalize(&entry_path) else {
                    continue;
                };
                if !canon.is_dir() {
                    continue;
                }
                let Some(skill_md) = has_skill_file(&canon) else {
                    continue;
                };

                found_in_root += 1;
                let (fm_name, fm_desc) = parse_frontmatter(&skill_md);
                let final_name = fm_name.unwrap_or_else(|| dir_name.clone());
                let final_desc = fm_desc.unwrap_or_else(|| {
                    "Skill detectada localmente sem campo description no frontmatter.".to_string()
                });
                let via_display = contract_home(&entry_path, home);

                let acc = by_realpath.entry(canon.clone()).or_insert_with(|| Accumulator {
                    name: final_name,
                    description: final_desc,
                    real_path: canon,
                    scanned_via: BTreeSet::new(),
                    clis: BTreeSet::new(),
                });
                acc.scanned_via.insert(via_display);
                for cli in &root.clis {
                    acc.clis.insert(cli.clone());
                }
            }
        }

        root_summaries.push(RootSummary {
            display_path: root.display_path.clone(),
            clis: root.clis.clone(),
            exists: true,
            entries_found: found_in_root,
        });
    }

    let mut name_counts: HashMap<String, usize> = HashMap::new();
    for acc in by_realpath.values() {
        *name_counts.entry(acc.name.clone()).or_insert(0) += 1;
    }

    let mut entries: Vec<SkillEntry> = Vec::with_capacity(by_realpath.len());
    let mut tracked_count = 0usize;
    let mut local_count = 0usize;
    let mut excluded_target_count = 0usize;

    for (idx, acc) in by_realpath.into_values().enumerate() {
        let excluded_match = canonical_excluded
            .iter()
            .find(|(ex_path, _)| acc.real_path.starts_with(ex_path))
            .map(|(_, disp)| disp.clone());

        let target_in_excluded_root = excluded_match.is_some();
        if target_in_excluded_root {
            excluded_target_count += 1;
        }

        let git_remote = detect_git_remote(&acc.real_path);
        let lock_source = lock_map.get(&acc.name).cloned();
        let (source, is_local, state) = if let Some(src) = lock_source.or(git_remote) {
            tracked_count += 1;
            (src, false, "tracked".to_string())
        } else {
            local_count += 1;
            ("Local / Autoral".to_string(), true, "local_only".to_string())
        };

        let separate_copy = name_counts.get(&acc.name).copied().unwrap_or(0) > 1;
        let deduplicated = acc.scanned_via.len() > 1;
        let real_display = contract_home(&acc.real_path, home);

        entries.push(SkillEntry {
            id: format!("sk-{idx}"),
            name: acc.name,
            description: acc.description,
            source,
            is_local,
            state,
            real_path: real_display,
            scanned_via: acc.scanned_via.into_iter().collect(),
            clis: acc.clis.into_iter().collect(),
            deduplicated,
            separate_copy,
            target_in_excluded_root,
            excluded_root_note: excluded_match.map(|disp| {
                format!(
                    "Alvo real dentro da raiz excluida ({disp}); CLI do plugin nao avaliado nesta varredura."
                )
            }),
        });
    }

    entries.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.real_path.cmp(&b.real_path)));
    let homonymous_count = name_counts.values().filter(|&&c| c > 1).count();

    InventoryReport {
        total_entries: entries.len(),
        entries,
        scanned_roots: root_summaries,
        excluded_roots: excluded_roots.iter().map(|e| e.display_path.clone()).collect(),
        tracked_count,
        local_count,
        homonymous_count,
        excluded_target_count,
        scan_duration_ms: start.elapsed().as_millis(),
    }
}

pub fn scan_default_inventory() -> InventoryReport {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
    let roots = default_scan_roots(&home);
    let excluded = default_excluded_roots(&home);
    let lock = home.join(".agents/.skill-lock.json");
    scan_inventory(&home, &roots, &excluded, Some(&lock))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;
    use tempfile::TempDir;

    fn write_skill(dir: &Path, name: &str, desc: &str) {
        fs::create_dir_all(dir).unwrap();
        let body = format!("---\nname: {name}\ndescription: {desc}\n---\n# {name}\n");
        fs::write(dir.join("SKILL.md"), body).unwrap();
    }

    #[test]
    fn test_deduplicates_symlinks_to_same_realpath() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        let target = home.join(".agents/skills/shared-skill");
        write_skill(&target, "shared-skill", "Skill compartilhada por symlink");

        let claude_root = home.join(".claude/skills");
        fs::create_dir_all(&claude_root).unwrap();
        symlink(&target, claude_root.join("shared-skill")).unwrap();

        let report = scan_inventory(home, &default_scan_roots(home), &default_excluded_roots(home), None);
        assert_eq!(report.total_entries, 1);
        let item = &report.entries[0];
        assert_eq!(item.name, "shared-skill");
        assert!(item.deduplicated);
        assert_eq!(item.scanned_via.len(), 2);
        assert!(item.clis.contains(&"Claude Code".to_string()));
        assert!(item.clis.contains(&".agents/skills".to_string()));
    }

    #[test]
    fn test_preserves_homonymous_skills_with_different_realpaths() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        write_skill(&home.join(".claude/skills/alpha"), "alpha", "Copia Claude");
        write_skill(&home.join(".gemini/config/skills/alpha"), "alpha", "Copia Antigravity");

        let report = scan_inventory(home, &default_scan_roots(home), &default_excluded_roots(home), None);
        assert_eq!(report.total_entries, 2);
        assert_eq!(report.homonymous_count, 1);
        assert!(report.entries.iter().all(|e| e.separate_copy));
    }

    #[test]
    fn test_marks_local_authorial_without_git_remote() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        write_skill(&home.join(".claude/skills/my-authorial"), "my-authorial", "Skill autoral");

        let report = scan_inventory(home, &default_scan_roots(home), &default_excluded_roots(home), None);
        assert_eq!(report.total_entries, 1);
        assert_eq!(report.local_count, 1);
        assert_eq!(report.tracked_count, 0);
        let item = &report.entries[0];
        assert!(item.is_local);
        assert_eq!(item.source, "Local / Autoral");
        assert_eq!(item.state, "local_only");
    }

    #[test]
    fn test_detects_plugin_via_scanned_symlink_in_excluded_root() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        let plugin_target = home.join(".claude/plugins/marketplaces/official/frontend-design");
        write_skill(&plugin_target, "frontend-design", "Plugin oficial");

        let agents_root = home.join(".agents/skills");
        fs::create_dir_all(&agents_root).unwrap();
        symlink(&plugin_target, agents_root.join("frontend-design")).unwrap();

        let report = scan_inventory(home, &default_scan_roots(home), &default_excluded_roots(home), None);
        assert_eq!(report.total_entries, 1);
        assert_eq!(report.excluded_target_count, 1);
        let item = &report.entries[0];
        assert!(item.target_in_excluded_root);
        assert!(item.excluded_root_note.is_some());
        assert_eq!(item.scanned_via, vec!["~/.agents/skills/frontend-design"]);
        // Nunca inventa Claude Code se a entrada so foi encontrada via ~/.agents/skills
        assert!(!item.clis.contains(&"Claude Code".to_string()));
    }

    #[test]
    fn test_handles_missing_roots_without_error() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        let report = scan_inventory(home, &default_scan_roots(home), &default_excluded_roots(home), None);
        assert_eq!(report.total_entries, 0);
        assert_eq!(report.scanned_roots.len(), 5);
        assert!(report.scanned_roots.iter().all(|r| !r.exists && r.entries_found == 0));
    }

    #[test]
    fn test_reads_frontmatter_and_lockfile_source() {
        let tmp = TempDir::new().unwrap();
        let home = tmp.path();
        write_skill(&home.join(".agents/skills/domain-modeling"), "domain-modeling", "Modelagem de dominio");
        let lock = home.join(".agents/.skill-lock.json");
        fs::write(&lock, r#"{"skills":{"domain-modeling":{"source":"mattpocock/skills"}}}"#).unwrap();

        let report = scan_inventory(home, &default_scan_roots(home), &default_excluded_roots(home), Some(&lock));
        assert_eq!(report.total_entries, 1);
        assert_eq!(report.tracked_count, 1);
        let item = &report.entries[0];
        assert!(!item.is_local);
        assert_eq!(item.source, "mattpocock/skills");
        assert_eq!(item.state, "tracked");
        assert_eq!(item.description, "Modelagem de dominio");
    }
}
