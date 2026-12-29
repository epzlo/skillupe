# Segurança e Privacidade (Skillupe)

1. **Segredos bloqueados:** padrões de tokens e chaves de API (`sk-`, `ghp_`, `gho_`, `github_pat_`, `AIza`, `AKIA`, chaves privadas PEM, `Bearer`/`api_key=`) são bloqueados antes da gravação de qualquer pacote `SKILL.md` ou manifesto.
2. **Token GitHub opcional:** nunca obrigatório para usar o Skillupe; mantido apenas em memória durante a sessão, jamais persistido em arquivos de pacote, snapshot ou logs.
3. **Quarentena de atualizações:** qualquer atualização que introduza ou altere scripts, binários, hooks, configuração MCP, comandos shell, permissões executáveis, troca de origem/mantenedor, URLs externas novas ou diffs acima de 500 linhas é retida em quarentena para revisão humana com diff.
4. **Troca atômica e rollback:** toda atualização grava snapshot prévio e executa troca atômica; falhas abortam restaurando a versão anterior sem corrupção.
5. **Hooks com consentimento explícito:** o Skillupe nunca altera configurações de CLIs sem consentimento explícito na interface, faz backup antes de editar e preserva hooks pessoais existentes.
6. **Mods sem formato padrão:** na v1.0 são exibidos com guia manual seguro; patch automático permanece bloqueado.
