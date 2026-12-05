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
- [ ] **6.6 Smoke Playwright** contra o backend de teste (HOME isolado): abrir app, Explorer copiar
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

—
