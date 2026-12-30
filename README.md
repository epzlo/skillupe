<p align="center">
  <img src="assets/branding/skillupe-social-preview.png" alt="Skillupe: Find, update and pack agent skills." width="760">
</p>

# Skillupe (`v0.1.0-alpha`)

> **Find, update and pack agent skills.**

[English version (README.en.md)](README.en.md)

Aplicativo desktop nativo em **Rust (`Tauri v2`)** com identidade visual **preto puro e vermelho** (baseada no mascote penguin oficial em `assets/branding/`) para inventariar, atualizar com segurança, descobrir e combinar **pacotes de skills multi-CLI** (`Claude Code`, `Antigravity`, `Codex` e perfil genérico `.agents/skills`).

> **Estado atual (`v0.1.0-alpha`):** versão alpha funcional para Linux (`x86_64`, `.AppImage`) com catálogo real em 3 camadas, sincronização pública somente leitura com Supabase, badges coloridas com ícones preenchidos e atualizador em modo sandbox seguro.

## Capturas da interface (`v0.1.0-alpha`)

| Montador de Pacotes | Destaques / Explorar |
|---|---|
| ![Montador de Pacotes do Skillupe](assets/screenshots/montador.png) | ![Destaques e recomendações do Skillupe](assets/screenshots/destaques.png) |

| Detalhe com Score Auditável | Quarentena e Atualizador |
|---|---|
| ![Detalhe com score composto auditável](assets/screenshots/detalhe.png) | ![Quarentena com diff e sandbox seguro](assets/screenshots/quarentena.png) |

## O que o Skillupe faz
- **Montador de Pacotes (Visão Padrão + Visão em Diagrama):** combine múltiplas skills em um único `SKILL.md` orquestrador para uso conjunto contínuo na sessão até pedido explícito de parada (`/nome` ou menção em Claude Code e Antigravity; `$nome` oficial ou menção em Codex).
- **Inventário real multi-CLI:** detecta skills instaladas nas raízes reais dos CLIs, deduplicando symlinks por `realpath`, preservando homônimas e sinalizando `Local / Autoral` e `Via varredura`.
- **Atualizador Híbrido + Quarentena + Rollback:** auto-update atômico com snapshot prévio para updates limpos; quarentena com diff para scripts, binários, hooks, MCP, comandos shell, URLs novas, troca de origem ou diffs acima de 500 linhas; proteção de edição local (3 opções); skill em uso sem interromper sessão; ignorar versão ruim; e rollback exato em 1 clique.
- **Catálogo em 4 categorias de tipo + Fila de Espera persistente:** `Skills`, `Plugins`, `Mods` (guia manual seguro sem patch automático na v1.0) e `Conectores/MCP`, com badges visuais de compatibilidade baseadas em evidência (`TODOS`, `CLAUDE`, `AGY`, `CODEX`, `GENÉRICO`), score composto auditável (dado ausente nunca conta como zero), forks agrupados expansíveis e Fila que nunca instala automaticamente.
- **Interface bilíngue (`pt-BR` e `en-US`):** troca instantânea no topo, navegação por teclado (`Alt+1` a `Alt+5`) e acessibilidade validada com `axe-core` (`0 violations` e `0 incomplete` em `360px`, `768px` e `1440px`).

## Arquitetura do Catálogo em 3 Camadas (Números Reais)

A coleta multi-camada sobre `1.199` de `1.200` repositórios públicos candidatos do GitHub (com particionamento mensal `pushed:YYYY-MM` e sparse clone para mega-repositórios acima de `80 MB`) mais o Official MCP Registry produziu **`155.960` itens reais** (`33,08 MB` gzip / `~564 MB` JSONL descomprimido). Para manter abertura rápida offline e respeitar os limites do Supabase Free (`500 MB`), o catálogo usa 3 camadas:

1. **Snapshot embutido leve no `.AppImage` (`snapshot-bundled/`, `12.000` itens, `4,2 MB` gzip):**
   - Inclui `100%` dos `1.257` plugins, `100%` dos `100` mods, `100%` dos `333` conectores MCP e as `10.310` skills prioritárias por score auditável (incluindo `500` em quarentena).
   - Em `pt-BR`, `11.799` descrições já estão traduzidas (`5.323` cache hits + `6.476` novas via CTranslate2 + SentencePiece offline), `136` já eram em português e `65` ficam em fallback honesto para o original em inglês.
   - Tanto o catálogo embutido quanto o cache sincronizado do Supabase rodam paginados no motor Rust (`48` cards por página, `~5 ms` em consulta quente, `~1 ms` no detalhe sob demanda), sem trafegar `12.000` objetos para o WebView.
2. **Catálogo completo como Asset da Release (`catalog-full.jsonl.gz`, `155.960` itens, `33,08 MB` gzip):**
   - Preserva integralmente os `155.960` itens (`154.270` skills, `1.257` plugins, `100` mods, `333` conectores MCP, `40.471` forks exatos agrupados, `47.422` itens em grupos homônimos, `13.119` marcados para quarentena e `38.367` em `Não categorizado` após a taxonomia `v2.1.0`), sem corte silencioso, com `manifest-full.json` e `SHA256SUMS`.
   - Pode ser baixado direto em **Configurações (`Alt+5`)** ou importado de pasta local offline com validação `SHA-256` e cache atômico (`~/.cache/skillupe/full-catalog/`). A busca roda paginada no motor Rust (`48` cards por página, `~32 ms` em memória após `~1,07 s` na carga fria, `~27 ms` por detalhe em streaming), sem carregar `564 MB` na interface e com fallback automático para os `12.000` itens embutidos.
