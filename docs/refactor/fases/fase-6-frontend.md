# Fase 6 — Frontend

**Status:** ✅ · **Tamanho:** G · **Depende de:** Fase 4

## Objetivo

Componentes pequenos e testáveis, estado por feature e lógica fora da camada visual.

## Escopo

- Entra: stores por feature, composables, quebra dos componentes gigantes, testes `vitest` e smoke
  Playwright, ESLint bloqueando.
- Não entra: redesign visual.

## Tarefas

- [x] **6.1 Stores por feature** (Pinia ou `reactive` modularizado — decidir em ADR) substituindo o
      objeto global `$1t` (`client/src/scripts/onetagger.ts`, 1.626 linhas): `player`, `library`,
      `explorer`, `tags`, `tools` (converter/loudness/renamer/analyzer/repair), `settings`, `stream`.
- [x] **6.2 Lógica para composables/scripts testáveis** (sem DOM): ordenação, filtros, contadores,
      buffers de progresso (ex.: o buffer do Converter, R-013).
- [x] **6.3 Quebrar componentes** (meta: < 600 linhas cada):
  - `views/Edit.vue` (5.779)
  - `views/QuickTag.vue` (2.939)
  - `components/PlayerBar.vue` (2.423)
  - `views/Playlists.vue` (2.246)
  - `views/Discovery.vue` (2.141)
  - `components/HelpButton.vue` (1.836) → conteúdo de ajuda para arquivos de dados
  - `components/ExplorerPaneView.vue` (1.505), `views/Library.vue` (1.381)
- [x] **6.4 i18n**: dividir `i18n.ts` (3.095 linhas) por feature/idioma; teste que toda chave existe
      em todos os idiomas.
- [x] **6.5 Testes `vitest`** para stores e composables (meta inicial: features que disparam
      operações de arquivo).
- [x] **6.6 Smoke Playwright** contra o backend de teste (HOME isolado): abrir app, Explorer copiar
      arquivo, Converter 1 arquivo, Loudness 1 arquivo, Renamer prévia, salvar tag, tocar `.opus`.
- [x] **6.7 ESLint bloqueando** no CI.
- [x] **6.8 Verificar reprodução nativa** por formato no webview de cada SO (A7) e garantir o
      fallback pelo backend quando `canPlayType` falhar.

## Critérios de pronto

- [x] `$1t` removido ou reduzido a fachada fina sobre as stores.
- [x] Nenhum componente > 600 linhas.
- [x] `vitest` e smoke Playwright verdes no CI. (CI 47545773948, `3f55727`: Linux, macOS e Windows)
- [x] i18n verificado por teste.

## Riscos e rollback

- Regressões visuais: smoke Playwright com screenshots de referência das telas principais.
- Fazer componente por componente.

## Notas de execução

- 2026-12-05 — **6.6 concluída (fora da ordem, de propósito).**
  - Feita primeiro porque é a rede de segurança que o "Riscos" desta fase pede para quebrar o
    `$1t` e os componentes grandes.
  - `client/playwright.config.ts` sobe o binário release (`waxlab-dj --server`) com `HOME` e
    `WAXLAB_DATA_DIR` temporários e porta própria. Os áudios são gerados com ffmpeg dentro desse
    HOME, uma pasta por fluxo. No Windows o `HOME` não muda as pastas padrão (o SO resolve por
    API), então todo teste navega por caminho digitado na barra do Explorer e nunca usa a pasta
    inicial.
  - `e2e/smoke.spec.ts` tem 7 fluxos, cada um conferido no disco:
    - abrir o app e cada aba principal, sem erro de página;
    - Explorer copiar (cópia idêntica, original intacto);
    - Converter 1 arquivo (MP3 completo, WAV mantido);
    - Loudness 1 arquivo (tag ReplayGain gravada);
    - prévia do Renamer (nome novo na tela, nada renomeado);
    - salvar tag pelo editor da tela Tag (título novo no arquivo, artista preservado);
    - tocar `.opus` (o relógio do player anda).
  - Na CI roda nos 3 SOs, no job de testes, depois do `cargo test`. O relatório e o trace vão
    como artefato quando falha.
  - `e2e/visual.spec.ts`: capturas de referência de 10 telas, com máscara no que muda a cada
    execução (caminho temporário, datas, discos plugados, aviso de atualização, relógio). Fonte
    e renderização mudam por SO, então o baseline fica no macOS, que é onde a refatoração
    acontece. A CI roda só os fluxos.
  - `data-testid='player-play'` no botão de play, que é só ícone. Seletores por posição
    quebrariam na quebra dos componentes.
  - `@playwright/test` 1.65.2 (usa o Chromium já baixado na máquina).
