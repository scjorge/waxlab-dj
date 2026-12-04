# ADR 005 — Um único registro de formatos de áudio, com capacidades

- **Data:** 2026-12-04
- **Status:** aceita
- **Fase:** 2

## Contexto

Havia cinco listas de extensões que não batiam entre si:

| Lista | Tinha | Faltava |
|---|---|---|
| `waxlab-tag::EXTENSIONS` (biblioteca, tags, playlists, Explorer) | mp3 flac aif aiff m4a wav ogg opus spx oga | aac, wma, mp4 |
| `waxlab-ui::lib.rs::EXTS` (entrada do Converter) | mp3 flac wav aiff aif m4a ogg opus aac wma | oga, spx, mp4 |
| `similarity/db.rs::is_audio_ext` | … aac **alac** | wma, oga, spx, mp4 |
| `streaming.rs::native_mime` | … mp4 **alac** webm | wma, spx |
| player (`from_path`) | decodificava aac/wma só se o nativo falhasse; senão erro | — |

`alac` é um codec, não uma extensão: arquivos ALAC são `.m4a`.

## Decisão

- `waxlab_media::formats::FORMATS` é a única tabela. Cada `AudioFormat` tem `id`, `extensions`
  (a preferida primeiro), `mime`, `tag_family`, `lossless` e `native_decode`.
- Formatos suportados: mp3, flac, wav, aiff (`aiff`, `aif`), m4a (`m4a`, `mp4`), ogg (`ogg`,
  `oga`), opus, spx, aac, wma.
- As listas antigas viraram **visões com capacidade**:
  - `is_supported(ext)`: tocar, converter, analisar e listar. Usada pelo Converter, pela
    similaridade, pelo Explorer e pelas playlists;
  - `is_taggable(ext)` (`tag_family` presente): ler e gravar tags. Usada por
    `waxlab_tag::is_supported_audio_path` (Autotag, Quicktag, Loudness) e pelo navegador de
    pastas do editor de tags. aac e wma não têm tags suportadas.
- `waxlab_tag::AudioFileFormat::from_extension` deriva da `tag_family`.
- O player manda direto para o ffmpeg o que não tem decodificador nativo (`native_decode = false`:
  opus, spx, aac, wma). Antes, aac e wma davam erro.
- `webm` continua só no `native_mime` do streaming: aparece em prévias de download, mas não é
  formato de biblioteca.

## Mudanças visíveis (changelog)

- O Explorer e as playlists passam a mostrar `.aac`, `.wma` e `.mp4` como áudio.
- O Converter passa a aceitar `.oga`, `.spx` e `.mp4` como entrada.
- A similaridade passa a analisar `.wma`, `.oga`, `.spx` e `.mp4`.
- O player toca `.aac` e `.wma` (via ffmpeg).
- Editor de tags, Autotag e Quicktag passam a aceitar `.mp4`.

## Alternativas consideradas

- **Uma lista plana única para tudo**: listaria aac/wma no editor de tags, que não sabe gravá-los.
  Descartada; a capacidade fica no próprio registro.
- **Deixar `mp4` de fora** (pode ser vídeo): o leitor de tags e o player já aceitavam `.mp4`, e
  softwares de DJ também. Mantido.
