# Estratégia de Entrega e Schema do Catálogo (Skillupe)

## 1. Entrega ao usuário final (Modelo Híbrido com Fallback Offline)

O Skillupe combina **snapshot embutido no pacote** com **asset de release baixado sob demanda**, preservando funcionamento offline integral em qualquer cenário:

1. **Snapshot embutido no app (`snapshot-demo/` ou `snapshot-bundled/`):**
   - Garante catálogo válido, pesquisável e verificado por `SHA-256` desde a primeira abertura, mesmo sem acesso à internet.
2. **Asset de release atualizado (`catalog.jsonl.gz` + `manifest.json` + `SHA256SUMS`):**
   - Publicado como anexo de release do repositório ou gerado localmente via `scripts/update-snapshot-local.sh`.
   - Ao baixar ou importar uma nova versão, o app valida `SHA-256` antes de promover os arquivos atomicamente para `~/.cache/skillupe/snapshot/`.
3. **Ordem de resolução offline (`load_snapshot_with_fallback`):**
   - Primeiro tenta carregar `~/.cache/skillupe/snapshot/` (com fallback de leitura de `~/.cache/lupuz/snapshot/` quando presente).
   - Se o cache local estiver ausente ou falhar na verificação `SHA-256`, o app rejeita o arquivo inválido e carrega automaticamente o último snapshot embutido válido, registrando `delivery_source` (`cache_local` ou `bundled_fallback`) e `fallback_reason`.
   - Data/hora (`generated_at_utc`) e estado de frescor ficam sempre visíveis na interface.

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
