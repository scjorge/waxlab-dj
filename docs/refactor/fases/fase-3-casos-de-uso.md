# Fase 3 — Casos de uso (`waxlab-app`) e handlers finos

**Status:** 🔄 · **Tamanho:** G · **Depende de:** Fases 1 e 2

## Objetivo

Tirar a regra de negócio de `waxlab-ui` e acabar com a função de ~3.800 linhas. O websocket vira só
uma porta de entrada: desserializa, chama um caso de uso, publica eventos. A CLI usa os mesmos casos
de uso.

## Escopo

- Entra: crate `waxlab-app`; `JobRunner`; um serviço por feature; handlers por feature; divisão da
  enum `Action`.
- Não entra: tipos gerados para o frontend (Fase 4); mudanças visuais.

## Tarefas

### 3.A Infraestrutura

- [x] **3.1 Criar `crates/waxlab-app`** com `AppContext { fs: Arc<dyn FileSystem>, media:
      Arc<dyn Transcoder>, library: Arc<dyn LibraryRepo>, settings, events: EventSink }`.
- [x] **3.2 `JobRunner`** (substitui `STOP_*`, `*_RUN`, `MANUAL_TAG_GEN` e as 4 cópias de "drenar o
      JoinSet"):
  - `start(kind, job)` → `JobHandle` com `StopToken` por execução;
  - política por tipo: `Exclusive` (nova execução espera/recusa) ou `Restart` (nova cancela a
    anterior, como manual tag);
  - `stop(kind)`: sinaliza, **drena** o trabalho em andamento, emite `Stopped`;
  - progresso padronizado (`ProgressEvent { done, total, current, state }`);
  - testes: parar durante, iniciar enquanto para, duas execuções simultâneas, geração antiga
    descartada.
- [x] **3.3 `EventSink`**: abstração de envio de eventos (websocket hoje; canal em testes).

### 3.B Extração de casos de uso (um commit por feature; lógica move, comportamento igual)

Ordem sugerida (do mais crítico para arquivos ao menos):

- [ ] **3.4 Explorer** — `ExplorerList/Copy/Move/Delete/Rename/Mkdir/Duplicate/Reveal`, `DeleteFiles`,
      `RevealFile`, `OpenFolder/OpenFile` → `app::explorer`.
- [ ] **3.5 Converter** — `ConverterStart/Stop`, `ConvertAudio` → `app::converter`.
- [ ] **3.6 Loudness** — `LoudnessStart/Stop` → `app::loudness`.
- [ ] **3.7 Renamer** — `RenamerPreview/Start/Stop`, `RenamerSyntaxHighlight/Autocomplete` →
      `app::renamer`.
- [ ] **3.8 Tags** — `QuickTag*`, `TagEditor*`, `ManualTag/ManualTagApply`, `TrackCuesLoad/Save` →
      `app::tags`.
- [ ] **3.9 Analyzer e Repair** — `AnalyzerStart/Stop`, `RepairStart/Stop` (+ `analyzer.rs`) →
      `app::analyzer`, `app::repair`.
- [ ] **3.10 Edit** — `Edit*` (load, analyze key, export, mixdown, projetos) → `app::edit`.
- [ ] **3.11 Stems** — `Stems*` (+ `stems.rs`) → `app::stems`.
- [ ] **3.12 Biblioteca e similaridade** — `Library*`, `Similarity*`, `Discovery*` (+ `similarity/`)
      → `app::library`; `LibraryRepo` sobre o SQLite atual.
- [ ] **3.13 Playlists** — `Playlist*`, `GeneratePlaylist` → `app::playlists`.
- [ ] **3.14 Transfer** — `Transfer*` → fino sobre `waxlab-transfer`.
- [ ] **3.15 Autotag e plataformas** — `StartTagging/StopTagging`, `LoadPlatforms`,
      `InstallPlatform`, `RepoManifest`, `ConfigCallback`, `Spotify*`.
- [ ] **3.16 Player e stream** — `Player*`, `Waveform`, `Stream*`, `Ytdlp*`.
- [ ] **3.17 Sistema** — `Init`, `Exit`, `Save/LoadSettings`, `GetLog`, `AppSelfUpdate`,
      `ExternalStorages`, `FolderBrowser`, `Browse`, `Browser`.

### 3.C Interface

- [ ] **3.18 Handlers por feature** — `crates/waxlab-ui/src/handlers/{explorer,converter,…}.rs`, cada
      um com `async fn handle(action: FeatureAction, ctx: &AppContext) -> Result<()>`.
- [ ] **3.19 Dividir `Action`** em enums por feature com `#[serde(untagged)]`/tag externa,
      preservando os nomes de ação atuais (o frontend não muda nesta fase).
- [ ] **3.20 `handle_message`** reduzido a desserializar e despachar.
- [ ] **3.21 CLI** (`waxlab-dj-cli`) passa a usar `waxlab-app` (mesmos casos de uso do GUI).
- [ ] **3.22 Estado global**: remover `static`s de controle restantes de `socket.rs`/`lib.rs`
      (vão para `AppContext`/`JobRunner`).

## Critérios de pronto

- [ ] `socket.rs` < 800 linhas; `handle_message` só despacha; nenhuma função > ~80 linhas nos handlers.
- [ ] `waxlab-ui` não contém regra de negócio (só handlers, servidor e streaming HTTP).
- [ ] Cada caso de uso tem testes com `FaultFs` + `FakeTranscoder` + `EventSink` de teste.
- [ ] Testes de protocolo (harness da Fase 0) cobrindo ao menos uma ação de cada feature.
- [ ] CLI e GUI compartilham os casos de uso.
- [ ] Cobertura de `waxlab-app` (features que mexem em arquivos) ≥ 80%.

## Riscos e rollback

- Fase longa: fazer feature por feature, mantendo o `match` antigo delegando ao handler novo até a
  última migração.
- Regressões sutis de ordem de eventos: os testes de protocolo comparam a sequência de eventos.

## Notas de execução

- 2026-12-04 — **3.1–3.3 concluídas.** Crate `crates/waxlab-app` (com
  `deny(unwrap_used, expect_used)`):
  - **`AppContext`:** `{ fs, media, library, events, jobs }`. Ficaram de fora por enquanto:
    - `settings`: entra quando um caso de uso precisar dela;
    - o `LibraryRepo` real: começa com uma operação (`file_moved`) e cresce à medida que as
      features entram (3.12 põe o SQLite atrás dele).
  - **`EventSink`:** os eventos continuam sendo o JSON que o frontend já entende; o formato é
    tipado na Fase 4. Implementado para o canal do websocket. O `RecordingSink` grava os eventos
    para os testes.
  - **`JobRunner`:**
    - `begin` é síncrono, no handler, então um Parar durante a varredura de pastas não se perde;
    - `Ticket::run` espera a execução anterior **drenar**;
    - políticas `Restart` (como os `STOP_*` + `*_RUN` atuais) e `Exclusive`;
    - `JobToken::is_current` substitui o `MANUAL_TAG_GEN`;
    - `stop`, `drain` e `stop_and_drain`.
  - **`run_pool`:** o "drenar o JoinSet" que estava copiado em converter, analyzer, repair e
    loudness. Depois de um stop não inicia nada novo, drena o que está em andamento e entrega
    esses resultados. Um worker que entra em pânico é contado e o lote continua.
  - **Testes** em `tests/jobs.rs`: parar durante a execução, parar antes de começar, reiniciar
    enquanto a anterior para, `Exclusive` com duas execuções, gerações, `stop_and_drain` e
    pânico.
