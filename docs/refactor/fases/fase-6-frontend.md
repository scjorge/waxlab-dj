# Fase 6 — Frontend

**Status:** 🔄 · **Tamanho:** G · **Depende de:** Fase 4

## Objetivo

Componentes pequenos e testáveis, estado por feature e lógica fora da camada visual.

## Escopo

- Entra: stores por feature, composables, quebra dos componentes gigantes, testes `vitest` e smoke
  Playwright, ESLint bloqueando.
- Não entra: redesign visual.

## Tarefas

- [ ] **6.1 Stores por feature** (Pinia ou `reactive` modularizado — decidir em ADR) substituindo o
      objeto global `$1t` (`client/src/scripts/onetagger.ts`, 1.626 linhas): `player`, `library`,
      `explorer`, `tags`, `tools` (converter/loudness/renamer/analyzer/repair), `settings`, `stream`.
- [ ] **6.2 Lógica para composables/scripts testáveis** (sem DOM): ordenação, filtros, contadores,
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

- [ ] `$1t` removido ou reduzido a fachada fina sobre as stores.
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
  - Falta (parte B): estado e lógica do `onetagger.ts` para `client/src/stores/`, e ADR 007.
