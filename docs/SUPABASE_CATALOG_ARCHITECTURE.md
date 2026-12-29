# Arquitetura do Catálogo Autoatualizável no Supabase (Skillupe)

> **Estado atual (2026-12-29):** projeto Supabase `Skillupe Catalog` ativado na organização `Skillupe`, plano Free, região `sa-east-1`. Migrações, categorias e RLS foram aplicados; a chave pública lê o feed e foi bloqueada em INSERT, UPDATE e DELETE, enquanto a secret key do worker escreve. A carga inicial publicou `7.538` itens (`6.689` skills, `520` plugins, `60` mods e `269` conectores/MCP), e o export somente leitura validou os mesmos `7.538` itens com `SHA256SUMS` íntegro. O app mantém fallback offline com o catálogo embutido `v2.2` e cache local validado por `SHA-256`. O worker contínuo foi configurado em 2026-12-29 na máquina virtual Ubuntu B2ats v2 já existente na assinatura Azure para estudantes, reutilizando a máquina para não criar custo duplicado. Ele roda isolado no usuário `skillupe`, com coleta diária e semanal, publicação validada no Supabase e exportação somente leitura de conferência. A configuração versionada fica em `packaging/azure-worker/`. Sem token dedicado do GitHub, a coleta permanece anônima e limitada; a coleta final maior ainda exige token refinado somente leitura.

## 1. Fluxo Completo

```
[GitHub Public API + Official MCP Registry]
              |
              v
[Worker Externo Agendado (Python)]
  - Descoberta multi-camada (seed + topics + pushed mensal + search/code)
  - Sparse clone (--depth=1 --filter=blob:none) para mega-repos > 80 MB
  - Checkpoint atomico + retomada sem recomecar do zero
  - Deduplicacao SHA-256, homonimas preservadas, classificacao v2, risco, score
  - Guarda de privacidade (bloqueia /home/, tokens, segredos)
  - Upsert em lotes (SUPABASE_SECRET_KEY apenas em memoria no worker)
              |
              v
[Supabase Postgres (RLS Read-Only)]
  - Tabelas normalizadas + view public_catalog_feed
  - anon/authenticated: somente SELECT (INSERT/UPDATE/DELETE revogados)
              |
       +------+------+
       |             |
       v             v
[App Desktop Rust]   [Site Publico do Catalogo]
  - URL publica + publishable key (somente leitura)
  - Sync incremental por updated_at (abertura, manual e intervalo configuravel)
  - Grava cache local atomico (~/.cache/skillupe/snapshot/) + SHA-256
  - Fallback offline automatico para ultimo cache valido ou catalogo embutido
```

## 2. Onde o Worker Externo Roda (Sem GitHub Actions)

O Supabase gerencia o banco Postgres, API REST e RLS, mas não executa coletas longas de 30 a 60 minutos com git sparse-clone. Enquanto o billing do GitHub Actions permanecer bloqueado, o worker roda fora do GitHub:

| Opção | Custo mensal | Prós | Limites / Cuidados |
| :--- | :--- | :--- | :--- |
| **1. Máquina local (`systemd --user` timer)** | `$0` | Zero custo, usa `crawler/crawl_github.py` + `supabase_sync.py` com checkpoint local | Só roda quando o PC está ligado; ideal para fase alpha |
| **2. VPS pequena (ex.: Hetzner CX22 / Oracle Free)** | `€0` a `€4,50` | Roda 24/7 com `systemd` timer, 40 GB disco para sparse-clone temporário e retomada confiável | Exige manter SO atualizado e arquivo `crawler.env` com `chmod 600` |
| **3. GitHub Actions (futuro, se billing liberar)** | `$0` (repo público) | Automático no repositório público | Bloqueado atualmente por billing; workflows mantidos apenas em `workflow_dispatch` |

### Frequência, Retomada e Alertas de Falha
- **Delta diário (04:00 UTC):** roda `--since <ontem>` em ~5 a 15 minutos, atualizando apenas repositórios com `pushed_at` recente e mantendo o banco Supabase Free ativo (evita pausa por inatividade de 7 dias).
- **Varredura completa semanal (domingo):** particionamento mensal `pushed:YYYY-MM`, sparse-clone para mega-repos (`> 80 MB`) e export de snapshot comprimido (`catalog.jsonl.gz` + `manifest.json` + `SHA256SUMS`) para backup e asset de release.
- **Retomada:** checkpoint atômico em `--state-dir`; ao atingir margem de rate limit, pausa sem corromper estado e retoma no próximo disparo.
- **Alerta de falha:** se o script retornar código diferente de `0`, envia notificação curta (webhook `ntfy.sh`, Discord ou e-mail configurado fora do repo) contendo apenas timestamp, etapa e contagem de erro, sem nunca incluir tokens ou segredos.

