# Fase 2 — Mídia `waxlab-media`

**Status:** 🔄 · **Tamanho:** M · **Depende de:** Fase 1

## Objetivo

Uma única fonte de verdade para formatos, extensões e presets, e um único ponto que conversa com o
ffmpeg — com cancelamento, processo oculto, saída temporária segura e erros claros.

## Escopo

- Entra: registro de formatos; trait `Transcoder` + `FfmpegTranscoder`; decodificação PCM via
  ffmpeg; localização de binários; migração dos 13 pontos que chamam o ffmpeg.
- Não entra: decodificadores nativos do player (continuam no `waxlab-player`, usando o fallback
  daqui).

## Tarefas

- [x] **2.1 Criar `crates/waxlab-media`** e mover `find_bin`/`ffmpeg()`/`command()` de `waxlab-fs::sys`.
- [x] **2.2 Registro de formatos** (`formats.rs`), dados puros e testados:
  - `AudioFormat { id, extensions, mime, tag_family, lossless, native_decode }`;
  - `SUPPORTED_EXTENSIONS` único — substitui `waxlab-tag::EXTENSIONS`, `waxlab-ui::lib.rs::EXTS`,
    a lista de `similarity/db.rs` e o `native_mime` de `streaming.rs`;
  - decidir e documentar (ADR) a lista final (hoje divergem em `wma`, `alac`, `opus`, `aac`).
- [x] **2.3 Presets de codificação** (`presets.rs`): `mp3_320`, `mp3_256`, `mp3_192`, `mp3_v0`,
      `flac`, `wav`, `aiff`, `m4a_256`, `ogg`, `opus`, e "mesmo formato da origem". Substitui
      `format_ffmpeg_args` (`waxlab-ui/src/lib.rs`) e as duas tabelas de `socket.rs`
      (ConvertAudio e Edit). Teste: todo preset gera arquivo decodificável.
      **Presets precisam de fallback por encoder disponível** (`ffmpeg -encoders`): ex. `ogg` usa
      `libvorbis` e cai para `vorbis -strict -2` (A8: o ffmpeg do Homebrew não tem `libvorbis`).
- [x] **2.4 `Transcoder` / `FfmpegTranscoder`**:
  - `transcode(job, cancel, progress)`: saída em temp do `waxlab-fs`, mata o processo no
    cancelamento (inclusive no `Drop`), lê progresso (`-progress pipe:1`), erro com as últimas
    linhas do stderr;
  - `decode_pcm(path, spec, from_ms)`: stream PCM com `-ss` (usado por player, analyzer, loudness,
    waveform);
  - `probe(path)`: duração/canais/taxa.
- [ ] **2.5 Migrar chamadores**: converter e ConvertAudio, Edit (export/mixdown), analyzer
      (`decode_mono_22k`), loudness (`analyze_with_ffmpeg`), player (`ffmpeg.rs`), repair, stems,
      stream (`download.rs`, `tidal.rs`), espectrograma.
- [x] **2.6 Transcoder falso** (`FakeTranscoder`) para testes de casos de uso sem ffmpeg.
- [ ] **2.7 Trava**: `disallowed-methods` para `std::process::Command::new` fora de `waxlab-media`
      e dos pontos de SO justificados (abrir pasta, `caffeinate`, `diskutil`, self-update).

## Critérios de pronto

- [ ] Uma única lista de extensões e uma única tabela de presets no código.
- [ ] Nenhum `Command::new` para ffmpeg fora de `waxlab-media` (clippy bloqueando).
- [x] Teste: para cada formato suportado, gerar → decodificar → duração correta (±50 ms).
- [x] Teste: cancelar no meio não deixa processo vivo nem arquivo parcial.
- [ ] Testes de casos de uso usam `FakeTranscoder` (rodam sem ffmpeg).

## Riscos e rollback

- Unificar a lista de extensões pode fazer uma ferramenta passar a aceitar/recusar um formato:
  registrar a decisão em ADR e no changelog.
- Rollback por chamador (tarefa 2.5 em commits separados).

## Notas de execução

