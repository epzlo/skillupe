-- Skillupe RLS Verification Script (run against staging/local Supabase Postgres)
-- Proves anon can SELECT public catalog and CANNOT INSERT, UPDATE or DELETE.

begin;

set local role anon;

-- 1. SELECT must succeed
do $$
declare
  cnt int;
begin
  select count(*) into cnt from public.catalog_categories;
  if cnt < 1 then
    raise exception 'Expected seeded catalog_categories to be readable by anon';
  end if;
  perform count(*) from public.public_catalog_feed;
end $$;

-- 2. INSERT must fail with insufficient_privilege (42501)
do $$
begin
  insert into public.catalog_categories (id, label_pt, label_en, builder_column)
  values ('evil-cat', 'Evil', 'Evil', 'sec4');
  raise exception 'FAIL: anon was able to INSERT into catalog_categories';
exception when insufficient_privilege then
  raise notice 'PASS: anon INSERT blocked on catalog_categories';
end $$;

-- 3. UPDATE must fail
do $$
begin
  update public.catalog_categories set label_pt = 'Hacked' where id = 'uncategorized';
  raise exception 'FAIL: anon was able to UPDATE catalog_categories';
exception when insufficient_privilege then
  raise notice 'PASS: anon UPDATE blocked on catalog_categories';
end $$;

-- 4. DELETE must fail
do $$
begin
  delete from public.catalog_items where id = 'seed-domain-modeling';
  raise exception 'FAIL: anon was able to DELETE catalog_items';
exception when insufficient_privilege then
  raise notice 'PASS: anon DELETE blocked on catalog_items';
end $$;

rollback;
