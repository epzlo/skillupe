-- Skillupe Row Level Security (Migration 0002)
-- Public read-only access for anon/authenticated (App Desktop & Public Website).
-- Write operations are strictly restricted to service_role (external crawler only).

-- 1. Enable RLS on all catalog tables
alter table public.catalog_categories enable row level security;
alter table public.catalog_subcategories enable row level security;
alter table public.catalog_sources enable row level security;
alter table public.catalog_items enable row level security;
alter table public.catalog_item_versions enable row level security;
alter table public.catalog_item_compat enable row level security;
alter table public.catalog_item_scores enable row level security;
alter table public.catalog_item_risks enable row level security;
alter table public.crawl_runs enable row level security;
alter table public.crawl_exclusions enable row level security;
alter table public.catalog_snapshots enable row level security;

-- 2. Revoke all write privileges from anon and authenticated roles
revoke insert, update, delete, truncate on all tables in schema public from anon, authenticated;
grant select on all tables in schema public to anon, authenticated;
grant select on public.public_catalog_feed to anon, authenticated;

-- 3. Explicit read-only SELECT policies for anon and authenticated
create policy "public_read_catalog_categories" on public.catalog_categories
  for select to anon, authenticated using (true);

create policy "public_read_catalog_subcategories" on public.catalog_subcategories
  for select to anon, authenticated using (true);

create policy "public_read_catalog_sources" on public.catalog_sources
  for select to anon, authenticated using (true);

create policy "public_read_catalog_items" on public.catalog_items
  for select to anon, authenticated using (true);

create policy "public_read_catalog_item_versions" on public.catalog_item_versions
  for select to anon, authenticated using (true);

create policy "public_read_catalog_item_compat" on public.catalog_item_compat
  for select to anon, authenticated using (true);

create policy "public_read_catalog_item_scores" on public.catalog_item_scores
  for select to anon, authenticated using (true);

create policy "public_read_catalog_item_risks" on public.catalog_item_risks
  for select to anon, authenticated using (true);

create policy "public_read_crawl_runs" on public.crawl_runs
  for select to anon, authenticated using (true);

create policy "public_read_crawl_exclusions" on public.crawl_exclusions
  for select to anon, authenticated using (true);

create policy "public_read_catalog_snapshots" on public.catalog_snapshots
  for select to anon, authenticated using (true);


-- 4. Worker privileges for the secret key (service_role bypasses RLS,
--    but still needs explicit table and sequence privileges).
grant select, insert, update, delete on all tables in schema public to service_role;
grant select on public.public_catalog_feed to service_role;
grant usage, select, update on all sequences in schema public to service_role;

alter default privileges in schema public
  grant select, insert, update, delete on tables to service_role;
alter default privileges in schema public
  grant usage, select, update on sequences to service_role;
