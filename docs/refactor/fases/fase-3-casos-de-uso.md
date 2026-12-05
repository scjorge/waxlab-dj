# Fase 3 — Casos de uso (`waxlab-app`) e handlers finos

**Status:** ✅ · **Tamanho:** G · **Depende de:** Fases 1 e 2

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

- [x] **3.4 Explorer** — `ExplorerList/Copy/Move/Delete/Rename/Mkdir/Duplicate/Reveal`, `DeleteFiles`,
      `RevealFile`, `OpenFolder/OpenFile` → `app::explorer`.
- [x] **3.5 Converter** — `ConverterStart/Stop`, `ConvertAudio` → `app::converter`.
- [x] **3.6 Loudness** — `LoudnessStart/Stop` → `app::loudness`.
- [x] **3.7 Renamer** — `RenamerPreview/Start/Stop`, `RenamerSyntaxHighlight/Autocomplete` →
      `app::renamer`.
- [x] **3.8 Tags** — `QuickTag*`, `TagEditor*`, `ManualTag/ManualTagApply`, `TrackCuesLoad/Save` →
      `app::tags`.
- [x] **3.9 Analyzer e Repair** — `AnalyzerStart/Stop`, `RepairStart/Stop` (+ `analyzer.rs`) →
      `app::analyzer`, `app::repair`.
- [x] **3.10 Edit** — `Edit*` (load, analyze key, export, mixdown, projetos) → `app::edit`.
- [x] **3.11 Stems** — `Stems*` (+ `stems.rs`) → `app::stems`.
- [x] **3.12 Biblioteca e similaridade** — `Library*`, `Similarity*`, `Discovery*` (+ `similarity/`)
      → `app::library`; `LibraryRepo` sobre o SQLite atual.
- [x] **3.13 Playlists** — `Playlist*`, `GeneratePlaylist` → `app::playlists`.
- [x] **3.14 Transfer** — `Transfer*` → fino sobre `waxlab-transfer`.
- [x] **3.15 Autotag e plataformas** — `StartTagging/StopTagging`, `LoadPlatforms`,
      `InstallPlatform`, `RepoManifest`, `ConfigCallback`, `Spotify*`.
- [x] **3.16 Player e stream** — `Player*`, `Waveform`, `Stream*`, `Ytdlp*`.
- [x] **3.17 Sistema** — `Init`, `Exit`, `Save/LoadSettings`, `GetLog`, `AppSelfUpdate`,
      `ExternalStorages`, `FolderBrowser`, `Browse`, `Browser`.

### 3.C Interface

- [x] **3.18 Handlers por feature** — `crates/waxlab-ui/src/handlers/{explorer,converter,…}.rs`, cada
      um com `async fn handle(action: FeatureAction, ctx: &AppContext) -> Result<()>`.
- [x] **3.19 Dividir `Action`** em enums por feature com `#[serde(untagged)]`/tag externa,
      preservando os nomes de ação atuais (o frontend não muda nesta fase).
- [x] **3.20 `handle_message`** reduzido a desserializar e despachar.
- [x] **3.21 CLI** (`waxlab-dj-cli`) passa a usar `waxlab-app` (mesmos casos de uso do GUI).
- [x] **3.22 Estado global**: remover `static`s de controle restantes de `socket.rs`/`lib.rs`
      (vão para `AppContext`/`JobRunner`).

## Critérios de pronto

- [x] `socket.rs` < 800 linhas; `handle_message` só despacha; nenhuma função > ~80 linhas nos handlers.
- [x] `waxlab-ui` não contém regra de negócio (só handlers, servidor e streaming HTTP).
- [x] Cada caso de uso tem testes com `FaultFs` + `FakeTranscoder` + `EventSink` de teste.
- [x] Testes de protocolo (harness da Fase 0) cobrindo ao menos uma ação de cada feature.
- [x] CLI e GUI compartilham os casos de uso.
- [x] Cobertura de `waxlab-app` (features que mexem em arquivos) ≥ 80%.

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
- 2026-12-04 — **3.4 concluída.** `waxlab_app::explorer` substituiu o `ExplorerOps` do `waxlab-ui`:
  - Funções: `list`, `rename`, `mkdir`, `trash_files` (`DeleteFiles`), `copy`, `move_entries`,
    `duplicate`, `delete`, `open`, `reveal` e `transfer_request`.
  - `transfer_request` monta o job do worker de transferências: copiar/mover/duplicar/apagar da
    UI continuam indo para o worker. As regras de padrão saíram dos quatro handlers: conflito
    "manter os dois", flag antiga `overwrite`, checksum e nomes FAT.
  - Tudo usa `ctx.fs`. A listagem também, então dá para testar com `FaultFs`.
  - Portas novas no `AppContext`:
    - `Desktop` (abrir arquivo e mostrar no Finder/Explorer), substituindo três cópias da lógica
      de "revelar";
    - `LibraryRepo::{paths_moved, files_deleted}`, implementadas no `waxlab-ui` por
      `app::UiLibrary` sobre o SQLite atual (inclui invalidar o cache de vetores).
  - Mudança deliberada: `move_entries` e `delete` diretos, usados pela CLI e pelos testes, agora
    também avisam a biblioteca.
  - `waxlab_app::testing::TestApp` monta o contexto de fakes: `FaultFs`/`RealFs`,
    `FakeTranscoder` e gravadores de eventos, biblioteca e desktop.
  - Testes:
    - os testes de caracterização foram para `crates/waxlab-app/tests/explorer_characterization.rs`
      (mesmos nomes; as referências em `regressoes.md` continuam válidas);
    - `tests/explorer.rs`: biblioteca avisada só em sucesso, rename e lixeira recusados não mexem
      em nada, cópia que falha no rename final não deixa temporário;
    - protocolo: `waxlab-ui/tests/protocol_explorer.rs`.
  - O contexto base do processo ainda é um `OnceLock` em `waxlab-ui/src/app.rs`. Ele vai para o
    estado do router na 3.22.
