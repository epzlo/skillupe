<p align="center">
  <img src="assets/branding/skillupe-social-preview.png" alt="Skillupe: Find, update and pack agent skills." width="760">
</p>

# Skillupe (`v0.1.0-alpha`)

> **Find, update and pack agent skills.**

[Versão em português (README.md)](README.md)

Native **Rust (`Tauri v2`)** desktop application with a **pure black and brand red** visual identity (built around the official red penguin mascot in `assets/branding/`) to inventory, safely update, discover, and assemble **multi-CLI skill bundles** (`Claude Code`, `Antigravity`, `Codex`, and generic `.agents/skills`).

> **Current status (`v0.1.0-alpha`):** functional Linux (`x86_64`, `.AppImage`) alpha featuring a real 3-tier catalog, public read-only Supabase incremental sync, filled color badges, and a safe sandbox updater.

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
- **4-Type Catalog + Persistent Staging Queue:** `Skills`, `Plugins`, `Mods` (safe manual guide without auto-patching in v1.0), and `Connectors/MCP` with evidence-backed compatibility badges (`ALL`, `CLAUDE`, `AGY`, `CODEX`, `GENERIC`), auditable composite score (missing data is never zero), expandable grouped forks, and a persistent queue that never auto-installs.
- **Bilingual UI (`pt-BR` and `en-US`):** instant toggle in the top bar, keyboard navigation (`Alt+1` to `Alt+5`), and accessibility verified with `axe-core` (`0 violations` and `0 incomplete` at `360px`, `768px`, and `1440px`).

## 3-Tier Catalog Architecture (Real Numbers)

Multi-layer crawling across `1,199` of `1,200` candidate public GitHub repositories (using monthly `pushed:YYYY-MM` windows and temporary sparse clones for mega-repos over `80 MB`) plus the Official MCP Registry produced **`155,960` real items** (`33.08 MB` gzipped / `~564 MB` uncompressed JSONL). To keep offline startup fast and stay safely within Supabase Free Tier (`500 MB`), Skillupe uses 3 tiers:

1. **Lightweight Embedded Snapshot (`snapshot-bundled/`, `12,000` items, `4.2 MB` gzipped):**
   - Includes `100%` of the `1,257` plugins, `100%` of the `100` mods, `100%` of the `333` MCP connectors, and the top `10,310` skills by auditable score (including `500` quarantine items).
   - For `pt-BR`, `11,799` descriptions are translated (`5,323` cache hits + `6,476` new via offline CTranslate2 + SentencePiece), `136` were already in Portuguese, and `65` remain honest English fallbacks.
   - Both the bundled catalog and the Supabase-synced cache run paginated in the Rust engine (`48` cards per page, `~5 ms` warm queries, `~1 ms` on-demand detail), keeping `12,000` items out of WebView RAM.
2. **Full Catalog Release Asset (`catalog-full.jsonl.gz`, `155,960` items, `33.08 MB` gzipped):**
   - Preserves all `155,960` items (`154,270` skills, `1,257` plugins, `100` mods, `333` MCP connectors, `40,471` grouped exact forks, `47,422` homonymous items, `13,119` quarantine-flagged, and `38,367` honestly `Uncategorized` under taxonomy `v2.1.0`), with `manifest-full.json` and `SHA256SUMS`.
   - Can be downloaded directly in **Settings (`Alt+5`)** or imported from a local offline folder with `SHA-256` verification and atomic cache (`~/.cache/skillupe/full-catalog/`). Search runs paginated in the Rust engine (`48` cards per page, `~32 ms` warm queries after `~1.07 s` cold load, `~27 ms` streaming item detail), never loading `564 MB` into the UI and falling back automatically to the `12,000` embedded items.
3. **Public Read-Only Supabase Database + Continuous Azure VM Worker:**
   - The app ships preconfigured with only the public Supabase URL and read-only `publishable key` (`public_catalog_feed` with RLS). Zero secret keys exist in the app, repository, or release.
   - A continuous Ubuntu VM worker (`B2ats v2` on Azure, scripts in `packaging/azure-worker/`) refreshes the catalog daily/weekly, translates new `en -> pt` descriptions with a SHA-256 cache, and publishes to Supabase.
   - The desktop app syncs incrementally (`last_synced_at_utc`) while keeping an atomic `SHA256SUMS`-verified local cache and full offline fallback.