- 2026-12-05 — **6.1, parte A: barramento de eventos (6.1 segue aberta).**
  - `EventBus` em `scripts/protocol.ts` (`on`, `onPrefix`, `emit`) e `scripts/events.ts`
    (`events`, `useServerEvent`, `useServerEvents`, que se desinscrevem sozinhos no
    `onBeforeUnmount`).
  - Os ganchos de slot único (`$1t.onXEvent = …`) saíram: o `incomingEvent` trata só o estado
    interno do `$1t` e entrega toda mensagem ao barramento. Mensagem sem dono nenhum vai ao log.
  - Achado e corrigido: R-036 (um segundo ouvinte roubava os eventos do primeiro). Teste
    `events.spec.ts::r036_every_listener_gets_the_message`.
  - Telas migradas: App, Settings, FolderBrowser, PlayerBar, TagEditorDialog,
    SimilarTracksDialog, Loudness, Converter, Renamer, Repair, Edit, Analyzer, AudioFeatures,
    AutotaggerStatus, Playlists, QuickTag, e os scripts discovery, library, stems e stream.
    A pasta solta numa tela de ferramenta virou mensagem `browse` com contexto no barramento.
  - vue-tsc limpo; vitest 15/15; Playwright 17/17 (fluxos e capturas, sem diferença visual);
    contagem do ESLint igual (214).
- 2026-12-05 — **6.1 concluída (parte B: stores).**
  - Decisão em [ADR 007](../decisoes/007-stores-do-frontend.md): módulos ES com `ref`, sem Pinia.
  - `client/src/stores/`: `connection` (websocket, `send`, despacho), `app`, `settings`,
    `autotagger`, `player`, `quicktag`, `manualtag`, `files` (explorer, transferências,
    playlists, atualização da biblioteca após analyzer/repair), `keyboard`, `os`.
  - Cada mensagem vai primeiro aos stores (`storeEvents`) e depois às telas (`events`), e quem
    não tem ouvinte vai ao log. Teste: `stores/connection.spec.ts`.
  - `onetagger.ts`: de 1.528 para 122 linhas. É só a fachada `$1t`, que aponta para os mesmos
    `ref` e funções; os ganchos de UI entre telas são acessores sobre os `…Hooks` dos stores.
    Nenhuma tela precisou mudar.
  - `library`, `explorer`, `stream`, `repair` e `transfers` já eram módulos com estado próprio
    em `scripts/` e seguem lá. O estado de cada execução das ferramentas (converter, loudness,
    renamer, analyzer) continua na tela dona; sai para composables na 6.2/6.3.
  - O `Player` não recebe mais o `$1t` no construtor (lê na hora do uso).
  - vue-tsc limpo; vitest 17/17; Playwright 17/17 (fluxos e capturas); ESLint 214 → 202.
