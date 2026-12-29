# Design System: Skillupe (Preto Puro + Vermelho do Penguin)

> Registrado exclusivamente com a direção visual, a branding oficial e os componentes aprovados pelo André (`UX-D1` a `UX-D9`, `NAME-D1` e `BRAND-D1`). A identidade anterior *Alcateia Noturna* (`#0B0C0F` + latão + cobre + ciano) foi substituída por `BRAND-D1` em `29/dez/2026`.

## Overview
A identidade visual oficial do **Skillupe** (*Find, update and pack agent skills.*) combina **preto puro (`#000000`)**, **vermelho derivado diretamente da folha de branding do penguin (`#AA0C23`)** e **textos claros de alta legibilidade (`#F5F5F5` / `#B8B8B8`)**. Vermelho é destaque funcional e estrutural, nunca cor de texto corrido. Nenhum estado importante depende só de cor: todo estado combina selo textual, ícone SVG próprio e tratamento de borda/estilo distinto.

## Colors (Paleta Oficial `BRAND-D1`)

### Neutral (Superfícies Preto Puro e Leitura Clara)
- `--bg-canvas`: `#000000` (fundo base da janela, preto puro)
- `--bg-rail`: `#050505` (sidebar esquerda, barra superior e zonas laterais)
- `--bg-surface`: `#0A0A0A` (cards, colunas do diagrama, painéis e dock)
- `--bg-elevated`: `#111111` (cards em hover, modais, gavetas, inputs e controles ativos)
- `--border-subtle`: `#262626` (divisórias estruturais nítidas sem azul ou cinza leitoso)
- `--border-strong`: `#3A3A3A` (bordas de realce neutro, controles em foco secundário e separadores)
- `--text-primary`: `#F5F5F5` (títulos, nomes de skills, valores críticos e leitura principal)
- `--text-secondary`: `#B8B8B8` (descrições, subtítulos e metadados com contraste AA amplo sobre preto puro)
- `--text-muted`: `#8A8A8A` (rótulos auxiliares, atalhos e legendas secundárias)

### Brand Red (Amostrado da Folha Real `assets/branding/skillupe-branding-sheet.png`)
- `--brand-red-sampled`: `#AA0C23` (vermelho dominante real amostrado do traço do penguin; mediana `#AA1226`)
- `--brand-red`: `#C4122B` (botão de ação principal, contraste AA com texto `#FFFFFF`)
- `--brand-red-vivid`: `#FF2A3C` (ícones de destaque, bordas ativas, arcos selecionados, anel de score, links e borda externa de foco)
- `--brand-red-deep`: `#7A0919` (borda de botão primário e acento profundo)
- `--brand-red-subtle`: `rgba(170, 12, 35, 0.14)` (realce translúcido de card/item ativo ou em quarentena)

### Semantic States & Focus (Sem Paletas Paralelas)
- **Ação principal / item incluído / ativo:** fundo `--brand-red` (`#C4122B`) com texto `#FFFFFF`, ou superfície `--brand-red-subtle` com borda sólida `--brand-red-vivid` (`#FF2A3C`).
- **Quarentena / risco / conflito:** superfície `--brand-red-subtle`, **borda tracejada (`dashed`)** `--brand-red-vivid`, prefixo textual obrigatório `[!]` e ícone SVG de alerta.
- **Estados informativos (`Auto OK`, `Pronta em uso`, `Editada local`, `Local / Autoral`, `Versão ignorada`):** superfícies neutras `#111111` com bordas `#3A3A3A` (ou tracejada/pontilhada conforme o estado), ícone SVG distinto e rótulo textual claro em `#F5F5F5` / `#B8B8B8`. Zero latão, cobre, ciano, azul, verde ou amarelo na UI própria do Skillupe.
- **Foco de teclado (`:focus-visible`):** duplo anel inconfundível (`outline: 2px solid #F5F5F5; outline-offset: 2px; box-shadow: 0 0 0 5px #FF2A3C`), contrastando sobre qualquer superfície preta ou vermelha e impossível de confundir com seleção estática.

### Named Rules
1. **Vermelho é destaque, nunca leitura longa:** títulos, parágrafos, descrições de skills e logs técnicos permanecem em `#F5F5F5` e `#B8B8B8`.
2. **Nunca só cor:** todo estado, alerta e contador exige rótulo textual claro, ícone SVG próprio e diferenciação estrutural (borda sólida vs tracejada vs pontilhada).
3. **Sem cores estranhas à marca:** removidas todas as cores legadas de *Alcateia Noturna* (`#0B0C0F`, `#E2B86B`, `#C25B44`, `#7BF0B8`, `#F8C66B`, `#7CC4FA`).
4. **Zero gradientes decorativos:** fundos planos opacos em preto puro e cinzas neutros quase pretos para contraste AA previsível.