Technical details: [docs/CATALOG_DELIVERY.md](docs/CATALOG_DELIVERY.md) and [docs/SUPABASE_CATALOG_ARCHITECTURE.md](docs/SUPABASE_CATALOG_ARCHITECTURE.md).

## Installing the `.AppImage` (Linux `x86_64`)

1. Download `Skillupe_0.1.0_amd64.AppImage` and `SHA256SUMS` from [Releases](https://github.com/epzlo/skillupe/releases/tag/v0.1.0-alpha).
2. Verify integrity before running:
   ```bash
   sha256sum -c SHA256SUMS --ignore-missing
   ```
   Official `v0.1.0-alpha` checksum (`82.76 MiB` / `83 MB`):
   ```text
   f2b31c3c99e968c58889964ed9774f481cb07038c1e3624e0bfca5ac13707f98  Skillupe_0.1.0_amd64.AppImage
   ```
3. Make executable and launch:
   ```bash
   chmod +x Skillupe_0.1.0_amd64.AppImage
   ./Skillupe_0.1.0_amd64.AppImage
   ```
   On distros without FUSE2, run with `--appimage-extract-and-run`. On Wayland setups with WebKit2GTK DMABUF issues, use `WEBKIT_DISABLE_DMABUF_RENDERER=1 ./Skillupe_0.1.0_amd64.AppImage`.

## Running and Building From Source (Linux)
```bash
cargo run --manifest-path src-tauri/Cargo.toml
```

Reproducible local `.AppImage` build in an Ubuntu 22.04 container (rootless `podman` or `docker`):
```bash
./scripts/build-appimage-local.sh
```

## Privacy and Security
- **Zero telemetry:** no local user data is uploaded or included in snapshots.
- **No secrets in app or repo:** API keys and tokens (`sk-`, `ghp_`, `github_pat_`, `sb_secret_`, `service_role`, PEM keys) are blocked from `SKILL.md` generation, manifests, snapshots, sync config, and logs. An optional personal GitHub token stays in session memory only.
- **Validated external URLs:** opening external links in the default browser only allows `http://` and `https://` via a validated Rust command with no arbitrary shell invocation.

## Honest Limitations (`v0.1.0-alpha`)
- **GitHub coverage:** we do not claim "all skills on GitHub". The current crawl covers `1,199` public repositories (`155,960` items) within GitHub API limits (`< 384 KB` files, default branch, public repos only).
- **`en -> pt` translation:** the embedded `12,000`-item snapshot is mostly translated (`11,799` translated + `136` native + `65` English fallback). Not all `139,601` unique descriptions in the full `155,960`-item catalog are translated in this alpha; the worker translates continuously over time.
- **Per-CLI hooks:** testable target behavior, never an absolute model guarantee. Full validation of Claude post-compaction, Antigravity global `hooks.json`, and authenticated Codex remains in progress.
- **Sandbox updater:** in this alpha, quarantine, local edit protection, and rollback operate inside an isolated sandbox (`~/.cache/skillupe/updater-sandbox`) to protect real skills.
- **Footprint and platforms:** `.AppImage` is `82.76 MiB` (`83 MB`) due to bundled `WebKit2GTK 4.1`. `v0.1.0-alpha` targets Linux `x86_64` only; Windows and macOS are planned for `v1.1+`.

## License and Trademark (Open Source · GNU AGPL-3.0-or-later)
Skillupe is **open source** under the **GNU Affero General Public License v3.0 or later (`AGPL-3.0-or-later`)**.

- **Source code:** you may use, study, copy, modify, and distribute the software and derivatives (including forks) under `AGPL-3.0-or-later` with corresponding source code and preserved notices.
- **Trademark and mascot reserved:** the **Skillupe** name, red penguin mascot (`assets/branding/`), official icon (`src-tauri/icons/icon.png`), and official visual identity remain reserved under [TRADEMARK.md](TRADEMARK.md) (modified forks must not present themselves as official).
- **Contributions:** via fork and Pull Request to `github.com/epzlo/skillupe` with DCO (`git commit -s`); see [CONTRIBUTING.md](CONTRIBUTING.md).

Additional docs: [LICENSE](LICENSE), [NOTICE](NOTICE), [TRADEMARK.md](TRADEMARK.md), [SECURITY.md](SECURITY.md), [CONTRIBUTING.md](CONTRIBUTING.md), and [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