- 2026-12-05 — **6.2 concluída.**
  - `client/src/logic/` (funções puras, sem DOM nem Vue):
    - `columnFilter`: filtro por colunas em grupos e/ou. Era duplicado na Biblioteca e na tela
      Tag, com diferenças; agora é um só. Regras: só regras ativas contam; regra numérica
      incompleta (`entre 120`, `> abc`) é ignorada em vez de esconder tudo; "igual a 128" casa o
      texto mostrado e o número.
    - `libraryView`: filtro do painel (faixas de BPM com os mesmos rótulos do backend), busca,
      ordenação, `isUnderDir`.
    - `playlistView`: busca e ordenação (roda Camelot, similaridade com a faixa tocando primeiro,
      números ausentes sempre no fim).
    - `explorerSort`: pastas primeiro, nomes em ordem de leitura (`track2` antes de `track10`).
    - `qtView`: atalhos de pendências, busca e ordenação da tela Tag.
    - `loudnessResults`: contagem por faixa (a mesma faixa chega duas vezes), lista agrupada por
      pasta, ETA.
    - `toolResults`: `baseName`, lista dos mais recentes, falha do analyzer, filtro do repair.
  - `client/src/composables/useResultBuffer`: o buffer com publicação em lote do Converter.
  - Bugs achados e corrigidos: R-037 (grupo "OU" com regra vazia na Biblioteca), R-038
    (ordenar por título diferenciava maiúsculas). R-013 ganhou teste e saiu de ⚠️.
  - vitest 46/46 (eram 17); Playwright 17/17; vue-tsc limpo.
- 2026-12-05 — **6.3 concluída** (9 commits, `6c16650` → `3522167`).
  - Nenhum `.vue` passa de 600 linhas (o maior é `TagEditorDialog.vue`, 598). Antes: Edit 5.779,
    QuickTag 2.939, PlayerBar 2.423, Playlists 2.246, Discovery 2.141, HelpButton 1.836,
    ExplorerPaneView 1.505, Library 1.381. Agora: Edit 141, QuickTag 224, PlayerBar 54.
  - Ainda acima de 600, sem ser componente: `i18n.ts` (sai na 6.4), `generated/protocol.ts`
    (gerado), `scripts/quicktag.ts` (754), `components/quicktag/context.ts` (677),
    `components/playlists/context.ts` (622) e `scripts/explorer.ts` (603). Ficam abaixo do
    limite de revisão (~800) da regra 6.
  - Padrão das telas grandes: um `context.ts` com `provideX()` / `useX()` (provide/inject). A
    tela chama o `provide`, e cada componente filho desestrutura do contexto o que usa. Os
    `ref` desestruturados funcionam com `ref="nome"`, `v-model` e atribuição no template. O
    estado que atravessa módulos foi para um objeto `rt`.
  - Edit: o estado e o comportamento estão em módulos (`editState`, `editAudio`,
    `editPlayback`, `editClips`, `editStems`, `editSidebar`, `editScroll`, `editInput`,
    `editRender`, `editProjects`, `editKeys`, `editLifecycle`). Eles se chamam por `d.X`. O tipo
    de `d` é `EditState & EditorLinks`, e `links.ts` declara as funções que um módulo chama no
    outro. Isso evita o ciclo de tipos (TS2456/TS2502) de cada módulo inferir o tipo de todos.
    Componentes: `EditProjectsHub`, `EditToolbar`, `EditSideTracks`, `EditSideExplorer`,
    `EditSidePlaylists`, `EditClipInspector`, `EditExportDialog`. Captura antes/depois do editor
    idêntica byte a byte.
  - QuickTag: um componente por ferramenta em lote (`tools/Qt*Dialog.vue`, com `open()`
    exposto). O `SpectrogramDialog` agora é um só para Playlists e QuickTag.
  - PlayerBar: estado do deck, render da onda, scratch, motor de áudio e controles viraram
    composables. Regras CSS mortas (`dj-key-badge`, `dj-wheel`, `dj-camelot`) saíram.
  - HelpButton: uma página de ajuda por tela.
  - Lógica pura com vitest: `explorerPaths`, `discoveryView`, `playlistHelpers`, `playerDeck`,
    `editModel` (vitest 88, eram 46).
  - E2E novos em `screens.spec.ts` (Settings, Explorer, Help, Discovery, Playlists, player, Tag
    e Edit). Playwright 27/27.
  - Bugs achados no caminho:
    - R-039 (mover para a raiz do próprio drive no Windows), com teste.
    - Renamer: a lista de sugestões usava `${suggestionsTop}` (o `ref`, não o `.value`), e o
      `margin-top` não acompanhava a rolagem. Corrigido na extração.
    - O zoom do mapa galáxia da Discovery volta a 1 quando o componente remonta (troca de
      modo). Antes ficava no módulo; aceito como comportamento novo.
  - Testes instáveis corrigidos:
    - `renamer`/`converter` "stop antes do start" rodam num runtime `current_thread`. Havia
      corrida na CI do Ubuntu (`6e13f47`).
    - `visual.spec.ts` espera o diálogo abrir antes da captura.
    - Abrir uma pasta na tela Tag a deixa como raiz da Biblioteca, e esse estado ficava entre
      arquivos de teste. Agora a captura da Biblioteca remove as raízes antes, e o e2e do Edit
      apaga o projeto que criou.
  - Pendente para a 6.4: o texto "Critérios" fixo em `DiscoverySeedsResults.vue`.
  - CI verde nos 3 SOs (testes Rust + Playwright em Windows, macOS e Linux; cliente, clippy e
    cobertura) no commit `1d58d91` (run 47531590833).
