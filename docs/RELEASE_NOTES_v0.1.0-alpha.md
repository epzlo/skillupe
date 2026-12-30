# Skillupe `v0.1.0-alpha`

> **Find, update and pack agent skills.**

Primeira release pública alpha do **Skillupe** para Linux (`x86_64`, `.AppImage`), software livre open source sob **GNU AGPL-3.0-or-later**.

## Destaques desta release
- **Interface dark preto puro e vermelho** baseada na branding oficial do penguin, com 57 ícones preenchidos e coloridos, sidebar completa, busca no topo, lista visual de categorias em tags, badges quadradinhas sem texto no rodapé esquerdo dos cards (com tooltip no mouse/teclado/toque) e `pt-BR`/`en-US`.
- **Catálogo real em 3 camadas:**
  - **Embutido leve (`12.000` itens, `4,2 MB` gzip):** `100%` dos `1.257` plugins, `100%` dos `100` mods, `100%` dos `333` conectores MCP e top `10.310` skills por score auditável (`11.799` descrições traduzidas `en -> pt`, `136` nativas pt-BR e `65` fallback honesto em inglês). Paginado em Rust (`48` cards/página, `~5 ms` busca quente, `~1 ms` detalhe), reduzindo a RAM da árvore em `HOME` limpo de `1.224,6 MiB` para `614,0 MiB` (`-49,9%`; `WebKitWebProcess` de `832,5 MiB` para `334,5 MiB`, `skillupe` de `329,2 MiB` para `227,8 MiB`).
  - **Catálogo completo em anexo (`catalog-full.jsonl.gz`, `155.960` itens de `1.199` repos, `33,08 MB` gzip):** `154.270` skills, `1.257` plugins, `100` mods, `333` conectores MCP, `40.471` forks agrupados, `47.422` itens homônimos, `13.119` em quarentena e `38.367` em `Não categorizado` (taxonomia `v2.1.0`). Agora pode ser baixado ou importado offline direto em **Configurações (`Alt+5`)** com validação `SHA-256`, cache atômico, busca paginada em Rust (`48` cards/página, `~32 ms` por consulta quente, `~1,07 s` carga fria, `~27 ms` detalhe em streaming) e fallback automático para o embutido.
  - **Sincronização pública somente leitura com Supabase (`public_catalog_feed`):** pré-configurada apenas com URL pública e `publishable key` (zero chave secreta), com cache atômico `SHA256SUMS` e fallback offline.
- **Montador de Pacotes (`SKILL.md` orquestrador), Inventário multi-CLI, Fila de Espera persistente e Atualizador Híbrido com Quarentena e Rollback** (em modo sandbox seguro nesta alpha).
- **Links externos validados:** abertura no navegador padrão aceita apenas `http://` e `https://` via comando Rust sem shell arbitrário.

## Artefatos e Checksums (`SHA256SUMS`)
```text
a47df561edfedf4bf95cdba09bbe518763f890e70d961a9ae068424d04ed477d  Skillupe_0.1.0_amd64.AppImage
5b80ea159eb8150b7df72aa7123720e02125ccebe342fea12e330325b6128122  catalog-full.jsonl.gz
```
Verifique antes de executar:
```bash
sha256sum -c SHA256SUMS --ignore-missing
chmod +x Skillupe_0.1.0_amd64.AppImage
./Skillupe_0.1.0_amd64.AppImage
```
Em sistemas sem FUSE2, use `--appimage-extract-and-run`. Em Wayland com erro de DMABUF no WebKit2GTK, use `WEBKIT_DISABLE_DMABUF_RENDERER=1 ./Skillupe_0.1.0_amd64.AppImage`.

## Qualidade verificada
- `23/23` testes unitários Python (`crawler/`, taxonomia determinística `v2.1.0`)
- `41/41` testes Rust `cargo test --release` (incluindo proteção contra path traversal na Fila, paginação Rust do embutido/sincronizado em `173 ms` carga fria / `5 ms` quente / `1 ms` detalhe, e validação `SHA-256`/cache atômico/paginação do catálogo completo) + benchmark real nos `155.960` itens (`1.068 ms` carga fria, `32 ms` busca quente, `27 ms` detalhe streaming, `~377 MiB` `VmRSS` no índice completo) + `1/1` prova ao vivo de sincronização Supabase (`last_synced_at_utc` preenchido)
- `axe-core` em `360px`, `768px` e `1440px`: `0 violations`, `0 incomplete`, `0px overflow`
- Abertura validada do `.AppImage` em `HOME` normal e `HOME` limpo no Linux Wayland

## Limitações honestas (`v0.1.0-alpha`)
- Não prometemos cobertura de 100% do GitHub nem tradução completa dos `155.960` itens nesta alpha (o worker contínuo na VM Azure traduz descrições novas incrementalmente).
- Atualizador de skills opera em sandbox isolado (`~/.cache/skillupe/updater-sandbox`) nesta fase.
- Apenas Linux `x86_64` (`82,77 MiB` / `83 MB` devido ao `WebKit2GTK 4.1`). Windows e macOS ficam para `v1.1+`.
- Licença: `GNU AGPL-3.0-or-later`. Marca **Skillupe** e mascote penguin reservados em `TRADEMARK.md`.