## Branding Oficial: Mascote Penguin (`BRAND-D1`)
- **Folha original preservada (intocada):** `assets/branding/skillupe-branding-sheet.png` (`1344x756`, RGBA transparente).
- **10 variações recortadas com transparência limpa (sem halo, margem segura 10%):** `assets/branding/variants/skillupe-penguin-01.png` até `skillupe-penguin-10.png` (cópias de runtime `256x256` em `ui/assets/branding/`).
- **Folha de contato numerada para conferência:** `assets/branding/skillupe-contact-sheet.png`.
- **Social preview do repositório (`1280x640`):** `assets/branding/skillupe-social-preview.png`.
- **Ícone principal do app escolhido: Variação `08` (`skillupe-penguin-08.png`).**
  - **Justificativa objetiva:** postura frontal simétrica, sentada, segurando o cubo com olho ao centro. Em testes de redução (`16, 24, 32, 48, 64, 128, 256, 512, 1024px`), é a variação com silhueta mais compacta, centrada e legível em tamanhos mínimos (`16px` a `32px`), sem extremidades finas perdidas nas bordas.
  - **Troca fácil:** basta trocar o índice da variação no script de geração de ícones (`assets/branding/icons/skillupe-icon-*.png`, `src-tauri/icons/*` e `ui/assets/branding/favicon.png`) caso o André prefira outra variação.

### Mapa Oficial das 10 Variações (Baseado nas Poses Reais Visíveis)
| # | Arquivo | Pose observada na folha | Uso oficial no Skillupe |
|---|---|---|---|
| `01` | `skillupe-penguin-01.png` | Inclinado à frente em movimento rápido estendendo o cubo | Carregamento, sincronização e atualização de snapshot |
| `02` | `skillupe-penguin-02.png` | Caminhando para a direita carregando o cubo | Fluxo de Fila de Espera e preparação de pacote |
| `03` | `skillupe-penguin-03.png` | Frontal erguendo o cubo no alto | Sucesso, `Pacote pronto` e atualização concluída |
| `04` | `skillupe-penguin-04.png` | Inclinado para baixo inspecionando o cubo no chão | Quarentena, risco e conflito (sempre junto de `[!]` e texto) |
| `05` | `skillupe-penguin-05.png` | Deslizando de barriga segurando o cubo | Destaques / Explorar e recomendações |
| `06` | `skillupe-penguin-06.png` | De pé de perfil apresentando o cubo | Destaque do Montador, README e social preview |
| `07` | `skillupe-penguin-07.png` | Posicionando o cubo sobre base em grade | Inventário local e instalação concluída |
| `08` | `skillupe-penguin-08.png` | Frontal simétrico sentado segurando o cubo ao centro | **Ícone principal do app** (`AppImage`, Tauri, janela, barra de tarefas, favicon, logo da sidebar) |
| `09` | `skillupe-penguin-09.png` | Frontal andando adiante com o cubo centralizado | Estados vazios (fila vazia, catálogo sem resultados, inventário vazio) |
| `10` | `skillupe-penguin-10.png` | Caminhando carregando o cubo sobre o ombro | Configurações, Sobre e ajuda |

### Regras de Uso do Mascote
1. **No máximo 1 variação em destaque por tela ou estado:** o ícone `08` na sidebar funciona como assinatura compacta (`28x28`), e a tela ativa pode exibir no máximo 1 variação contextual complementar.
2. **Nunca substituir ícones funcionais:** estrelas, forks, busca, filtro, quarentena, rollback, fila e ações continuam usando ícones SVG próprios minimalistas.
3. **Sem alterações gráficas:** nunca adicionar texto sobre o penguin, nunca mudar o vermelho para outra cor, nunca aplicar gradientes ou distorcer a proporção `1:1`.
4. **Acessibilidade:** variações decorativas de apoio usam `alt=""` com `aria-hidden="true"` quando o título adjacente já nomeia o contexto; o logo principal usa `alt="Skillupe"`.

## Typography
- **Títulos estruturais (`--font-display`):** `Inter Display`, `Inter`, sistema sans-serif (`600`, `letter-spacing: -0.01em`).
- **Corpo e controles (`--font-sans`):** `Inter`, sistema sans-serif (`400`, `500`, `600`).
- **Código, comandos, origens e caminhos (`--font-mono`):** `JetBrainsMono NFP`, `JetBrains Mono`, monospace (`400`, `600`).
- **Hierarquia:** títulos de seção `18px` (`1.3`), títulos de painel/card `15px` (`1.35`), corpo/botões `13.5px` a `14px` (`1.5`), metadados técnicos `12px` a `12.5px` (`1.45`).
- **Elasticidade bilíngue (`H1`, `UX-D3`):** suporte completo a `pt-BR` e `en-US` sem truncar rótulos essenciais.

