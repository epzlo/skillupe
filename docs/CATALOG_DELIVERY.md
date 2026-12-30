# Estratégia de Entrega e Schema do Catálogo (Skillupe)

## 1. Entrega ao usuário final (Modelo Híbrido em 3 Camadas com Fallback Offline)

A coleta final sobre `1.199` de `1.200` repositórios candidatos produziu **`155.960` itens reais** (`33,08 MB` gzip / `~564 MB` JSONL descomprimido). Carregar `564 MB` inteiros diretamente no WebView travaria a UI e estouraria o limite de `500 MB` do Supabase Free Tier (que supera `1 GB` com índices GIN/FTS). Por isso, o Skillupe usa **3 camadas honestas e mensuráveis**:

1. **Camada 1: Snapshot embutido leve no app (`snapshot-bundled/`, `12.000` itens, `~3,5 MB` gzip):**
   - Contém **100%** dos `1.257` plugins, **100%** dos `100` mods e **100%** dos `333` conectores MCP, mais as `10.310` skills prioritárias por score auditável (incluindo `500` em quarentena).
   - Garante abertura instantânea, busca rápida sem travar a UI e uso 100% offline com verificação `SHA-256` e descrições traduzidas `en -> pt`. A abertura lê apenas metadados + `SHA-256` sem descomprimir os `12.000` itens; a busca e os filtros rodam paginados no motor Rust (`48` cards/página, `~5 ms` quente, `~1 ms` detalhe), reduzindo a RAM total em `HOME` limpo de `1.224,6 MiB` para `614,0 MiB` (`-49,9%`).
2. **Camada 2: Catálogo completo como Asset da Release (`catalog-full.jsonl.gz` + `manifest-full.json` + `SHA256SUMS`):**
   - Preserva integralmente os **`155.960` itens** (`154.270` skills, `1.257` plugins, `100` mods, `333` conectores MCP, `40.471` forks agrupados, `47.422` itens homônimos, `13.119` em quarentena), sem corte silencioso.
   - Distribuído como asset versionado na release GitHub com `SHA-256` verificável e consumível direto no app via **Configurações (`Alt+5`)** (download HTTPS da release ou importação de pasta local offline), com cache atômico em `~/.cache/skillupe/full-catalog/`, busca paginada em Rust (`48` cards/página, `~32 ms` por consulta quente após `~1,07 s` na carga fria, `~377 MiB` `VmRSS` apenas quando ativado) e detalhe sob demanda em streaming (`~27 ms`). Se falhar ou for removido, o app volta automaticamente aos `12.000` itens embutidos.
3. **Camada 3: Sincronização incremental via Supabase Free (`public_catalog_feed`, RLS somente leitura):**
   - O app vem pré-configurado apenas com a URL pública e a `publishable key` somente leitura (zero secret key no app ou no repositório).
   - O banco Supabase mantém o conjunto prioritário + atualizações contínuas do worker Azure dentro da folga segura de `500 MB` do Free Tier, sincronizando incrementalmente por `updated_at` em páginas de `1.000` itens e gravando `last_synced_at_utc` + cache atômico em `~/.cache/skillupe/snapshot/`.
   - Se o usuário estiver offline ou o banco indisponível, o app preserva o último cache válido ou o snapshot embutido sem erro destrutivo.

## 2. Descoberta Multi-Camada (`crawler/crawl_github.py`, v2.0.0)

Sem dependência de GitHub Actions e sem servidor pago:
- **Camada 1 (`seed`):** repositórios públicos semente verificados.
- **Camada 2 (`search/repositories`):** consultas por tópicos (`agent-skills`, `claude-skills`, `claude-code-skills`, `codex-skills`, `claude-code-plugin`, `mcp-server`) particionadas por janelas de data `pushed`.
- **Camada 3 (`git/trees` recursiva):** desdobra repositórios multi-skill em entradas individuais instaláveis (`SKILL.md` e `.claude-plugin/plugin.json`).
- **Camada 4 (`search/code` particionado):** fatias por tamanho de arquivo (`filename:SKILL.md size:...`) quando um token GitHub opcional está disponível em memória; sem token, a lacuna é declarada em `known_gaps`.
- **Camada 5 (`delta` e `checkpoint`):** estado salvo atomicamente em `--state-dir` fora dos artefatos públicos, permitindo retomada após rate limit sem recomeçar do zero.

## 3. Privacidade e Segurança

- **Zero dados locais no snapshot:** o crawler lê exclusivamente repositórios públicos do GitHub.
- **Token GitHub opcional:** lido somente em memória (`GITHUB_TOKEN` ou `gh auth token`), nunca obrigatório e nunca gravado em disco, checkpoint, log ou snapshot.
- **Risco e quarentena:** padrões sensíveis (`curl`, `wget`, `| sh`, `| bash`, `rm -rf`, `chmod +x`, `sudo`, `eval`, `base64 -d`) mantêm o item encontrável, marcado com `quarantine_required: true` e rebaixado por padrão.

## 4. Limites Honestos

- Não prometemos 100% de todo o GitHub: a GitHub Code Search API limita arquivos a menos de 384 KB e apenas à branch padrão, e a Search API retorna até 1.000 resultados por janela de consulta.
- Toda cobertura é publicada com `counts`, `exclusion_counts_by_category`, `grouped_exact_forks_count`, `known_gaps` e `qa_sampling_fp_fn` auditáveis em `manifest.json`.
