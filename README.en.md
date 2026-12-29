<p align="center">
  <img src="assets/branding/skillupe-social-preview.png" alt="Skillupe: Find, update and pack agent skills." width="760">
</p>

# Skillupe (`v0.1.0-alpha`)

> **Find, update and pack agent skills.**

[Versão em português (README.md)](README.md)

Native **Rust (`Tauri v2`)** desktop application with a **pure black and brand red** visual identity (built around the official red penguin mascot in `assets/branding/`) to inventory, safely update, discover, and assemble **multi-CLI skill bundles** (`Claude Code`, `Antigravity`, `Codex`, and generic `.agents/skills`).

> **Current status (`v0.1.0-alpha`):** initial functional Linux (`x86_64`, `.AppImage`) alpha focused on real workflow validation. The skill updater runs in safe sandbox mode in this phase; GitHub catalog coverage and per-CLI hooks have known limits documented below.

## Interface Screenshots (`v0.1.0-alpha`)

| Bundle Builder | Explore / Highlights |
|---|---|
| ![Skillupe Bundle Builder](assets/screenshots/montador.png) | ![Skillupe Explore and Recommendations](assets/screenshots/destaques.png) |

| Auditable Score Detail | Quarantine and Updater |
|---|---|
| ![Auditable Composite Score Detail](assets/screenshots/detalhe.png) | ![Quarantine Diff and Safe Sandbox](assets/screenshots/quarentena.png) |

## Key Capabilities
- **Bundle Builder (Standard + Diagram Views):** combine multiple skills into a single orchestrator `SKILL.md` applied continuously together throughout a session until explicitly asked to stop (`/name` or mention on Claude Code and Antigravity; `$name` or mention on Codex).
- **Real Multi-CLI Inventory:** scans real CLI roots respecting original folders, deduplicating symlinks by `realpath`, preserving homonymous copies, and flagging `Local / Authorial` and `Scanned via` targets.
- **Hybrid Updater + Quarantine + 1-Click Rollback:** atomic auto-updates with prior snapshot for clean updates; security quarantine with diff for scripts, binaries, hooks, MCP, shell instructions, new external URLs, origin changes, or diffs over 500 lines; local edit protection (3 safe options); active in-use deferral; bad-version ignore; and exact 1-click rollback.
- **4-Tab Recommendations + Persistent Staging Queue:** `Skills`, `Plugins`, `Mods` (safe manual guide without auto-patching in v1.0), and `Connectors` with explicit relation (`Adds`, `Improves X`, `Replaces Y`), auditable composite score (GitHub separated from external signals; missing data is never zero), expandable grouped forks, and a persistent queue that never auto-installs.
- **Auditable Snapshot + Offline Mode:** `manifest.json` with timestamp, auditable exclusions, known gaps, and `SHA256SUMS` verification, working offline from the last valid cache.

## Installing the `.AppImage` (Linux `x86_64`)

1. Download `Skillupe_0.1.0_amd64.AppImage` and `SHA256SUMS` from Releases (once published) or build locally with `./scripts/build-appimage-local.sh`.
2. Verify integrity before running:
   ```bash
   sha256sum -c SHA256SUMS --ignore-missing
   ```
   Current `v0.1.0-alpha` reference build checksum (`78.05 MiB` / `79 MB`):
   ```text
   64fb94b223edc900090ffae6331cdc4b963f0ff28b10e358e0c86950025f7d37  Skillupe_0.1.0_amd64.AppImage
   ```
3. Make executable and launch:
   ```bash
   chmod +x Skillupe_0.1.0_amd64.AppImage
   ./Skillupe_0.1.0_amd64.AppImage
   ```
   On distros without FUSE2 installed, run with `--appimage-extract-and-run`.

## Running From Source (Linux)
```bash
cargo run --manifest-path src-tauri/Cargo.toml
```

Reproducible local `.AppImage` build in an Ubuntu 22.04 container (rootless `podman` or `docker`) and local snapshot refresh:
```bash
# 1. Build Linux .AppImage and SHA256SUMS into dist/
./scripts/build-appimage-local.sh

# 2. Generate/refresh auditable local snapshot into ~/.cache/skillupe/snapshot/
./scripts/update-snapshot-local.sh
```

Optional `systemd --user` units for daily local refresh are in `packaging/systemd/` (disabled by default). Workflows in `.github/workflows/` are kept as inactive reference.

## Privacy and Security
- **100% autonomous, zero telemetry:** no local user data is uploaded or included in snapshots.
- **No secrets persisted:** API keys and tokens (`sk-`, `ghp_`, `github_pat_`, `AIza`, `AKIA`, PEM keys) are blocked from `SKILL.md` generation, manifests, snapshots, and logs; an optional personal GitHub token stays in session memory only.
- **Explicit consent:** Skillupe never edits CLI configurations, personal hooks, or real local skills without explicit user confirmation in the UI.

## Honest Limitations (`v0.1.0-alpha`)
- **Snapshot coverage:** never claims "100% of GitHub". The repository ships `snapshot-demo/` (`21` real skills from `5` repos) as a fallback; controlled local crawling (`scripts/update-snapshot-local.sh`) indexed `136` skills across `20` public repositories, subject to GitHub Code Search limits (`< 384 KB`, default branch only, public repositories only).
- **Per-CLI hooks:** testable target behavior, never an absolute model guarantee. Full validation of Claude post-compaction, Antigravity global `hooks.json`, and authenticated Codex remains in progress.
- **Sandbox updater:** in this alpha, quarantine, local edit protection, and rollback operate inside an isolated sandbox (`~/.cache/skillupe/updater-sandbox`) to protect real skills until production hardening.
- **Footprint (RAM and size):** current `.AppImage` is `78.05 MiB` (`79 MB`) due to bundled `WebKit2GTK 4.1` for cross-distro portability; release RSS memory measured at `277.0 MB` (main process) / `753.4 MB` (full WebKit2GTK process tree on KDE Wayland).
- **Platforms:** `v0.1.0-alpha` targets Linux `x86_64` only. Native Windows and macOS support is planned for `v1.1+`.

## License (Open Source · GNU AGPL-3.0-or-later)
Skillupe is **open source** under the **GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`)**.

- **Source code:** you may use, study, copy, modify, and distribute the software and derivatives (including forks) under `AGPL-3.0-or-later` with corresponding source code and preserved notices.
- **Trademark and mascot reserved:** the **Skillupe** name, red penguin mascot (`assets/branding/`), official icon (`src-tauri/icons/icon.png`), and official visual identity remain reserved under [TRADEMARK.md](TRADEMARK.md) (modified forks must not present themselves as official).
- **Contributions:** via fork and Pull Request to `github.com/epzlo/skillupe` with DCO (`git commit -s`); see [CONTRIBUTING.md](CONTRIBUTING.md).

Additional docs: [LICENSE](LICENSE), [NOTICE](NOTICE), [TRADEMARK.md](TRADEMARK.md), [SECURITY.md](SECURITY.md), [CONTRIBUTING.md](CONTRIBUTING.md), and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
