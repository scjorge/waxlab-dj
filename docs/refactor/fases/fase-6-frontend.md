# Fase 6 — Frontend

**Status:** 🔄 · **Tamanho:** G · **Depende de:** Fase 4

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
- [ ] **6.3 Quebrar componentes** (meta: < 600 linhas cada):
  - `views/Edit.vue` (5.779)
  - `views/QuickTag.vue` (2.939)
  - `components/PlayerBar.vue` (2.423)
  - `views/Playlists.vue` (2.246)
  - `views/Discovery.vue` (2.141)
  - `components/HelpButton.vue` (1.836) → conteúdo de ajuda para arquivos de dados
  - `components/ExplorerPaneView.vue` (1.505), `views/Library.vue` (1.381)
- [ ] **6.4 i18n**: dividir `i18n.ts` (3.095 linhas) por feature/idioma; teste que toda chave existe
      em todos os idiomas.
- [ ] **6.5 Testes `vitest`** para stores e composables (meta inicial: features que disparam
      operações de arquivo).
- [x] **6.6 Smoke Playwright** contra o backend de teste (HOME isolado): abrir app, Explorer copiar
      arquivo, Converter 1 arquivo, Loudness 1 arquivo, Renamer prévia, salvar tag, tocar `.opus`.
- [ ] **6.7 ESLint bloqueando** no CI.
- [ ] **6.8 Verificar reprodução nativa** por formato no webview de cada SO (A7) e garantir o
      fallback pelo backend quando `canPlayType` falhar.

## Critérios de pronto

- [x] `$1t` removido ou reduzido a fachada fina sobre as stores.
- [ ] Nenhum componente > 600 linhas.
- [ ] `vitest` e smoke Playwright verdes no CI.
- [ ] i18n verificado por teste.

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