- 2026-12-04 — **3.5 concluída.** `waxlab_app::converter` com `ConverterConfig`:
  - Funções:
    - `convert_file`: um arquivo, com saída atômica, reserva de nome e original removido só
      depois da saída completa;
    - `convert_audio`: `ConvertAudio` e conversão após download de stream;
    - `start`/`stop`/`run`: o lote, sobre `JobRunner` (`Restart`) + `run_pool`; os eventos
      `converterStart/Progress/Done` não mudaram;
    - `copy_tags_and_art`.
  - Módulos novos:
    - `waxlab_app::scan`: varredura de pastas/M3U, compartilhada com analyzer, repair, loudness e
      quick tag; saiu de `lib.rs` e de `socket.rs`;
    - `waxlab_app::claims`: os nomes de saída em escrita passam a ficar no `AppContext`
      (`ctx.claims`), não mais no `static CONVERT_OUTPUTS`, e servem para qualquer caso de uso
      que crie arquivos.
  - Removidos: `CONVERTER_STOP`, `CONVERTER_RUN` e `CONVERT_OUTPUTS`.
  - **Porta `Transcoder::resolve(preset, ext)`:** a resolução de preset consulta os encoders do
    ffmpeg instalado. Agora ela passa pela porta, e o `FakeTranscoder` diz que tem todos. Sem
    isso, o caso de uso não seria testável sem ffmpeg.
  - Mudanças deliberadas:
    - a biblioteca é avisada dentro de `convert_file`, então a conversão após download de
      stream também carrega a análise;
    - um symlink quebrado no destino conta como ocupado (antes, o ffmpeg gravaria por cima).
  - Testes:
    - `tests/converter.rs` com fakes: sequência de eventos, falha, Parar antes de começar, novo
      Start parando o lote anterior, colisão de nomes (R-008), saída existente, pular mesmo
      formato, apagar o original só com saída completa, `FaultFs` recusando a remoção (os dois
      arquivos ficam), subpastas na pasta de saída e preset desconhecido;
    - `tests/converter_real.rs`: os testes com ffmpeg real que estavam em `waxlab-ui/src/lib.rs`;
    - protocolo: `waxlab-ui/tests/protocol_converter.rs`.
- 2026-12-04 — **3.6 concluída.** `waxlab_app::loudness::{start, stop, run}`:
  - O lote roda sobre o `JobRunner` (`Restart`). A medição continua em `waxlab-loudness`, que
    recebe o `StopToken` da execução.
  - Removidos do `socket.rs`: `LOUDNESS_RUN`, `LOUDNESS_CANCEL_TX` e `loudness_cancel_tx`. O
    canal `watch` não tinha mais leitores.
  - Mudança deliberada: um Parar durante a varredura agora **espera** o worker terminar antes do
    `loudnessDone`. Antes, o evento saía sem esperar.
  - O `STOP_LOUDNESS` de `waxlab-loudness` continua só para a CLI (`Loudness::start`) até a
    3.21.
  - Testes:
    - `tests/loudness.rs`: dry run mede tudo e não grava, Parar logo após o início, playlist;
    - protocolo: `waxlab-ui/tests/protocol_loudness.rs`.
  - **Teste local no Windows emulado:** `explorer_list_mkdir_and_rename` entrou na lista de
    pulos do `scripts/test-all.sh`, que só vale em x86 emulado no Apple Silicon. O teste cria um
    processo filho e derruba o Rosetta+Wine (mesma causa dos dois pulos da Fase 0). No CI
    Windows real ele roda.
- 2026-12-04 — **3.7 concluída.** `waxlab_app::renamer::{highlight, autocomplete, preview, start,
  stop, run}`:
  - Removido o `RENAMER_STOP`. O job roda sobre o `JobRunner` (`Restart`) e avisa a biblioteca
    pelo `LibraryRepo`.
  - Mudanças deliberadas:
    - um novo Start agora **espera** o anterior drenar (antes, os dois podiam renomear ao mesmo
      tempo);
    - o preview saiu do loop do socket (`spawn_blocking`).
  - Testes:
    - `tests/renamer.rs`: renomeia pelas tags e avisa a biblioteca, Parar antes de começar,
      template sem tags falha em vez de renomear (R-007), preview com no máximo 3 e sem tocar
      em nada, ajuda de sintaxe;
    - protocolo: `waxlab-ui/tests/protocol_renamer.rs`.
  - **Ordem das próximas tarefas:** Quick Tag, Tag Editor, Analyzer, Stems e Biblioteca usam o
    banco da biblioteca (`similarity/`) e os motores (`analyzer`, `stems`), que estão dentro do
    `waxlab-ui`. O `waxlab-app` não pode depender do `waxlab-ui` (seria um ciclo). Por isso o
    próximo passo move esses módulos para o `waxlab-app`, como a arquitetura-alvo já prevê; só
    depois vêm os casos de uso de cada feature.
