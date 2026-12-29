<p align="center">
  <img src="assets/branding/skillupe-social-preview.png" alt="Skillupe: Find, update and pack agent skills." width="760">
</p>

# Skillupe (`v0.1.0-alpha`)

> **Find, update and pack agent skills.**

[English version (README.en.md)](README.en.md)

Aplicativo desktop nativo em **Rust (`Tauri v2`)** com identidade visual **preto puro e vermelho** (baseada no mascote penguin oficial em `assets/branding/`) para inventariar, atualizar com segurança, descobrir e combinar **pacotes de skills multi-CLI** (`Claude Code`, `Antigravity`, `Codex` e perfil genérico `.agents/skills`).

> **Estado atual (`v0.1.0-alpha`):** versão inicial funcional para Linux (`x86_64`, `.AppImage`) focada em validação real de fluxos. Atualizador de skills opera em modo sandbox seguro nesta fase; cobertura do catálogo GitHub e hooks por CLI possuem limites documentados abaixo.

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
- **Recomendações em 4 abas + Fila de Espera persistente:** `Skills`, `Plugins`, `Mods` (guia manual seguro sem patch automático na v1.0) e `Conectores`, com relação (`Soma`, `Melhora X`, `Substitui Y`), score composto auditável (GitHub separado de fontes externas; dado ausente nunca conta como zero), forks agrupados expansíveis e Fila que nunca instala automaticamente.
- **Snapshot auditável + modo offline:** `manifest.json` com data/hora, exclusões por categoria, lacunas conhecidas e verificação `SHA256SUMS`, operando offline a partir do último cache válido.

## Instalação do `.AppImage` (Linux `x86_64`)

1. Baixe `Skillupe_0.1.0_amd64.AppImage` e `SHA256SUMS` na página de Releases (quando publicada) ou gere localmente com `./scripts/build-appimage-local.sh`.
2. Verifique a integridade antes de executar:
   ```bash
   sha256sum -c SHA256SUMS --ignore-missing
   ```
   Checksum vigente do build de referência `v0.1.0-alpha` (`78,05 MiB` / `79 MB`):
   ```text
   64fb94b223edc900090ffae6331cdc4b963f0ff28b10e358e0c86950025f7d37  Skillupe_0.1.0_amd64.AppImage
   ```
3. Dê permissão de execução e abra o aplicativo:
   ```bash
   chmod +x Skillupe_0.1.0_amd64.AppImage
   ./Skillupe_0.1.0_amd64.AppImage
   ```
   Em distros sem FUSE2 instalado, execute com `--appimage-extract-and-run`.

## Executar a partir do código-fonte (Linux)
```bash
cargo run --manifest-path src-tauri/Cargo.toml
```

Build local reproduzível do `.AppImage` em container Ubuntu 22.04 (`podman` rootless ou `docker`) e atualização do snapshot local:
```bash
# 1. Gerar .AppImage Linux e SHA256SUMS em dist/
./scripts/build-appimage-local.sh

# 2. Gerar/atualizar snapshot auditável local em ~/.cache/skillupe/snapshot/
./scripts/update-snapshot-local.sh
```

Unidades `systemd --user` opcionais para atualização diária local ficam em `packaging/systemd/` (desativadas por padrão). Os workflows em `.github/workflows/` são mantidos como referência inativa.

## Privacidade e segurança
- **100% autônomo e sem telemetria:** nenhum dado local do usuário é enviado para fora ou incluído em snapshots.
- **Zero segredos gravados:** chaves de API e tokens (`sk-`, `ghp_`, `github_pat_`, `AIza`, `AKIA`, chaves PEM) são bloqueados no gerador de `SKILL.md`, manifesto, snapshot e logs; token GitHub pessoal é opcional e fica apenas em memória na sessão.
- **Consentimento explícito:** o Skillupe não altera configurações de CLIs, hooks pessoais ou skills locais sem confirmação do usuário na interface.

## Limitações honestas (`v0.1.0-alpha`)
- **Cobertura do snapshot:** sem promessa de "100% do GitHub". O repositório traz `snapshot-demo/` (`21` skills reais de `5` repos) como fallback; a coleta local controlada (`scripts/update-snapshot-local.sh`) atingiu `136` skills em `20` repositórios públicos, sujeita aos limites do GitHub Code Search (`< 384 KB`, apenas branch padrão, sem repositórios privados).
- **Hooks por CLI:** comportamento alvo testável, nunca garantia absoluta do modelo. Validação completa de Claude pós-compactação, Antigravity `hooks.json` global e Codex autenticado continua em evolução.
- **Atualizador em modo sandbox:** nesta alpha, os testes de quarentena, edição local e rollback operam em sandbox isolado (`~/.cache/skillupe/updater-sandbox`) para proteger skills reais até a validação em produção.
- **Recursos (RAM e tamanho):** `.AppImage` atual tem `78,05 MiB` (`79 MB`) devido ao empacotamento de `WebKit2GTK 4.1` para portabilidade entre distros; memória em `--release` medida em `277,0 MB` (processo principal) / `753,4 MB` (árvore completa WebKit2GTK em KDE Wayland).
- **Plataformas:** `v0.1.0-alpha` cobre apenas Linux `x86_64`. Windows e macOS ficam para `v1.1+`.

## Licença (Open Source · GNU AGPL-3.0-or-later)
O Skillupe é **open source** sob a **GNU Affero General Public License v3.0 ou posterior (`AGPL-3.0-or-later`)**.

- **Código-fonte:** você pode usar, estudar, copiar, modificar e distribuir o software e derivados (incluindo forks) sob `AGPL-3.0-or-later`, preservando código-fonte correspondente e avisos.
- **Marca e mascote reservados:** o nome **Skillupe**, o mascote penguin vermelho (`assets/branding/`), o ícone oficial (`src-tauri/icons/icon.png`) e a identidade visual oficial continuam reservados em [TRADEMARK.md](TRADEMARK.md) (forks modificados não podem se apresentar como oficiais).
- **Contribuições:** via fork e Pull Request em `github.com/epzlo/skillupe` com DCO (`git commit -s`), conforme [CONTRIBUTING.md](CONTRIBUTING.md).

Documentação complementar: [LICENSE](LICENSE), [NOTICE](NOTICE), [TRADEMARK.md](TRADEMARK.md), [SECURITY.md](SECURITY.md), [CONTRIBUTING.md](CONTRIBUTING.md) e [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).