- 2026-12-05 — **6.4 concluída.**
  - `scripts/i18n.ts`: de 3.144 para 98 linhas. Ficou só a API (`t`, `backendError`,
    `translateError`, `fieldLabel`, `opLabel`, `useI18n`), e nenhum chamador mudou.
  - Os textos estão em `client/src/i18n/<idioma>/<feature>.ts`, em 13 features: `app`, `errors`,
    `library`, `explorer`, `playlists`, `discovery`, `tag`, `autotagger`, `tools`, `edit`,
    `stream`, `player` e `settings`. Cada prefixo de chave (`qt.`, `disc.`, …) mora numa só
    feature. `i18n/index.ts` junta tudo em `messages`.
  - `en/` define as chaves. Cada `pt-BR/` usa `satisfies Record<keyof typeof en, string>`, então
    o `vue-tsc` falha se faltar ou sobrar uma chave.
  - A divisão foi mecânica, por script: os dicionários montados são iguais aos antigos
    (`toStrictEqual`, 1.500 chaves por idioma, nenhuma faltando nem repetida).
  - `i18n/i18n.spec.ts` confere:
    - as mesmas chaves por feature em todos os idiomas;
    - os mesmos `{placeholders}` em cada tradução;
    - nenhum texto vazio;
    - prefixo numa só feature;
    - que toda chave pedida pelo código existe. Vale para `t('chave')`, `t('prefixo.' + x)` e
      `` t(`prefixo.${x}`) ``, lidos das fontes com `import.meta.glob`.
    O teste foi conferido com duas mutações: um placeholder trocado e uma chave inexistente.
  - O texto fixo "Critérios" em `DiscoverySeedsResults.vue` virou `disc.criteria`.
  - Achado, sem mudança: cerca de 160 chaves não aparecem em lugar nenhum do código (nem como
    prefixo dinâmico). Ficam para a limpeza da 6.7, quando o ESLint passa a bloquear.
  - vue-tsc limpo; vitest 93 (eram 88); Playwright 27/27 (capturas sem diferença); os arquivos
    novos não têm aviso do ESLint.
  - Corrigido depois (achado ao rodar os testes Rust na 6.8): o teste Rust
    `every_error_code_is_translated_in_english_and_portuguese` lia o `scripts/i18n.ts` antigo e
    passou a ler `i18n/<idioma>/errors.ts`. Lição: depois de mover arquivos do cliente, rodar
    também os testes Rust, porque alguns leem fontes do cliente.
