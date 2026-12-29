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
- **Ícones da UI:** SVGs próprios criados para o Skillupe (zero ícones de terceiros).
