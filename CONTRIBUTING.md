# Contribuindo com o Skillupe

O Skillupe é **open source** sob a licença **GNU AGPL-3.0-or-later**. Todas as contribuições oficiais entram por **fork** e **Pull Request** no repositório oficial (`github.com/epzlo/skillupe`), com revisão do mantenedor.

## 1. Fluxo de contribuição
1. Faça um **fork** de `github.com/epzlo/skillupe` e crie um **branch** descritivo a partir de `main`.
2. Implemente a mudança e rode os testes locais:
   ```bash
   cargo test --release --manifest-path src-tauri/Cargo.toml
   ```
3. Verifique a interface em `360px`, `768px` e `1440px` com `axe-core` e `pt-BR`/`en-US` quando alterar UI.
4. Assine todos os commits com **DCO (`Signed-off-by`)**:
   ```bash
   git commit -s -m "tipo: resumo objetivo"
   ```
5. Abra um **Pull Request** contra `main` no repositório oficial. A revisão segue `.github/CODEOWNERS` (`@epzlo`) e branch protection.

## 2. Regras de qualidade e marca
- Respeite `DESIGN.md`, `SECURITY.md` e `TRADEMARK.md`.
- Nunca inclua segredos, tokens ou dados pessoais em fixtures, testes ou snapshots.
- **Nota sobre CLA:** o projeto usa DCO (`Signed-off-by`); um CLA opcional só será avaliado no futuro caso haja necessidade de relicenciamento pelo mantenedor.