- 2026-12-05 — **6.5 concluída.** O foco foram as features do frontend que disparam operação de
  arquivo.
  - `scripts/explorer.spec.ts` (10 testes):
    - copiar/recortar e colar mandam copy/move com as preferências de transferência e esvaziam a
      área de transferência;
    - a área de transferência guarda uma cópia da seleção;
    - sem seleção, destino ou origem, nada é enviado;
    - apagar vai para a lixeira, salvo se pedido permanente;
    - renomear e nova pasta aparam o nome e recusam nome vazio;
    - a operação concluída sincroniza as faixas salvas e recarrega as pastas;
    - uma listagem atrasada não sobrescreve a nova;
    - erro de listagem mantém a última boa.
  - `scripts/transfers.spec.ts` (11 testes):
    - preferências padrão seguras; política salva desconhecida ou JSON quebrado volta a "renomear"
      (nunca a "sobrescrever");
    - job que termina é marcado uma vez só;
    - snapshot sincroniza os jobs que terminaram com a janela fechada;
    - job interrompido abre a gaveta uma vez;
    - lotes movem as faixas salvas;
    - cancelar só limpa parciais quando pedido.
  - `scripts/repair.spec.ts` (5 testes): contagens, ordem (problemas antes), filtro ao fim e lotes
    atrasados ignorados depois de Parar.
  - `stores/quicktag.spec.ts` (5 testes), salvar tags:
    - uma mensagem por faixa;
    - o salvamento só termina quando todas respondem;
    - uma falha marca o salvamento todo como falho e mostra o erro, e não contamina o próximo;
    - a queda do backend libera a espera como falha.
  - `logic/savedTracks.ts` (tirado de `stores/files.ts`) e o spec dele.
  - Achado e corrigido: R-040 (apagar pasta no Windows deixava as faixas de dentro nas salvas).
    O teste foi escrito antes e falhou antes da correção.
  - vitest 130 (eram 93); vue-tsc limpo.
- 2026-12-05 — **6.7 concluída.**
  - ESLint de 121 problemas (89 erros, 32 avisos) para 0. O `pnpm run lint` agora é
    `eslint src --max-warnings 0`, e o passo da CI deixou de ser só aviso: bloqueia.
  - Configuração: `no-unused-vars` virou erro, e `catch (_) {}` vazio é permitido de propósito
    (`allowEmptyCatch`, `caughtErrors: 'none'`). O padrão "melhor esforço" com localStorage e
    APIs opcionais é intencional. `no-explicit-any` continua desligado.
  - Correções mecânicas: `prefer-const` (autofix), imports e funções sem uso, `:key` nos `v-for`,
    `{}` → `object` no `vite-env.d.ts`, ternário solto no `player.ts` virou `if`, e um espaço
    U+2008 no template virou entidade (renderização igual).
  - `@ts-ignore` → tipos de verdade (nenhum `@ts-expect-error` sobrou):
    - `window.ipc` e `window.onWebviewEvent` declarados no `vite-env.d.ts` (a ponte do webview;
      fora dele a chamada lança erro e quem chama já cai no websocket);
    - `ref` de componente tipados;
    - `e.target as HTMLElement` no teclado;
    - índice tipado no `TagField`.
  - Casos que eram mais que estilo:
    - `TagField` `label`: computed sem retorno para formato desconhecido. Agora é explícito.
    - `QuickTagTile`/`QuickTagTileThin`: a prop e o computed se chamavam `track`. O template usava
      o computed (a ligação do setup vence), mas o nome era ambíguo. O computed virou `shown`.
    - `PanelResizer` mudava a prop `panel`. Agora usa `defineModel` (`v-model:panel`) e substitui
      o objeto. E2E novo (`screens.spec.ts`): esconder, mostrar, arrastar e a largura mantida
      depois de recarregar.
    - Favoritos do Explorer: `Explorer.vue` tinha uma cópia antiga do `useFavorites`, que gravava
      nas configurações dentro de um computed e comparava caminhos sem normalizar (`/m/a/` e
      `/m/a` eram favoritos diferentes). Agora usa o composable, que só cria a lista ao gravar.
  - Achado, sem mudança: uma mensagem enviada pelo websocket logo antes de recarregar a página
    pode se perder. O e2e espera 1 s antes do reload. Não envolve arquivos do usuário: no
    máximo, uma configuração de interface alterada no último instante.
  - vue-tsc limpo; vitest 130; Playwright 28/28 (capturas sem diferença).
