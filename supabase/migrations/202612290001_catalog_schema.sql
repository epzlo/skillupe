-- Skillupe Catalog Schema (Migration 0001)
-- Public read-only catalog stored in Supabase Postgres (zero user local data, zero secrets).

create extension if not exists pgcrypto;

-- 1. Categorias e subcategorias publicas (espelho de crawler/taxonomy.json)
create table if not exists public.catalog_categories (
  id text primary key,
  label_pt text not null,
  label_en text not null,
  builder_column text not null check (builder_column in ('fe1', 'fe2', 'be3', 'sec4')),
  sort_order integer not null default 100
);

create table if not exists public.catalog_subcategories (
  id text primary key,
  category_id text not null references public.catalog_categories(id) on delete cascade,
  label_pt text not null,
  label_en text not null
);

-- 2. Fontes e repositorios publicos (GitHub, Official MCP Registry, marketplaces)
create table if not exists public.catalog_sources (
  id uuid primary key default gen_random_uuid(),
  source_registry text not null default 'github.com',
  repo_full_name text not null,
  repo_url text not null,
  repo_topics text[] not null default '{}',
  license_spdx text,
  github_stars integer,
  github_forks integer,
  github_contributors integer,
  is_fork boolean not null default false,
  default_branch text,
  pushed_at timestamptz,
  last_crawled_at timestamptz not null default now(),
  unique (source_registry, repo_full_name)
);

create index if not exists idx_catalog_sources_pushed on public.catalog_sources (pushed_at desc);
create index if not exists idx_catalog_sources_stars on public.catalog_sources (github_stars desc nulls last);

-- 3. Itens do catalogo (skill, plugin, mod, connector)
create table if not exists public.catalog_items (
  id text primary key,
  source_id uuid references public.catalog_sources(id) on delete set null,
  item_type text not null check (item_type in ('skill', 'plugin', 'mod', 'connector')),
  tab text not null check (tab in ('skills', 'plugins', 'mods', 'connectors')),
  data_origin text not null,
  name text not null,
  creator text not null,
  repo text,
  repo_url text not null,
  path text,
  description text not null,
  short_desc_pt text not null,
  short_desc_en text not null,
  description_from_metadata boolean not null default false,
  frontmatter jsonb not null default '{}'::jsonb,
  primary_category_id text not null references public.catalog_categories(id) default 'uncategorized',
  secondary_categories text[] not null default '{}',
  subcategories text[] not null default '{}',
  tags text[] not null default '{}',
  classification_confidence numeric(4,2) not null default 0.00,
  classification_source text not null default 'deterministic_rules',
  classification_evidence text[] not null default '{}',
  content_sha256 text not null,
  homonym_distinct_count integer not null default 1,
  forks_grouped jsonb not null default '[]'::jsonb,
  prerequisites text[] not null default '{}',
  safe_guide_pt text,
  safe_guide_en text,
  quarantine_required boolean not null default false,
  score_composite numeric(5,2),
  collected_at date not null default current_date,
  updated_at timestamptz not null default now(),
  fts tsvector generated always as (
    setweight(to_tsvector('simple', coalesce(name, '')), 'A') ||
    setweight(to_tsvector('simple', coalesce(creator, '') || ' ' || coalesce(repo, '')), 'B') ||
    setweight(to_tsvector('simple', coalesce(description, '')), 'C')
  ) stored
);

create index if not exists idx_catalog_items_tab on public.catalog_items (tab);
create index if not exists idx_catalog_items_category on public.catalog_items (primary_category_id);
create index if not exists idx_catalog_items_updated_at on public.catalog_items (updated_at asc);
create index if not exists idx_catalog_items_rank on public.catalog_items (quarantine_required asc, score_composite desc nulls last);
create index if not exists idx_catalog_items_tags_gin on public.catalog_items using gin (tags);
create index if not exists idx_catalog_items_fts_gin on public.catalog_items using gin (fts);

-- 4. Historico de versoes / commits observados por item
create table if not exists public.catalog_item_versions (
  id uuid primary key default gen_random_uuid(),
  item_id text not null references public.catalog_items(id) on delete cascade,
  branch text,
  commit_sha text,
  content_sha256 text not null,
  observed_at timestamptz not null default now(),
  unique (item_id, content_sha256)
);

-- 5. Compatibilidades por CLI com evidencia e confianca
create table if not exists public.catalog_item_compat (
  item_id text not null references public.catalog_items(id) on delete cascade,
  cli_key text not null check (cli_key in ('claude', 'agy', 'codex', 'generic')),
  badge text not null check (badge in ('TODOS', 'CLAUDE', 'AGY', 'CODEX', 'GENÉRICO')),
  evidence text[] not null default '{}',
  confidence numeric(4,2) not null default 0.50,
  primary key (item_id, cli_key)
);