- 2026-12-04 — **Preparação de 3.8–3.12 (movimento estrutural).** Os motores saíram do
  `waxlab-ui` para o `waxlab-app`, com `git mv` e código igual:
  - `similarity/` (banco da biblioteca, busca, playlists, discovery), `analyzer`, `stems`,
    `quicktag`, `tageditor` e `assets/` (modelos ONNX).
  - Eles só dependiam uns dos outros.
  - O `waxlab-ui` reexporta os caminhos antigos (`waxlab_ui::similarity`…) para a GUI/CLI e
    troca `crate::similarity` por `waxlab_app::similarity`.
  - As dependências pesadas (`ort` com os recursos de cada SO, `rusqlite`, `hound`, `rustfft`)
    agora são do `waxlab-app`.
  - Cada módulo movido leva `#![allow(clippy::unwrap_used, clippy::expect_used)]`; a limpeza
    fica para a Fase 5.
  - Os casos de uso de cada feature vêm a seguir, sobre esses módulos.
- 2026-12-05 — **3.8 concluída.** `waxlab_app::tags`: carga do Quick Tag (pasta, playlist,
  lista de arquivos, faixa; cache da biblioteca primeiro, pausa e cancelamento por `jobId`),
  `quicktag_save`, listagens de pasta, `tag_editor_load/save`, `manual_tag`,
  `manual_tag_apply` e cues Serato (`track_cues_load/save`).
  - O `browser.rs` (`FileBrowser`/`FolderBrowser`) também foi para o `waxlab-app` (`git mv`);
    o `waxlab-ui` reexporta.
  - As cargas do Quick Tag foram movidas como estavam: mesmos eventos, mesmo registro de jobs
    (agora privado do módulo).
  - Removidos os statics `MANUAL_TAG_GEN` (agora `JobRunner` `ManualTag` + `Restart` +
    `token.is_current()`), `TRACK_CUES_WRITE_LOCK` (virou um static privado do caso de uso) e o
    registro `qt_load_jobs` do socket.
  - O `LibraryRepo` ganhou `tags_updated(path)`; o adaptador da UI chama
    `on_track_tags_updated`. Toda gravação de tags (Quick Tag, Tag Editor, manual) passa por ele.
  - Mudança deliberada: o `quickTagSave` grava fora do loop do socket (`spawn_blocking`).
  - Testes:
    - `tests/tags.rs`: o save grava no disco e avisa a biblioteca; um erro não cria arquivo nem
      avisa; a ordem das respostas do Tag Editor; listagens (o Quick Tag mostra só pastas);
      cues gravadas e lidas de volta, e um formato sem suporte responde com erro; uma busca
      manual nova descarta a anterior;
    - a carga de pasta do Quick Tag lê o banco global, então é coberta pelo protocolo
      (`waxlab-ui/tests/protocol_tags.rs`, com o diretório de dados isolado).
- 2026-12-05 — **3.9 concluída.** `waxlab_app::analyzer::{start, stop, run_with}` (no fim do
  módulo do motor) e `waxlab_app::repair::{RepairConfig, start, stop, run_with}`, os dois sobre o
  `JobRunner` (`Restart`) e o `run_pool` (2 workers).
  - Removidos 6 statics do socket: `ANALYZER_STOP`, `ANALYZER_RUN`, `ANALYZER_CANCEL_TX`,
    `REPAIR_STOP`, `REPAIR_RUN`, `REPAIR_CANCEL_TX`.
  - Os canais `watch` de cancelamento deixaram de ser necessários: depois do Stop nenhum arquivo
    novo começa e os que estão em andamento são drenados (como antes). Os resultados
    "cancelled" de depois do Stop continuam escondidos.
  - A varredura com eventos (`analyzerScanning` / `repairScanning`) virou
    `scan::scan_reporting`, uma só para os dois.
  - Os arquivos corrigidos pelo Repair avisam a biblioteca por `LibraryRepo::tags_updated` (o
    `save_atomic` antigo não fazia nada). O caminho do ffmpeg vem de `waxlab_media::ffmpeg()`, e
    o `find_ffmpeg` do `waxlab-ui` foi removido.
  - `run_with` recebe a análise / sonda de cada arquivo, para os testes usarem uma falsa.
  - Testes:
    - `tests/analyzer.rs`: sequência de eventos com varredura; Parar antes de começar; Parar no
      meio drena e não mostra os cancelados; a pasta de origem sumindo dá
      `disconnected: true`; um novo Start espera o anterior drenar;
    - `tests/repair.rs`: lotes, `fixedCount` e biblioteca; no máximo 100 amostras "ok"; Parar
      antes de começar; um dry run real numa pasta gerada não muda nenhum byte;
    - protocolo: `waxlab-ui/tests/protocol_analyzer.rs` (dry runs do Analyzer e do Repair).