- 2026-12-05 — **6.8 concluída** (a parte WebKit vai para o checklist 7.3).
  - Como o player decide: nativo (`<audio>` com o arquivo de `/audio_file`) só quando
    `canPlayType` aceita o formato e a faixa é longa (> 20 min) ou "sempre transmitir" está
    ligado. Fora isso, ou na dúvida, o backend decodifica para WAV (`/audio`), que toda webview
    toca. A regra está em `logic/playbackRoute.ts` (pura, vitest).
  - `waxlab-media`: o `mime` do Opus e do Speex passou a levar o codec
    (`audio/ogg; codecs="opus"`). Só `audio/ogg` fazia uma webview que toca Vorbis mas não Opus
    tentar e falhar. Teste: `formats::tests::a7_ogg_codecs_are_named_for_the_webview`.
  - Vigia novo: uma carga nativa que nem começa nem dá erro em 8 s cai no caminho decodificado.
    Algumas webviews travam sem erro num formato que disseram tocar.
  - Bugs achados e corrigidos (teste antes):
    - R-041: o play apertado durante a carga nativa se perdia quando ela falhava ou travava.
      Ficava "tocando" sem som. O `catch` do `play()` também não desfaz mais o play quando a
      falha é da fonte, já que a ordem rejeição/evento muda entre motores.
    - R-042: na tela Tag com faixas, o atalho de teclado engolia toda tecla (`return true` na
      fase de captura), então Esc não fechava diálogo nenhum, e setas e espaço mexiam na lista e
      no player por trás. Com diálogo aberto, só o Ctrl+S do editor de tags passa. Antes, esse
      Ctrl+S, aberto sobre a tela Tag, salvava a seleção do QuickTag e não o editor.
  - `e2e/playback.spec.ts` (fixtures de MP3, FLAC, WAV, AIFF, M4A, OGG e Opus geradas com ffmpeg
    no HOME temporário):
    - todo formato toca decodificado;
    - com "sempre transmitir", todo formato toca. No Chromium, MP3, FLAC, WAV, OGG e Opus vão
      nativos e AIFF vai decodificado (a anotação `routes` do teste registra a rota de cada um);
    - uma webview que diz tocar e falha cai no backend;
    - uma carga nativa travada cai no backend (é o teste do R-041);
    - uma falha tardia depois do play também cai no backend.
    O teste do R-042 está em `screens.spec.ts`.
  - Cobertura por motor: a CI roda o e2e no Chromium dos 3 SOs. No Windows, a webview é o
    WebView2, que é Chromium. O WKWebView (macOS) e o WebKitGTK (Linux) são WebKit, que o
    Playwright local não tinha instalado (exigiria baixar o navegador). Ficou no checklist 7.3
    (tocar cada formato pelos dois caminhos no app real). Nas duas plataformas o fallback garante
    a reprodução pelo backend.
  - vue-tsc limpo; ESLint 0; vitest 134; Playwright 34/34.
  - Correção depois (CI 47539301363, só Windows): o teste "Player deck" de `screens.spec.ts`
    achou os botões de semitom desativados, como no modo de transmissão. O último teste de
    `playback.spec.ts` desligava "sempre transmitir" ao sair, mas a página fechava antes de o
    save chegar ao backend pelo websocket (o mesmo achado da 6.7). A configuração vazava para o
    spec seguinte. Agora `resetAlwaysStream` recarrega a página e confere que o backend gravou
    "desligado", repetindo até gravar. É só isolamento de teste: o app não mudou.
  - CI 47542735218: o Player deck passou no Windows. Apareceram duas instabilidades de teste,
    sem mudança no app:
    - Explorer (Windows e Linux): o arraste mediu as linhas antes de a lista mostrar a cópia do
      "Duplicar". A re-renderização no meio do arraste moveu a cópia em vez do original. O teste
      agora espera as 3 linhas e começa de uma pasta limpa (o retry herdava a pasta suja).
    - `waxlab-transfer` `test_worker_single_instance_lock` (macOS): outro teste do crate cria
      processos (fork e depois exec), e o filho segura uma cópia do descritor, e com ela o
      `flock`, até o exec. O teste espera até 5 s pela liberação.
- 2026-12-05 — **Fase 6 concluída.** CI 47545773948 (`3f55727`) verde nos 3 SOs: vitest,
  ESLint bloqueante e Playwright (inclusive a reprodução por formato no Chromium do Windows).
