# Licenças de Terceiros e Auditoria de Compatibilidade com AGPL-3.0-or-later

Auditoria executada em `2026-12-29` via `cargo metadata` sobre todas as **390** dependências transitivas em `src-tauri/Cargo.lock` em face da **GNU AGPL-3.0-or-later**.

## Resultado da Auditoria Rust (`390` crates)
- **Conflitos bloqueantes:** **`0`**.
- **Crates permissivas (`383`):** `MIT`, `Apache-2.0`, `BSD-3-Clause`, `0BSD`, `Zlib`, `Unlicense`, `Unicode-3.0` + `r-efi` (`MIT OR Apache-2.0 OR LGPL-2.1-or-later`). Todas diretamente compatíveis com `AGPL-3.0-or-later` (incluindo `Apache-2.0`).
- **Crates sob `MPL-2.0` (`5`):** `cssparser`, `cssparser-macros`, `dtoa-short`, `option-ext`, `selectors` (transitivas de `tauri`/`dirs`). **Compatíveis com `AGPL-3.0-or-later`**: a Seção 1.12 da MPL-2.0 define `AGPL-3.0+` expressamente como *Secondary License* compatível.

## Bibliotecas Dinâmicas de Sistema no Linux (`.AppImage`)
- `webkit2gtk-4.1` (`LGPL-2.1` + `BSD`), `gtk+-3.0` (`LGPL-2.1`), `libsoup-3.0` (`LGPL-2.0`), `librsvg` (`LGPL-2.1`).
- Compatíveis com `AGPL-3.0-or-later` por ligação dinâmica (`.so`) no `.AppImage`; manter os avisos de licença em `NOTICE` e `THIRD_PARTY_LICENSES.md` junto do pacote.

## Fontes e Ícones
- **Inter / Inter Display** (`rsms/inter`): `SIL OFL 1.1` (compatível como ativo de fonte separado; incluir `OFL.txt` quando embutida).
- **JetBrains Mono** (`JetBrains/JetBrainsMono`): `SIL OFL 1.1` (código `Apache 2.0`).
- **Nerd Fonts / JetBrainsMono NFP** (`ryanoasis/nerd-fonts`): `MIT` + `SIL OFL 1.1`.
- **Ícones da UI e Badges (Etapa 5):**
  - 57 ícones base (`15` categorias + `4` tipos + `CPU TODOS` + `Genérico` + `12` ícones de navegação/rodapé/busca/metadados + `24` ícones de ação) gerados pelo mantenedor no Gemini (Nano Banana 3), preservados em `assets/branding/icons-raw/`, recortados, limpos e padronizados em `ui/assets/badges/` e `assets/branding/badges/` (com simplificação geométrica local em `ai-ml`, `mobile`, `type-connector` e `productivity-business` para legibilidade em `14px`/`16px`).
  - `CLAUDE`, `AGY` e `CODEX`: marcas oficiais de Anthropic, Google e OpenAI são proprietárias sem licença livre compatível com redistribuição em binário `AGPL-3.0-or-later`; por isso, o Skillupe usa 3 símbolos geométricos neutros preenchidos próprios (`compat-claude.png`, `compat-agy.png`, `compat-codex.png`) acompanhados do nome escrito na badge.
  - SVGs estruturais auxiliares próprios do Skillupe (zero ícones de terceiros).