- 2026-12-05 — **3.10 concluída.** `waxlab_app::edit`:
  - `load`, `analyze_key`, `export(ExportRequest)` e `mixdown(MixdownRequest)` passam a usar a
    porta `Transcoder` (`ctx.media.resolve` / `transcode_with`) em vez de
    `FfmpegTranscoder::default()`, e as pastas passam por `ctx.fs`. Assim dá para testar com o
    `FakeTranscoder`.
  - `Projects` (criar, listar, abrir, salvar, renomear, apagar, importar áudio) usa a raiz
    injetável (`Projects::at`); o índice SQLite é igual ao de antes. O `project.json` é gravado
    com `waxlab_fs::write_atomic`.
  - `MixdownClip` e `append_atempo_chain` vieram para o módulo; o `/audio/stretch` do
    `waxlab-ui` usa o daqui.
  - `EditExport` / `EditMixdown` viraram variantes com o pedido inteiro
    (`EditExport(edit::ExportRequest)`), com o JSON igual.
  - **Bug achado: R-027.** O id do projeto ia direto para `root.join(id)`, então "apagar
    projeto" com id `..` apagaria a pasta de dados do app inteira. Primeiro veio o teste (sem a
    correção, ele apagou a pasta de dados de teste); a correção é aceitar como id só um nome de
    pasta.
  - Ficaram no handler `EditPickFile` (diálogo nativo + static `PICKING_FILE`) e
    `ReadImageFile`, que são da 3.17 / 3.22.
  - Os grafos de filtro do ffmpeg (corte, fades, mixdown) seguem montados aqui com o
    `FfmpegJob` do `waxlab-media`. Levá-los para dentro do `waxlab-media` fica para quando a
    Fase 4 tipar os pedidos.
  - Testes:
    - `tests/edit.rs`: nomes do export (`(edit)`, `(edit 2)`, sobrescrever só quando pedido); o
      corte e os filtros chegam ao ffmpeg; uma falha não deixa nada; o mixdown cria a pasta,
      nunca sobrescreve (R-018), limpa o nome e cai para WAV com formato desconhecido; cadeia
      de `atempo`; ciclo de vida dos projetos; a lista segue as pastas; importar copia uma vez e
      um nome repetido ganha sufixo; R-027;
    - protocolo: `waxlab-ui/tests/protocol_edit.rs` (export e mixdown reais, projetos, R-027).
- 2026-12-05 — **3.11 concluída.** `waxlab_app::stems`, no fim do módulo do motor:
  - `models_reply`, `cache_reply`, `separate(SeparateRequest)` e `separate_with` (a separação é
    injetável).
  - Várias separações podem rodar ao mesmo tempo (uma por clipe), cada uma com o seu `jobId`.
    Por isso o registro de cancelamento por `jobId` continua no módulo, em vez de virar um slot
    do `JobRunner`, que admite um só job por tipo.
  - `StemsSeparate(stems::SeparateRequest)` tem o mesmo JSON de antes.
  - O `caffeinate`, que estava copiado no Analyzer e no Stems, virou `power::KeepAwake`, um
    guard que solta no `Drop`.
  - Testes:
    - `tests/stems.rs`: eventos de início, progresso com limite de frequência (mudança de etapa
      e conclusão sempre passam) e fim, com eco de `context`/`clipId`; cancelar pelo `jobId`
      (o cancelamento de outro job não afeta); falha e pânico do worker viram erro, não
      cancelamento; respostas de modelos e de cache, com a pasta de dados isolada;
    - protocolo: `waxlab-ui/tests/protocol_stems.rs` (modelos, cache, separação de um arquivo
      que não existe). A separação real precisa dos modelos e fica de fora.
- 2026-12-05 — **3.12 concluída.** `waxlab_app::library`:
  - `SqliteLibrary` é o `LibraryRepo` real sobre o banco atual (antes, `UiLibrary` no
    `waxlab-ui`). O `app.rs` da UI ficou só com o contexto por processo.
  - As consultas de similaridade, discovery, raízes e biblioteca devolvem a resposta pronta, com
    o `reply(action, key, result)` cuidando do `{ok, data | error}` que se repetia em ~20 braços.
    Elas chamam direto o `similarity` (o adaptador SQLite). Pôr cada consulta como método do
    `LibraryRepo` não valeria o custo agora; a porta segue com as notificações que os outros
    casos de uso usam.
  - O scan (`scan` / `scan_cancel`) roda sobre o `JobRunner` (`LibraryScan`, `Restart`).
    Removidos `LIBRARY_SCAN_CANCELLED`, `LIBRARY_SCAN_NOTIFY` e `library_scan_notify()`.
  - **Mudança deliberada:** antes, dois scans podiam rodar ao mesmo tempo (o segundo só zerava
    a flag de cancelamento). Agora o novo scan para o anterior e espera ele drenar. O
    cancelamento passou de `Notify` + `select!` para o token, conferido a cada pasta (fase de
    busca) e a cada arquivo (leitura de tags): demora no máximo uma pasta ou um arquivo e nada
    grava depois do `libraryScanDone`.
  - A busca de arquivos virou `library::discover`, síncrona e testável. A limpeza de temporários
    antigos passa por `ctx.fs`.
  - O preenchimento de durações ainda roda uma vez por execução, com o static privado do módulo
    (antes ficava dentro do braço do socket).
  - Testes:
    - `tests/library.rs`, com a pasta de dados isolada e um lock, porque o banco e o escopo são
      do processo: o scan indexa os novos e depois só os alterados; pastas excluídas ficam de
      fora; temporários de mais de 1 h são apagados e os recentes não; cancelar não indexa
      nada; mover/apagar pelo `SqliteLibrary` acompanha a listagem; formato das consultas;
    - protocolo: `waxlab-ui/tests/protocol_library.rs`.
  - `socket.rs`: 2947 linhas (eram ~5000 no início da fase).
