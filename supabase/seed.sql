-- Skillupe minimal seed for local/staging validation (public data only)

insert into public.catalog_categories (id, label_pt, label_en, builder_column, sort_order) values
  ('websites-seo', 'Sites e SEO', 'Websites & SEO', 'fe1', 10),
  ('frontend', 'Front-end', 'Front-end', 'fe1', 20),
  ('design-ui', 'Design e UI/UX', 'Design & UI/UX', 'fe1', 30),
  ('backend-api', 'Back-end e APIs', 'Back-end & APIs', 'be3', 40),
  ('database', 'Banco de Dados', 'Database', 'be3', 50),
  ('security', 'Segurança', 'Security', 'sec4', 60),
  ('testing-qa', 'Testes e QA', 'Testing & QA', 'fe2', 70),
  ('devops-cloud', 'DevOps e Cloud', 'DevOps & Cloud', 'sec4', 80),
  ('data-analytics', 'Dados e Analytics', 'Data & Analytics', 'be3', 90),
  ('ai-ml', 'IA e Machine Learning', 'AI & Machine Learning', 'be3', 100),
  ('documentation', 'Documentação e Escrita', 'Documentation & Writing', 'fe2', 110),
  ('mobile', 'Mobile', 'Mobile', 'fe1', 120),
  ('science-research', 'Ciência e Pesquisa', 'Science & Research', 'be3', 130),
  ('productivity-business', 'Produtividade e Negócios', 'Productivity & Business', 'sec4', 140),
  ('uncategorized', 'Não categorizado', 'Uncategorized', 'sec4', 999)
on conflict (id) do update set
  label_pt = excluded.label_pt,
  label_en = excluded.label_en,
  builder_column = excluded.builder_column,
  sort_order = excluded.sort_order;

insert into public.catalog_sources (source_registry, repo_full_name, repo_url, repo_topics, license_spdx, github_stars, default_branch)
values
  ('github.com', 'mattpocock/skills', 'https://github.com/mattpocock/skills', array['agent-skills'], 'MIT', 359381, 'main'),
  ('registry.modelcontextprotocol.io', 'modelcontextprotocol/servers', 'https://registry.modelcontextprotocol.io/v0/servers', array['mcp', 'mcp-server'], 'MIT', null, 'main')
on conflict (source_registry, repo_full_name) do nothing;

insert into public.catalog_items (
  id, source_id, item_type, tab, data_origin, name, creator, repo, repo_url, path,
  description, short_desc_pt, short_desc_en, primary_category_id, subcategories, tags,
  classification_confidence, classification_source, classification_evidence, content_sha256, score_composite
)
select
  'seed-domain-modeling',
  s.id,
  'skill',
  'skills',
  'real_github_verified',
  'domain-modeling',
  'mattpocock',
  'mattpocock/skills',
  'https://github.com/mattpocock/skills',
  'domain-modeling/SKILL.md',
  'Structures domain entities, glossary, and ADRs cleanly.',
  'Estrutura entidades, glossario e ADRs de dominio.',
  'Structures domain entities, glossary, and ADRs cleanly.',
  'backend-api',
  array['architecture-domain'],
  array['ddd', 'domain-modeling'],
  1.00,
  'manual_override',
  array['Override manual: Skill de modelagem de dominio.'],
  'seed000000000000000000000000000000000000000000000000000000000001',
  92.60
from public.catalog_sources s
where s.repo_full_name = 'mattpocock/skills'
on conflict (id) do nothing;