create index if not exists idx_catalog_item_compat_cli on public.catalog_item_compat (cli_key);

-- 6. Score composto auditavel (componentes, pesos, fontes e datas)
create table if not exists public.catalog_item_scores (
  item_id text primary key references public.catalog_items(id) on delete cascade,
  composite numeric(5,2),
  available_weight numeric(4,2) not null default 0.00,
  total_weight numeric(4,2) not null default 1.00,
  missing_signals_count integer not null default 0,
  note text not null,
  components jsonb not null default '[]'::jsonb,
  collected_at date not null default current_date
);

-- 7. Riscos e motivos de quarentena (sempre visiveis, nunca ocultados)
create table if not exists public.catalog_item_risks (
  id uuid primary key default gen_random_uuid(),
  item_id text not null references public.catalog_items(id) on delete cascade,
  risk_code text not null,
  reason text not null,
  severity text not null default 'quarantine' check (severity in ('warning', 'quarantine')),
  detected_at timestamptz not null default now(),
  unique (item_id, reason)
);

-- 8. Execucoes do crawler (telemetria publica de cobertura e lacunas)
create table if not exists public.crawl_runs (
  id uuid primary key default gen_random_uuid(),
  method_version text not null,
  schema_version text not null,
  mode text not null,
  started_at timestamptz not null default now(),
  finished_at timestamptz,
  status text not null check (status in ('running', 'completed', 'partial_rate_limit', 'failed')),
  candidates_discovered integer not null default 0,
  repos_scanned integer not null default 0,
  items_upserted integer not null default 0,
  risk_flagged integer not null default 0,
  interrupted_by_rate_limit boolean not null default false,
  discovery_layers jsonb not null default '{}'::jsonb,
  known_gaps text[] not null default '{}',
  error_summary text
);

-- 9. Exclusoes auditaveis por execucao
create table if not exists public.crawl_exclusions (
  id uuid primary key default gen_random_uuid(),
  run_id uuid references public.crawl_runs(id) on delete cascade,
  reason_category text not null,
  target text not null,
  details text,
  recorded_at timestamptz not null default now()
);

create index if not exists idx_crawl_exclusions_reason on public.crawl_exclusions (reason_category);

-- 10. Snapshots exportados (backup, release asset e fallback offline)
create table if not exists public.catalog_snapshots (
  id uuid primary key default gen_random_uuid(),
  run_id uuid references public.crawl_runs(id) on delete set null,
  schema_version text not null,
  method_version text not null,
  generated_at_utc timestamptz not null default now(),
  items_count integer not null default 0,
  skills_count integer not null default 0,
  plugins_count integer not null default 0,
  mods_count integer not null default 0,
  connectors_count integer not null default 0,
  catalog_url text,
  manifest_url text,
  sha256 text not null,
  compressed_bytes bigint not null default 0
);

-- 11. View publica somente leitura para consumo unificado do App Desktop e do Site
create or replace view public.public_catalog_feed
with (security_invoker = true) as
select
  i.id,
  i.item_type,
  i.tab,
  i.data_origin,
  i.name,
  i.creator,
  i.repo,
  i.repo_url,
  i.path,
  i.description,
  i.short_desc_pt,
  i.short_desc_en,
  i.description_from_metadata,
  i.frontmatter,
  s.source_registry,
  s.repo_topics,
  s.license_spdx as license,
  s.github_stars,
  s.github_forks,
  s.github_contributors,
  s.default_branch as branch,
  s.pushed_at,
  i.primary_category_id as domain_category,
  c.builder_column as category,
  i.secondary_categories,
  i.subcategories,
  i.tags,
  i.classification_confidence,
  i.classification_source,
  i.classification_evidence,
  i.content_sha256,
  i.homonym_distinct_count,
  i.forks_grouped,
  i.prerequisites,
  i.safe_guide_pt,
  i.safe_guide_en,
  i.quarantine_required,
  i.score_composite,
  sc.components as score_components,
  sc.note as score_note,
  i.collected_at,
  i.updated_at,
  coalesce(
    (select array_agg(distinct cm.cli_key order by cm.cli_key) from public.catalog_item_compat cm where cm.item_id = i.id),
    '{}'::text[]
  ) as cli_compat,
  coalesce(
    (select array_agg(distinct cm.badge order by cm.badge) from public.catalog_item_compat cm where cm.item_id = i.id),
    '{}'::text[]
  ) as compat_badges,
  coalesce(
    (select array_agg(r.reason order by r.reason) from public.catalog_item_risks r where r.item_id = i.id),
    '{}'::text[]
  ) as risk_flags
from public.catalog_items i
left join public.catalog_sources s on s.id = i.source_id
left join public.catalog_categories c on c.id = i.primary_category_id
left join public.catalog_item_scores sc on sc.item_id = i.id;
