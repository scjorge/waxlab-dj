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
- [ ] **2.3 Presets de codificação** (`presets.rs`): `mp3_320`, `mp3_256`, `mp3_192`, `mp3_v0`,
      `flac`, `wav`, `aiff`, `m4a_256`, `ogg`, `opus`, e "mesmo formato da origem". Substitui
      `format_ffmpeg_args` (`waxlab-ui/src/lib.rs`) e as duas tabelas de `socket.rs`
      (ConvertAudio e Edit). Teste: todo preset gera arquivo decodificável.
      **Presets precisam de fallback por encoder disponível** (`ffmpeg -encoders`): ex. `ogg` usa
      `libvorbis` e cai para `vorbis -strict -2` (A8: o ffmpeg do Homebrew não tem `libvorbis`).
- [ ] **2.4 `Transcoder` / `FfmpegTranscoder`**:
  - `transcode(job, cancel, progress)`: saída em temp do `waxlab-fs`, mata o processo no
    cancelamento (inclusive no `Drop`), lê progresso (`-progress pipe:1`), erro com as últimas
    linhas do stderr;
  - `decode_pcm(path, spec, from_ms)`: stream PCM com `-ss` (usado por player, analyzer, loudness,
    waveform);
  - `probe(path)`: duração/canais/taxa.
- [ ] **2.5 Migrar chamadores**: converter e ConvertAudio, Edit (export/mixdown), analyzer
      (`decode_mono_22k`), loudness (`analyze_with_ffmpeg`), player (`ffmpeg.rs`), repair, stems,
      stream (`download.rs`, `tidal.rs`), espectrograma.
- [ ] **2.6 Transcoder falso** (`FakeTranscoder`) para testes de casos de uso sem ffmpeg.
- [ ] **2.7 Trava**: `disallowed-methods` para `std::process::Command::new` fora de `waxlab-media`
      e dos pontos de SO justificados (abrir pasta, `caffeinate`, `diskutil`, self-update).

## Critérios de pronto

- [ ] Uma única lista de extensões e uma única tabela de presets no código.
- [ ] Nenhum `Command::new` para ffmpeg fora de `waxlab-media` (clippy bloqueando).
- [ ] Teste: para cada formato suportado, gerar → decodificar → duração correta (±50 ms).
- [ ] Teste: cancelar no meio não deixa processo vivo nem arquivo parcial.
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