## 3. Custos e Limites do Supabase

- **Plano Free (`$0/mês`):**
  - Banco Postgres: `500 MB` (estimativa para `7.538` itens: ~`18 MB`; para `35.000` itens com índices GIN/FTS: ~`70` a `110 MB`, cabendo com folga).
  - Egress: `5 GB/mês`. Como o app sincroniza apenas o **delta** por `updated_at` (poucos KB por dia) e o snapshot inicial já vem embutido (`2,1 MB`) ou via asset de release, `5 GB` atende milhares de usuários ativos na fase alpha.
  - Pausa por inatividade após 7 dias sem tráfego: mitigada automaticamente pelo delta diário do worker.
- **Quando migrar para Pro (`$25/mês`):** quando o banco ultrapassar `350 MB` (`> 100.000` itens com histórico extenso de versões), o egress mensal passar de `4 GB`, ou exigir backups diários automáticos e zero risco de pausa.

## 4. Segurança e Privacidade

- **App Desktop e Site Público:** usam exclusivamente `SUPABASE_URL` pública e `SUPABASE_PUBLISHABLE_KEY` com RLS `FOR SELECT` somente leitura. `INSERT`, `UPDATE`, `DELETE` e `TRUNCATE` são revogados de `anon` e `authenticated`.
- **`SUPABASE_SECRET_KEY`:** existe **apenas** no ambiente privado do worker (`~/.config/skillupe/crawler.env`, `chmod 600`), jamais no repositório, jamais no app, jamais no site e jamais colada em chat.
- **Zero dados locais no banco público:** `crawler/supabase_sync.py` bloqueia automaticamente qualquer payload contendo `/home/<user>/`, `Segundo Cérebro`, tokens (`ghp_`, `gho_`, `github_pat_`, `sk-`) ou chaves privadas PEM antes de enviar ao Supabase.

## 5. Checklist de Ativação para o Mantenedor (Fora do Chat)

1. Acesse [supabase.com](https://supabase.com), crie um projeto novo (ex.: `skillupe-catalog`, região próxima como `sa-east-1` ou `us-east-1`) e salve a senha do banco no seu cofre de senhas.
2. Em **Project Settings -> API**, copie:
   - `Project URL` (`SUPABASE_URL`, pública);
   - `publishable` key (`sb_publishable_...`) (`SUPABASE_PUBLISHABLE_KEY`, pública, protegida por RLS);
   - `secret` key (`sb_secret_...`, role `service_role`) (`SUPABASE_SECRET_KEY`, **secreta**, apenas para o worker).
3. Aplique as migrações na ordem (via SQL Editor do Supabase ou `supabase db push`):
   - `supabase/migrations/202612290001_catalog_schema.sql`
   - `supabase/migrations/202612290002_rls_policies.sql`
   - somente o bloco de categorias de `supabase/seed.sql` em produção; o item de exemplo do seed fica restrito a validação local/staging
4. Execute `supabase/tests/test_rls.sql` no SQL Editor e confirme os 3 avisos `PASS: anon INSERT/UPDATE/DELETE blocked`.
5. Crie o arquivo de ambiente local do worker fora do repositório:
   ```bash
   mkdir -p ~/.config/skillupe
   chmod 700 ~/.config/skillupe
   cat <<'EOF' > ~/.config/skillupe/crawler.env
   SUPABASE_URL="https://<seu-projeto>.supabase.co"
   SUPABASE_PUBLISHABLE_KEY="<sua-publishable-key>"
   SUPABASE_SECRET_KEY="<sua-secret-key>"
   EOF
   chmod 600 ~/.config/skillupe/crawler.env
   ```
6. Faça a carga inicial de teste com o snapshot validado:
   ```bash
   set -a && source ~/.config/skillupe/crawler.env && set +a
   python3 crawler/supabase_sync.py push --snapshot-dir snapshot-bundled --batch-size 200
   ```
7. Valide o export read-only com `publishable key`:
   ```bash
   python3 crawler/supabase_sync.py export --out-dir /tmp/skillupe-supa-export
   (cd /tmp/skillupe-supa-export && sha256sum -c SHA256SUMS)
   ```
8. No aplicativo Skillupe (Configurações -> Sincronização do Catálogo), informe apenas a `SUPABASE_URL` pública e a `SUPABASE_PUBLISHABLE_KEY` (nunca a `secret key`) e dispare a sincronização incremental.