- 2026-12-04 — **2.1 concluída.** `crates/waxlab-media` criado. `command`, `find_bin`,
  `ffmpeg` e `ffmpeg_for_test` saíram de `waxlab-fs::sys` e estão em `waxlab_media::process`,
  reexportados na raiz. Os chamadores (player, loudness, ui, stream, tag, test-support) passaram
  a usar `waxlab_media::*`. O `waxlab-media` depende do `waxlab-fs`, que vai cuidar da saída
  temporária do transcoder; o contrário não acontece.
- 2026-12-04 — **2.2 concluída.** `waxlab_media::formats::FORMATS` é a única tabela; decisões e
  mudanças visíveis em [ADR 005](../decisoes/005-registro-de-formatos.md). As cinco listas antigas
  viraram duas visões: `is_supported` (tocar, converter, analisar, listar) e `is_taggable` (tags).
  Saíram `waxlab_tag::EXTENSIONS`, o `EXTS` do Converter, a lista da similaridade e o `match` de
  MIME do streaming. O player passou a usar `native_decode`: aac e wma, que davam erro, agora
  tocam via ffmpeg. `alac` deixou de ser tratado como extensão.
- 2026-12-04 — **2.3 concluída.** `waxlab_media::presets::PRESETS` substitui `format_ffmpeg_args`
  e as duas tabelas do `socket.rs` (ConvertAudio e export do Edit). Cada preset lista encoders em
  ordem de preferência, e vale o primeiro que o ffmpeg instalado tem (`ffmpeg -encoders`, lido
  uma vez por processo):
  - `ogg`: `libvorbis`, senão `vorbis -strict -2 -ac 2` (o nativo só aceita estéreo e ignora a
    qualidade). **Corrige A8**;
  - `opus`: `libopus`, senão `opus -strict -2 -ar 48000`;
  - encoder ausente vira `MediaError::EncoderMissing` com a lista tentada.
  - "Mesmo formato" (`same_as_source`) mantém o formato; o que o app não sabe gravar de volta (aac,
    wma, spx) vira WAV, sem segunda perda. Antes, no ConvertAudio, opus também virava WAV; agora
    fica opus.
  - Testes: `presets_real.rs` codifica com cada preset e com cada encoder de fallback presente,
    decodifica de volta e confere a duração (±50 ms); `a8_converts_to_ogg_and_opus_on_any_ffmpeg_build`
    no Converter. Com o ffmpeg do Homebrew (sem `libvorbis`), o preset OGG falhava antes.
- 2026-12-04 — **2.4 e 2.6 concluídas.** `waxlab_media::transcode`:
  - `FfmpegJob` monta a linha de comando: entradas com opções próprias, filtros e `encoding`
    de um preset;
  - `run_ffmpeg` é o único ponto que executa o ffmpeg. O processo roda oculto, morre no
    cancelamento e também no `Drop` (`ChildGuard`). O progresso vem de `-progress pipe:1`, e o
    erro traz as últimas 12 linhas do stderr (`MediaError::Ffmpeg`);
  - o trait `Transcoder`:
    - `transcode`/`transcode_with` gravam por `waxlab_fs::write_via_temp`. O `before_commit`
      roda sobre o temporário pronto, por exemplo para copiar as tags;
    - `probe` lê duração, taxa e canais da saída de `ffmpeg -i`, sem depender de `ffprobe`;
    - `decode_pcm` entrega PCM s16le a partir de um offset e encerra o decoder quando é
      descartado;
  - `FakeTranscoder` (2.6) registra as chamadas, grava pelo mesmo caminho atômico, falha sob
    pedido e respeita o cancelamento.
  - Testes reais (`tests/transcoder_real.rs`):
    - progresso e troca atômica;
    - cancelar um ffmpeg de uma hora: volta `Cancelled`, o arquivo anterior fica intacto, não
      sobra temporário e não sobra processo (`ps`);
    - erro com a mensagem do ffmpeg;
    - PCM a partir de 500 ms com a duração certa.
  - Os critérios "gerar → decodificar → duração" e "cancelar sem processo vivo nem arquivo
    parcial" estão cobertos.