## Layout & Shell (`UX-D2`, `UX-D3`)
- **Escala de espaçamento:** múltiplos de `4px` (`4 / 8 / 12 / 16 / 24 / 32`).
- **Raios precisos:** `6px` (`--radius-panel`) para painéis, cards e modais; `3px` (`--radius-control`) para botões, inputs, nós e badges.
- **Sidebar Esquerda Oficial (`UX-D3`):** `Explorar` (`Destaques`, `Skills`, `Plugins`, `Mods`, `Conectores`) e `Gestão` (`Montador de Pacotes`, `Fila de Espera`, `Inventário e Quarentena`, `Configurações`), recolhível em 1 clique no Montador/Diagrama; em janela estreita vira gaveta acessível fechável por `Escape` com retorno de foco.
- **Topo Limpo e Compacto (`UX-D2`, `UX-D3`):** busca simples sempre visível, pílula compacta de saúde do atualizador (acesso em 1 clique à Quarentena), seletor de CLI e botão de idioma (`>= 44px`).
- **Abertura no Montador de Pacotes (`D2`, `UX-D2`):** Manifesto Vivo fechado por padrão; dock inferior opcional recolhido por padrão apenas no Montador; inventário principal em cards grandes no destino `Inventário e Quarentena`.
- **Atalhos configuráveis:** `Alt+1` (Montador), `Alt+2` (Destaques), `Alt+3` (Fila de Espera), `Alt+4` (Inventário e Quarentena), `Alt+5` (Configurações).

## Components Aprovados (`UX-D4` a `UX-D9`)
1. **Barra de Contexto em 2 Linhas + Gaveta Inline do Hook (`UX-D4`):** CLI explícito sempre visível; `Site` liga todas as categorias relacionadas e recortes específicos podem ser combinados; seleções fora do recorte ficam pausadas e visíveis; gaveta do hook por CLI com consentimento separado, remoção e limpeza de órfãos.
2. **Visão Padrão e Diagrama sincronizados + Modal Lateral (`UX-D5`):** sincronia total de seleção/filtros/foco; arcos vermelhos ativos (`#FF2A3C`) e recomendados neutros (`#B8B8B8`); modal lateral anti-colisão acessível por hover, foco ou clique.
3. **Painel Lateral de Manifesto Vivo e Exportação (`UX-D6`):** estados `Rascunho` -> `Gerado com pendências` -> `Pacote pronto`, prévia completa do `SKILL.md`, escopo só onde comprovado e ciência de MCP por CLI.
4. **Cards de Recomendações + Detalhe Auditável (`UX-D7`):** cards grandes limpos com no máximo 1 selo de relação; página de detalhe com medidor circular de score vermelho (`#FF2A3C`), cards visuais de métricas, forks agrupados expansíveis e ordenação pura.
5. **Fila de Espera e Inventário em Cards + Detalhe Seguro (`UX-D8`):** adicionar à fila nunca instala; confirmação em lote no topo da Fila; comparação lado a lado, diff de quarentena, 3 opções de edição local, rollback em 1 clique, `Via varredura` e nota de raiz excluída no detalhe.
6. **Configurações em Cards + Contrato dos 18 Estados (`UX-D9`):** 4 grupos limpos e cobertura dos 18 estados obrigatórios (`offline`, `rate limit`, cache com timestamp, `aguardando conexão`, `falha sem corrupção`, `gerado com pendências`).

## Motion
- Transições curtas e funcionais (`120ms` a `160ms`, apenas `opacity` e `transform`).
- Respeito estrito a `prefers-reduced-motion: reduce`.

## Histórico de Decisões Visuais
- **2026-12-28 (`UX-D1` a `UX-D3`):** aprovada inicialmente a Direção B (*Alcateia Noturna*).
- **2026-12-29 (`UX-D2`/`UX-D3` revisadas + `UX-D4` a `UX-D9`):** adotado o shell de catálogo nativo (sidebar esquerda recolhível, busca fixa no topo, cards grandes, seção `"Você pode querer testar..."`, inventário em cards, dock opcional recolhido só no Montador).
- **2026-12-29 (`BRAND-D1 [APROVADO]`):** *Alcateia Noturna* substituída pela branding oficial do **Skillupe**: preto puro (`#000000`), vermelho amostrado do penguin (`#AA0C23` / `#C4122B` / `#FF2A3C` / `#7A0919`), textos claros (`#F5F5F5` / `#B8B8B8`), 10 variações recortadas do penguin em `assets/branding/variants/` e variação `08` como ícone principal do app.