- 2026-12-05 — **Build do Windows (fix).** No movimento estrutural (e65da08), a dependência
  `sysinfo` (só do Windows, usada em `browser.rs` e `similarity/roots.rs`) não veio para o
  `waxlab-app`. A rodada local nos 3 SOs pegou; corrigido no commit 03a6322. O mac e o Linux não
  usam esse código.
- 2026-12-05 — **R-028 (JobRunner).** A rodada nos 3 SOs (Windows/Wine) falhou em
  `converter::a_new_start_stops_the_running_batch`. Não era instabilidade do Wine, era uma
  corrida real:
  - com dois Starts seguidos, cada tarefa pedia o slot só quando rodava, e a mais nova podia
    chegar primeiro;
  - o run antigo, já parado, rodava depois e mandava `converterDone {stopped: true}` por cima do
    resultado do novo, e a UI mostrava "parado".
  - Primeiro veio o teste determinístico (`tests/jobs.rs::r028_…`).
  - Correção: o `begin` entra na fila do slot na hora. O futuro do lock é consultado uma vez com
    um waker vazio, o que o põe na fila FIFO do tokio, e fica guardado no `Ticket`; o `run()` só
    o aguarda. Um ticket descartado sem rodar sai da fila (teste
    `a_ticket_dropped_without_running_does_not_block_the_next`).
  - Os testes sensíveis à ordem rodaram 15 vezes seguidas sem falha.
