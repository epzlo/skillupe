# Product: Skillupe

> Especificação de produto do Skillupe com as decisões de escopo, segurança, compatibilidade e acessibilidade.

## Platform
- Aplicativo desktop nativo com estética dark.
- **v1.0:** Linux nativo distribuído em `.AppImage` (validado em ambiente limpo com checksum).
- **v1.1+:** versões nativas para Windows e macOS.
- Repositório público open-source no GitHub (`github.com/epzlo/skillupe`).

## Stack
- Linguagem obrigatória: **Rust** (foco em desempenho máximo, virtualização fluida em listas grandes e baixo consumo de memória).
- Framework/crate de interface gráfica, estratégia de indexação GitHub e empacotamento de fontes no `.AppImage`: reservados para definição e prova técnica na **Parte 3** (nenhum código ou dependência permitido antes da aprovação integral do plano).

## Users
- **Usuário principal (`D1`):** desenvolvedor público multi-CLI que utiliza um ou mais agentes de linha de comando (como Antigravity, Claude Code, Codex e ferramentas compatíveis com `.agents/skills`) e precisa manter suas skills seguras, atualizadas e agrupadas em pacotes prontos por contexto de trabalho.
- **Autonomia total (`D1`):** 100% independente de vaults ou ferramentas pessoais externas; zero gravação de logs externos pessoais na v1.0.

## Product Purpose
Tornar imediato e seguro:
1. Manter **100% das skills instaladas** sempre atualizadas automaticamente para updates limpos, coexistindo permanentemente com botão manual para aplicação imediata, exceções, quarentena de segurança com diff e rollback em 1 clique (`D4`, `D5`).
2. Descobrir todas as skills de agente disponíveis no GitHub (sem corte silencioso), além de recomendações separadas em 4 abas (**Skills**, **Plugins**, **Mods**, **Conectores**) com **Fila de Espera** persistente para revisão, comparação e substituição segura (`D7`, `D8`).
3. Montar e ativar **pacotes de skills** (na Visão Padrão ou na Visão em Diagrama por colunas encadeadas explicáveis) que geram um `SKILL.md` orquestrador; ao ser ativado uma única vez por comando ou menção no prompt, todas as skills selecionadas atuam juntas durante toda a sessão até pedido explícito para parar (`D6`).

## Positioning
Gerenciador, atualizador com quarentena de supply-chain e orquestrador visual de pacotes de skills multi-CLI: combina cobertura máxima auditável do GitHub com transparência estrita de compatibilidade por CLI e operação local sem caixa-preta.

## Operating Context
- Uso recorrente em desktop (janelas amplas e janelas estreitas de gerenciadores de janela em tiling), muitas vezes em paralelo a terminais com sessões de CLIs abertas (que nunca devem ser interrompidas por atualizações automáticas: `D4`).
- Operação contínua online, offline ou sob rate limit da API do GitHub (`H3`): inventário local, rollback, pacotes já criados, fila de espera e último snapshot do catálogo permanecem funcionais offline exibindo data, hora e estado de frescor do cache, marcando ações dependentes de rede como aguardando conexão.

## Capabilities and Constraints
- **CLIs na v1.0 (`D2`):** suporte completo para **Antigravity**, **Claude Code** e **Codex**; suporte ao perfil genérico **`.agents/skills`** exibindo claramente o nível real de compatibilidade comprovado, sem prometer recursos não padronizados (como hooks pós-compactação ou escopo de workspace não comprovado: `D6`, `H2`).
- **Sintaxe real por CLI (`D6`):** `/nome` ou menção no Claude Code e Antigravity; `$nome` oficial ou menção no Codex (`/nome` legado apenas como opção explícita onde a versão instalada ainda suportar, sem promessa futura).
- **Segurança inegociável (`D4`, `D7`, `D8`):** quarentena obrigatória no botão com diff para scripts, binários, hooks, MCP, comandos shell, permissões, troca de origem/mantenedor, URLs novas, instruções novas de comando/permissão em Markdown ou diffs anômalos. Proibição absoluta de gravar segredos ou chaves de API em `SKILL.md`, manifestos ou logs.
- **Mods sem formato padrão (`D3`):** descoberta, fila e instalação guiada segura na v1.0; patch automático apenas em v1.1+ após desenho, testes e aprovação.

## Brand Commitments
- **Zero omissão ou ação silenciosa:** nenhuma skill do GitHub escondida por nota de corte oculta (`D7`), nenhuma edição local sobrescrita em silêncio (`D5`), nenhuma skill homônima distinta fundida silenciosamente (`D5`), nenhum item antigo apagado sem arquivamento/rollback ao substituir (`D8`), e nunca gravar pacote em dois escopos silenciosamente (`H2`).
- **Comportamento alvo testável (`D6`, `D9`):** zero promessas vagas; o sucesso da v1.0 é medido pelos 5 portões verificáveis de aceitação com orçamentos numéricos definidos na Parte 3.

## Evidence on Hand
- Inspeção local real de `~/.agents/.skill-lock.json`, `~/.claude/plugins/` e `~/.gemini/config/` comprovando as 3 origens reais de skills e symlinks compartilhados.
- Documentações primárias verificadas de Claude Code, Antigravity, OpenAI Codex CLI, especificação `agentskills.io`, limites da GitHub REST API, registry oficial MCP e relatórios públicos do incidente *LeaderboardCoup* (dez/2026).

## Product Principles
1. **Palco para criar, saúde sempre à vista (`UX-D2`, `UX-D3`):** o montador de pacotes ocupa 100% da largura horizontal do palco (com Manifesto Vivo recolhível fechado por padrão), acompanhado permanentemente pela barra fixa de atualizações no topo e pelo dock inferior redimensionável com 100% das skills instaladas.
2. **Explicabilidade total (`D7`, `D8`):** todo score mostra pesos, fontes e datas (separando GitHub de sinais externos; dado ausente não é zero); toda linha do diagrama explica compatibilidade, lacuna, complementaridade, redundância evitada e conflito.
3. **Preservação de estado (`UX-D3`):** trocar entre os 5 destinos da navegação superior nunca perde rascunho de pacote, seleções, fila de espera ou revisão em andamento.

## Accessibility & Inclusion
- **Bilíngue nativo desde a v1.0 (`H1`):** interface completa em `pt-BR` e `en-US` sem strings fixas no código, seguindo o idioma do sistema com troca manual nas configurações e layouts elásticos para textos longos nos dois idiomas.
- **Piso WCAG AA e teclado (`UX-D1`, `UX-D3`):** contraste AA garantido sobre fundo escuro, foco de teclado exclusivo e inconfundível com estados de seleção/recomendação/quarentena, atalhos configuráveis (`Alt+1..5` por padrão, sem conflito com sistema/app), ícones acessíveis sem depender exclusivamente de glifos Nerd Font, alvos confortáveis e respeito a `prefers-reduced-motion`.
