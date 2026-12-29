# Release Notes: Skillupe `v0.1.0-alpha` (Rascunho, não publicado)

> **Status:** rascunho pronto para revisão antes de qualquer publicação pública. Nenhum tag ou release foi criado ainda.

## Resumo
Primeira versão **alpha** pública do **Skillupe** (*Find, update and pack agent skills.*), aplicativo desktop nativo em Rust (`Tauri v2`) sob licença open source **GNU AGPL-3.0-or-later**, com a nova identidade visual oficial **preto puro + vermelho do penguin** (`BRAND-D1`) e suporte completo a `pt-BR` e `en-US`.

## O que funciona nesta alpha
1. **Shell completo e acessível:** sidebar esquerda recolhível, busca fixa no topo, pílula compacta de saúde, seletor de CLI, atalhos `Alt+1` a `Alt+5`, `pt-BR` / `en-US`, foco duplo branco+vermelho e suporte responsivo em `360px`, `768px` e `1440px`.
2. **Inventário local multi-CLI:** leitura real das raízes instaladas de `Claude Code`, `Antigravity`, `Codex` e `.agents/skills`, com deduplicação de symlinks por `realpath`, preservação de homônimas, `Local / Autoral` e rastreamento `Via varredura`.
3. **Montador de Pacotes (`SKILL.md` orquestrador):** Visão Padrão e Visão em Diagrama sincronizadas, teia explicável, modal lateral acessível, Manifesto Vivo recolhível, prévia completa, validação de colisão/segredos, gravação atômica com backup e comandos por CLI (`/nome` em Claude Code e Antigravity; `$nome` em Codex).
4. **Atualizador Híbrido + Quarentena + Rollback (modo sandbox seguro):** atualização automática para updates limpos, quarentena com diff para scripts/binários/hooks/MCP/URLs novas/troca de origem, proteção de edição local (3 opções), diferimento de skill em uso, ignorar versão ruim e rollback em 1 clique.
5. **Recomendações em 4 abas + Fila de Espera + Snapshot Offline:** `Skills`, `Plugins`, `Mods` (guia manual seguro) e `Conectores`, score composto auditável (dado ausente nunca conta como zero), forks agrupados, comparação lado a lado e operação offline com timestamp e `SHA256SUMS`.

## Artefato Linux `x86_64` e Checksum
- **Arquivo:** `Skillupe_0.1.0_amd64.AppImage` (`78,05 MiB` / `79 MB`)
- **Build:** reproduzível em container Ubuntu 22.04 (`./scripts/build-appimage-local.sh`)
- **SHA-256:**
  ```text
  64fb94b223edc900090ffae6331cdc4b963f0ff28b10e358e0c86950025f7d37  Skillupe_0.1.0_amd64.AppImage
  ```
- **Verificação:** `sha256sum -c SHA256SUMS --ignore-missing`

## Limitações conhecidas (honestas)
- **Catálogo GitHub:** o app inclui `snapshot-demo/` (`21` skills reais de `5` repos) e script local (`scripts/update-snapshot-local.sh`, testado com `136` skills em `20` repos). Ainda não há snapshot público amplo automático hospedado (GitHub Actions está inativo nesta fase).
- **Atualizador em sandbox:** nesta alpha, operações de escrita do atualizador rodam em `~/.cache/skillupe/updater-sandbox` para não alterar skills reais sem validação adicional.
- **Hooks de sessão por CLI:** comportamento alvo testável (nunca garantia absoluta); validação completa de Claude pós-compactação, Antigravity `hooks.json` global e Codex autenticado segue em andamento.
- **Tamanho e RAM:** `.AppImage` de `79 MB` (inclui `WebKit2GTK 4.1` para portabilidade entre distros) e consumo em `--release` de `277,0 MB` (processo principal) / `753,4 MB` (árvore WebKit2GTK em KDE Wayland).
- **Sistema operacional:** apenas Linux `x86_64` nesta alpha; Windows e macOS previstos para `v1.1+`.

## Licença e Marca
- Código open source sob **GNU AGPL-3.0-or-later** (`LICENSE`).
- Nome **Skillupe**, mascote penguin vermelho (`assets/branding/`) e identidade visual reservados em `TRADEMARK.md`.
- Avisos de terceiros e bibliotecas LGPL do `.AppImage` incluídos em `NOTICE` e `THIRD_PARTY_LICENSES.md`.