- 2026-12-05 — **3.13 concluída.** `waxlab_app::playlists`:
  - `tree`, `create(NewNode)`, `update(NodeUpdate)`, `delete`, `reorder_nodes`, `tracks`,
    `add_tracks`, `remove_items`, `duplicate_items`, `reorder_items`, `export_m3u`, `import_m3u`
    e `save_m3u` (o "salvar como M3U" do Quick Tag, via `ctx.fs`).
  - `PlaylistCreateNode(NewNode)` / `PlaylistUpdateNode(NodeUpdate)` são variantes com o pedido
    inteiro e o mesmo JSON. O `deserialize_double_option` ("campo `null`" é diferente de "campo
    ausente") veio junto e saiu do socket.
  - O diálogo nativo de salvar do `GeneratePlaylist` fica no handler (Desktop/Sistema, 3.17).
  - Testes:
    - `tests/playlists.rs`, com a pasta de dados isolada e um lock: itens (adicionar, duplicar,
      reordenar, remover); apagar uma pasta de playlists não toca nos arquivos de áudio; o
      update mantém os campos ausentes e `parentId: null` leva o nó para o topo; exportar e
      importar M3U; `save_m3u` atômico (com o rename falhando no `FaultFs`, o arquivo antigo
      fica inteiro e não sobra temporário);
    - protocolo: `waxlab-ui/tests/protocol_playlists.rs`.
- 2026-12-05 — **3.14 concluída.** `waxlab_app::transfer`, uma camada fina sobre o
  `waxlab-transfer`:
  - `Transfers` (conexão com o worker, criada no primeiro uso) virou campo do `AppContext`
    (`ctx.transfers`). Removido o static `TRANSFER_BRIDGE` do socket.
  - Um erro ao abrir o banco de transferências deixa de derrubar o app (antes era `expect`):
    vira `error` / log.
  - `submit` (copiar/mover/apagar/duplicar do Explorer), `command(Command::…)` (pausar,
    retomar, priorizar, cancelar, tentar de novo, dispensar, limpar, marcar sincronizado),
    `snapshot` e `event_message`. Este último junta o mapeamento evento → mensagem e a
    invalidação do cache de similaridade ao sincronizar um lote, que antes ficava no laço da
    conexão.
  - O laço da conexão escuta o worker só se a conexão existe. Um canal fechado deixa de ser
    consultado: antes `Closed` voltaria na hora a cada volta e o laço giraria sem parar.
  - Testes:
    - `tests/transfer.rs`: mapeamento dos eventos; sem worker, os comandos que precisam dele
      respondem `error` e nada roda (pausar sem worker não faz nada, como antes); cópia de ponta
      a ponta com o worker numa thread e pasta de dados temporária. Este último entra na lista
      de testes pulados sob Wine, junto com o do próprio `waxlab-transfer`, e roda no Windows
      real do CI;
    - protocolo: `waxlab-ui/tests/protocol_transfer.rs`, só com ações que não sobem o worker
      destacado (num teste, ele seria o próprio binário de teste).
- 2026-12-05 — **3.15 concluída.** `waxlab_app::autotag`:
  - `TaggerConfigs` (Auto Tagger / Audio Features) saiu do socket. O log da configuração continua
    sem os segredos das plataformas.
  - Funções:
    - `start(ctx, config, playlist, spotify)`: monta a lista de arquivos (playlist, M3U ou
      pasta) e dispara o tagger;
    - `report(…)`: encaminha os status como `startTagging` / `taggingProgress` /
      `taggingDone`. Cada arquivo gravado com sucesso vai para `ctx.library.tags_updated`
      (antes chamava o banco direto no handler);
    - `stop`, `platforms`, `config_callback`, `install_platform`, `manifest`;
    - `spotify_authorize(id, secret, open_url)`: o navegador é injetado.
  - A sessão do Spotify continua sendo estado da conexão (`SocketContext.spotify`), como antes.
  - O sinal de parada continua sendo `waxlab_autotag::STOP_TAGGING`, que pertence ao crate de
    domínio (os taggers o iniciam por dentro). Trocá-lo por `JobRunner` muda a API do
    `waxlab-autotag` e fica para a 3.22.
  - `install_platform` grava em disco dentro do `waxlab-autotag`, mas a feature
    `custom-platforms` está desligada em todos os builds; anotado para quando for ligada.
  - Testes:
    - `tests/autotag.rs`: eventos e notificação à biblioteca só para status `Ok`; execução real
      sem plataformas sobre uma pasta temporária (arquivo intacto); Audio Features sem Spotify
      é erro e não emite nada; lista de plataformas, callback desconhecido, instalação
      desligada;
    - protocolo: `waxlab-ui/tests/protocol_autotag.rs`.
  - `test-all.sh`: `stems_models_cache_and_missing_file` (protocolo, 3.11) entrou na lista de
    testes pulados sob Wine no arm64. Ele dispara um processo filho, o que derruba o emulador
    ("invalid gdt selector", visto na execução de bb9959d). Roda no Windows real do CI.
- 2026-12-05 — **3.16 concluída.** `waxlab_app::stream` e `waxlab_app::player`:
  - `stream`: `status`, `configure`, `login(platform, open_url)` (navegador injetado),
    `login_cancel`, `logout`, `library`, `tracks`, `artist`, `search`, `match_track`, `player`
    (Spotify Connect), `tidal_play`, `audio_play`, `download` / `download_with` (downloader
    injetado), `downloaded_keys`, `ytdlp_version`, `ytdlp_update` e `error` (o antigo
    `stream_error` do socket).
    - `search` também trata o link colado. Antes eram dois braços do `match`, um deles com guarda.
    - Ações que respondem várias mensagens devolvem `Vec<Value>` (erro + `streamStatus`, por
      exemplo); o handler envia em ordem (`send_all`).
    - `StreamDownload` virou `StreamDownload(stream::DownloadRequest)`; o JSON é o mesmo.
    - As chamadas bloqueantes saíram de `block_in_place` para `spawn_blocking`.
  - `player`: `load(path)` devolve `playerLoad {title, artists, duration}` e a fonte de áudio,
    mais `waveform`, `wave_message`, `waveform_done` e `sync_reply`.
    - O `AudioPlayer` (sempre na saída padrão) continua sendo estado da conexão. Os controles
      (play / pause / volume / stop) são uma linha cada no handler.
    - O laço do waveform com confirmação por mensagem também fica no handler, porque depende do
      websocket.
  - Testes (offline; pasta de dados temporária):
    - `tests/stream.rs`: status com 5 plataformas; erros pedem login; `match` sempre responde
      e pede login quando o alvo não está conectado; download lembrado, convertido quando
      pedido (formato vazio não converte), falha com `trackId` e não lembrada;
    - `tests/player.rs`: WAV gerado com hound, duração e barras do waveform; arquivo ausente é
      erro;
    - protocolo: `waxlab-ui/tests/protocol_stream.rs` (o waveform já é coberto por
      `protocol_audio.rs`).
- 2026-12-05 — **3.17 concluída.** `waxlab_app::system`:
  - `save_settings` / `load_settings` (com o escopo da biblioteca derivado das configurações),
    `default_custom_platform_settings`, `log`, `init`, `open_settings_folder` (pelo `Desktop`),
    `folder_browser`, `external_storages` (lista + raízes montadas da biblioteca),
    `read_image` e `update_status`. Moveram do socket `perform_self_update` e
    `list_external_storages` (com os auxiliares `df` por SO).
  - `init` agora é montado em JSON no app; `startContext` vem da interface. As pastas padrão de
    download e de edits são criadas por `ctx.fs`; antes era `waxlab_fs::real()` direto. Saíram do
    socket as structs `InitData` e `SystemDirs`.
  - `converter::convert_one` (o `ConvertAudio` avulso) emite `convertAudioDone` pelos eventos do
    contexto.
  - Diálogos nativos (`Browse`, `EditPickFile`, `GeneratePlaylist`) ficam na interface:
    `waxlab-ui/src/dialogs.rs`. O `PICKING_FILE` (um seletor por vez) mudou para lá; é estado
    de janela do processo, e a 3.22 decide se fica.
  - Testes:
    - `tests/system.rs`: ida e volta das configurações; `init` com disco que recusa tudo
      responde e não cria nada; navegador de pastas; imagem como data URL (formato não suportado,
      acima de 30 MB e arquivo ausente são erro); `convert_one` com sucesso e com falha, sem
      apagar o original;
    - protocolo: `waxlab-ui/tests/protocol_system.rs`. Ele não envia `init`, que criaria pastas na
      pasta Música do usuário.
  - Verificação ao vivo (HOME temporário, porta 36915): `init` chega com todos os campos e a
    pasta Música resolvida dentro do HOME temporário; `streamStatus` e `loadPlatforms` respondem.
- 2026-12-05 — **3.18, 3.19 e 3.20 concluídas (um commit só: dependem uma da outra).**
  - `waxlab-ui/src/handlers/<feature>.rs` (15 módulos: system, tags, explorer, library,
    playlists, stream, player, edit, transfer, converter, loudness, renamer, analyzer, stems,
    autotag). Cada um tem o seu `Action` (`#[serde(tag = "action")]`, mesmos nomes de antes; o
    frontend não muda) e `handle(action, websocket, context)`.
    - Desvio da assinatura do guia: o handler recebe o `SocketContext`, não só o `AppContext`,
      porque player, sessão do Spotify e o waveform com confirmação são estado da conexão.
  - `handle_message` só chama `handlers::dispatch`. O dispatch:
    - lê só o nome da ação;
    - pergunta a cada feature se ela é dona da ação, com uma sonda `{"action": nome}` (barata
      qualquer que seja o tamanho da mensagem);
    - desserializa a mensagem inteira uma vez, para a dona. Mensagem malformada continua com o
      erro do serde de antes; ação desconhecida responde `error` ("unknown action").
  - Teste `handlers::tests::every_action_has_exactly_one_owner`: lista congelada dos 143 nomes do
    enum antigo, cada um com exatamente um dono.
  - Explorer: as respostas (`explorerList` sempre respondendo o painel, `explorerOpDone`, erro)
    saíram para `waxlab_app::explorer::{list_reply, list_error_reply, rename_reply,
    mkdir_reply}`. `TransferOptions` virou campo `#[serde(flatten)]` das ações copiar / mover /
    duplicar, com o mesmo JSON.
  - `SocketContext` perdeu `bg_tx`: os eventos vão pelo `app.events` da conexão.
  - `socket.rs`: 131 linhas (conexão, envio e o despacho). O maior `handle` tem cerca de 100
    linhas (stream): é um `match` de uma linha por ação, mais a desestruturação dos campos.
- 2026-12-05 — **R-029 (isolamento dos testes de protocolo).**
  - O servidor de teste usava as transferências padrão. A cada conexão, a ponte pré-aquecia o
    worker destacado, que é `current_exe() --transfer-worker`: num teste, o próprio binário de
    teste relançado, em todos os SOs.
  - Sob Wine/Rosetta esse filho derrubava o emulador em testes de protocolo variados, conforme o
    momento (autotag, transfer, stream, explorer). Nos outros SOs era só um processo inútil.
  - Correção:
    - `waxlab_ui::use_transfers` permite trocar as transferências do contexto base antes da
      primeira conexão;
    - o harness usa uma ponte sem spawn sobre a pasta de dados temporária;
    - `TransferBridge::spawns_worker()` expõe a escolha para o teste de regressão.
  - Saíram da lista de testes pulados sob Wine os de protocolo que caíam por isso
    (`missing_file_is_an_error_not_a_crash`, `explorer_list_mkdir_and_rename`,
    `stems_models_cache_and_missing_file`). Continuam pulados os dois que rodam o worker de
    verdade.
- 2026-12-05 — **3.21 concluída.** A CLI (`waxlab-dj-cli`) usa os casos de uso do `waxlab-app`:
  - Um `AppContext::real` com `SqliteLibrary` e `output::CliEvents`, um `EventSink` que imprime os
    mesmos eventos que o GUI recebe (`output::describe`, testado). O Renamer da CLI passa a
    avisar a biblioteca sobre os arquivos renomeados, como no GUI.
  - Por ação:
    - Autotagger e Audio Features: `autotag::start`. Pasta ou playlist M3U, com a mesma regra
      do GUI; antes, qualquer arquivo era tratado como playlist;
    - Renamer: `renamer::start`; `--preview` usa o novo `renamer::plan`, todos os nomes sem
      renomear;
    - Loudness: `loudness::start`.
  - Saiu a dependência direta de `waxlab-playlist`; entraram `waxlab-app` e `tokio`.
  - Testes:
    - `waxlab-dj-cli/tests/cli.rs` roda o binário com HOME e pasta de dados temporários: preview
      não renomeia e renomear move os dois arquivos gerados; loudness `--dry-run` reporta e não
      grava;
    - os dois entram na lista de testes pulados sob Wine no arm64 (disparam processo filho).
- 2026-12-05 — **3.22 concluída.** Estado global de controle:
  - `socket.rs` e `lib.rs` não têm mais `static` de controle (em `lib.rs` só restam os arquivos
    do frontend embutidos).
  - `AppContext.states` (`ctx.state::<T>()`): um valor por tipo, criado no primeiro uso,
    compartilhado pelas conexões do processo e separado em cada `TestApp`. Para lá foram:
    - o registro das cargas do Quick Tag (`QtLoadJobs`, antes `QT_LOAD_JOBS`). Pausar e cancelar
      passam a receber o contexto;
    - os cancelamentos de stems por job (`StemsCancels`, antes `STEMS_CANCELS`);
    - o "uma vez por execução" do preenchimento de durações da biblioteca (`DurationBackfill`);
    - a parada do Autotag (`TaggingStop`). O `static STOP_TAGGING` do `waxlab-autotag` foi
      removido: `Tagger::tag_files` e `AudioFeatures::start_tagging` recebem o `StopToken` da
      execução.
  - Ficam, de propósito:
    - o contexto base do processo (`app.rs`: `BASE` e a troca de transferências dos testes);
    - na interface, `PICKING_FILE` (um diálogo nativo por vez). O `WAVE_GENERATION` saiu depois,
      no fechamento da fase (ver abaixo);
    - caches e sessões de modelos (ONNX, mel bank, vetores), o banco da biblioteca e o escopo
      da biblioteca, que são recursos do processo e não controle de job.
  - Testes: `tests/states.rs` (compartilhado entre conexões, separado entre apps; parar sem
    execução não faz nada); os de stems e Quick Tag seguem passando com o contexto.
  - `test-all.sh`: no Windows emulado (arm64), um executável de teste derrubado pelo próprio
    Rosetta ("rosetta error: invalid gdt selector", um teste diferente a cada execução,
    inclusive depois do R-029) é repetido até 3 vezes. Falha de teste continua reprovando.
- 2026-12-05 — **Fechamento da fase (critérios de pronto).**
  - **Lógica que restava no `waxlab-ui` → `waxlab-app::audioview`.** Ao conferir o critério
    "waxlab-ui sem regra de negócio", ainda estavam no `waxlab-ui`:
    - a waveform RGB e os picos (decodificação com memória constante) com seus caches e a
      geração (`WAVE_GENERATION`, `WAVE_CACHE`, `PEAK_CACHE`);
    - o filtro do espectrograma;
    - a cadeia de tempo/pitch do preview esticado.

    Tudo isso foi para `audioview` (caches e geração no estado do contexto). As rotas HTTP
    (`/waveform`, `/peaks`, `/spectrogram`, `/audio_stretch`) só servem os bytes. Testes:
    `tests/audioview.rs` (layout, cache, cancelamento por pedido mais novo, PNG, WAV, filtro).
  - **Handlers sem funções longas.** `handlers::{reply, replies, reply_lossy, try_reply_lossy}`
    juntam "rodar o caso de uso fora do runtime e enviar a resposta" (cada braço vira uma linha).
    `init` e `self_update` (system) e `list` (explorer) viraram funções. Maior função de handler:
    79 linhas.
  - **Cobertura de `waxlab-app` (features que mexem em arquivos): 84,5%** (era 75,6%), medida com
    `-C instrument-coverage` no macOS. Fica na CI como o job `app-coverage`: `cargo llvm-cov` no
    Linux, `--fail-under-lines 80`; os módulos que não mexem em arquivos e os outros crates
    ficam fora da conta.
    - A primeira execução da CI deu 77% contra 82,6% no Mac: um teste antigo de stems rodava a
      inferência com os modelos reais desta máquina, lidos de um caminho fixo (**R-031**). Agora
      ele só roda com `WAXLAB_TEST_STEM_MODELS`.
    - A inferência ONNX (sessões, STFT, HTDemucs / MDX-Net: só cálculo) foi para
      `stems/inference.rs` e fica fora da conta, como effnet / embedding. O resto do stems
      (modelos, download, cache, decodificação, gravação dos WAVs, caso de uso) continua contando.
      `separate_track_with` recebe o modelo e a inferência: os testes cobrem o caminho completo
      com um servidor de modelo local e uma inferência falsa (WAVs no cache, cache reaproveitado,
      `force`, falha e cancelamento sem stems parciais).

    Testes novos:
    - `stems_models.rs`: download do modelo de um servidor HTTP local (verificação SHA-256 antes
      de trocar, fallback de URL, cancelamento, modelo em cache reaproveitado ou baixado de novo
      se corrompido) e o cache de stems (só responde com todos os stems completos);
    - `edit.rs`: cada efeito do clipe na cadeia do mixdown (pitch, tempo com e sem preservar o
      tom, filtros, EQ, compressor, delay, reverb, loudnorm, pan, fades); `load` e
      `analyze_key` sem gravar;
    - `converter_real.rs`: `copy_tags_and_art` leva números de faixa, data, rating, tags
      customizadas e as imagens;
    - `tags.rs`: Tag Editor e miniatura do Quick Tag com uma PNG gerada; listas de arquivos
      (playlist, limite, recursivo); tagger manual sem plataformas e com arquivo ilegível;
    - `renamer.rs`: plan / preview / renomear sobre playlist M3U e lista de arquivos, o que
      revelou o **R-030** (renomear a partir de uma playlist calculava o destino dentro do
      `.m3u`; nada se perdia, mas nada era renomeado). Correção no `waxlab-renamer`: sem pasta
      de saída, um arquivo de playlist renomeia cada faixa na própria pasta;
    - `quicktag_load.rs`: carga do Quick Tag (pasta pequena e grande em blocos, cache, carga
      limitada com arquivo desatualizado, carga nova cancela a antiga, pasta coberta por carga
      do pai, listas explícitas).
  - Removido código morto do Quick Tag (`load_files_path`, `load_files_playlist`).
  - Testes "parar antes de começar" (analyzer, repair, loudness) passaram a usar o runtime de
    uma thread: no multi-thread a tarefa podia emitir o início antes do `stop()` (2 falhas em
    300 execuções; 0 em 200 depois).
  - `test-all.sh` (Windows emulado no arm64): um teste que derruba o Rosetta duas vezes seguidas é
    pulado ali (listado no fim) e o resto do executável continua; esses testes rodam no Windows
    real da CI. A lista de executáveis passou a ter só os de teste (o binário da CLI entrava e
    falhava com `--test-threads`).
  - Critério "cada caso de uso com FaultFs + FakeTranscoder + EventSink de teste": todo teste de
    caso de uso usa o `TestApp` (`RecordingSink`, `FakeTranscoder`, `RecordingLibrary`). O
    `FaultFs` entra onde o caso de uso passa pela porta `ctx.fs` (explorer, converter,
    playlists, system). As gravações do renamer e das tags usam as primitivas do `waxlab-fs` /
    `waxlab-tag`, que têm os próprios testes de falha nesses crates.
- 2026-12-05 — **Fase 3 concluída.** CI verde nos 3 SOs (Windows real incluído) em `d762a89`, com
  `app-coverage` em 84,65% de linhas no Linux. `test-all.sh` local: mac, Linux e Windows (Wine)
  OK em `685d80c`.