3. **Banco Supabase público somente leitura + Worker contínuo em VM Azure:**
   - O app já vem pré-configurado somente com a URL pública e a `publishable key` com RLS somente leitura (`public_catalog_feed`). Nenhuma chave secreta entra no app, no repositório ou na release.
   - Um worker contínuo em VM Ubuntu (`B2ats v2` na Azure, scripts em `packaging/azure-worker/`) atualiza o catálogo diária e semanalmente, traduz descrições novas `en -> pt` com cache por hash SHA-256 e publica no Supabase.
   - O app sincroniza incrementalmente (`last_synced_at_utc`) mantendo cache local atômico com `SHA256SUMS` e fallback offline intacto.

Detalhes técnicos em [docs/CATALOG_DELIVERY.md](docs/CATALOG_DELIVERY.md) e [docs/SUPABASE_CATALOG_ARCHITECTURE.md](docs/SUPABASE_CATALOG_ARCHITECTURE.md).

## Instalação do `.AppImage` (Linux `x86_64`)

1. Baixe `Skillupe_0.1.0_amd64.AppImage` e `SHA256SUMS` na página de [Releases](https://github.com/epzlo/skillupe/releases/tag/v0.1.0-alpha).
2. Verifique a integridade antes de executar:
   ```bash
   sha256sum -c SHA256SUMS --ignore-missing
   ```
   Checksum oficial de `v0.1.0-alpha` (`82,77 MiB` / `83 MB`):
   ```text
   a47df561edfedf4bf95cdba09bbe518763f890e70d961a9ae068424d04ed477d  Skillupe_0.1.0_amd64.AppImage
   ```
3. Dê permissão de execução e abra o aplicativo:
   ```bash
   chmod +x Skillupe_0.1.0_amd64.AppImage
   ./Skillupe_0.1.0_amd64.AppImage
   ```
   Em distros sem FUSE2 instalado, execute com `--appimage-extract-and-run`. Em Wayland com GPUs que apresentem erro de DMABUF no WebKit2GTK, use `WEBKIT_DISABLE_DMABUF_RENDERER=1 ./Skillupe_0.1.0_amd64.AppImage`.

## Executar e compilar a partir do código-fonte (Linux)
```bash
cargo run --manifest-path src-tauri/Cargo.toml
```

Build local reproduzível do `.AppImage` em container Ubuntu 22.04 (`podman` rootless ou `docker`):
```bash
./scripts/build-appimage-local.sh
```

## Privacidade e segurança
- **Sem telemetria:** nenhum dado local do usuário é enviado para fora ou incluído em snapshots.
- **Zero segredos no app ou repositório:** chaves de API e tokens (`sk-`, `ghp_`, `github_pat_`, `sb_secret_`, `service_role`, chaves PEM) são bloqueados no gerador de `SKILL.md`, manifesto, snapshot, sincronização e logs. Token GitHub pessoal é opcional e fica somente em memória.
- **Links externos validados:** abertura de URLs no navegador padrão aceita apenas `http://` e `https://` via comando Rust validado, sem shell arbitrário.

## Limitações honestas (`v0.1.0-alpha`)
- **Cobertura do GitHub:** não prometemos "todas as skills do GitHub". A coleta atual cobre `1.199` repositórios públicos (`155.960` itens) e respeita os limites da API do GitHub (arquivos `< 384 KB`, branch padrão, apenas repositórios públicos).
- **Tradução `en -> pt`:** o snapshot embutido de `12.000` itens está traduzido em sua maioria (`11.799` traduzidos + `136` nativos + `65` fallback em inglês). As `139.601` descrições únicas do catálogo completo de `155.960` itens não estão todas traduzidas nesta alpha e seguem no pipeline contínuo do worker.
- **Hooks por CLI:** comportamento alvo testável, nunca garantia absoluta do modelo. Validação completa de Claude pós-compactação, Antigravity `hooks.json` global e Codex autenticado continua em evolução.
- **Atualizador em modo sandbox:** nesta alpha, quarentena, edição local e rollback operam em sandbox isolado (`~/.cache/skillupe/updater-sandbox`) para proteger skills reais.
- **Recursos e plataformas:** `.AppImage` tem `82,77 MiB` (`83 MB`) devido ao `WebKit2GTK 4.1` empacotado. `v0.1.0-alpha` suporta apenas Linux `x86_64`; Windows e macOS ficam para `v1.1+`.

## Licença e Marca (Open Source · GNU AGPL-3.0-or-later)
O Skillupe é **open source** sob a **GNU Affero General Public License v3.0 ou posterior (`AGPL-3.0-or-later`)**.

- **Código-fonte:** você pode usar, estudar, copiar, modificar e distribuir o software e derivados (incluindo forks) sob `AGPL-3.0-or-later`, preservando código-fonte correspondente e avisos.
- **Marca e mascote reservados:** o nome **Skillupe**, o mascote penguin vermelho (`assets/branding/`), o ícone oficial (`src-tauri/icons/icon.png`) e a identidade visual oficial permanecem reservados em [TRADEMARK.md](TRADEMARK.md) (forks modificados não podem se apresentar como oficiais).
- **Contribuições:** via fork e Pull Request em `github.com/epzlo/skillupe` com DCO (`git commit -s`), conforme [CONTRIBUTING.md](CONTRIBUTING.md).

Documentação complementar: [LICENSE](LICENSE), [NOTICE](NOTICE), [TRADEMARK.md](TRADEMARK.md), [SECURITY.md](SECURITY.md), [CONTRIBUTING.md](CONTRIBUTING.md) e [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
