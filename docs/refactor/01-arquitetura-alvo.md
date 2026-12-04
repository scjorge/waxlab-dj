# 01 — Arquitetura alvo

## Visão

Arquitetura em camadas (hexagonal / *ports and adapters*). As dependências apontam **só para
dentro**: a interface conhece a aplicação, a aplicação conhece o domínio e as portas, e os
adaptadores implementam as portas. Nada no domínio sabe que existe disco, ffmpeg, SQLite ou
websocket.

```
┌──────────────────────────────────────────────────────────────┐
│ Interface    handlers do websocket (finos) · CLI · eventos   │  waxlab-ui, waxlab-dj-cli, waxlab-dj
├──────────────────────────────────────────────────────────────┤
│ Aplicação    casos de uso: ConvertFiles, ApplyLoudness,      │  waxlab-app (novo)
│              RenameFiles, MoveEntries, SaveTags, Analyze…    │
│              JobRunner (parar/drenar/progresso, uma vez só)  │
├──────────────────────────────────────────────────────────────┤
│ Domínio      regras puras, sem IO: modelo de tags,           │  waxlab-tag (modelo), waxlab-renamer
│              templates, matemática de loudness/energia,      │  (template), waxlab-loudness (núcleo)
│              registro de formatos                            │
├──────────────────────────────────────────────────────────────┤
│ Portas       traits: FileSystem, Transcoder, AudioDecoder,   │  definidas em waxlab-fs, waxlab-media,
│              LibraryRepo, Clock, Progress, Cancel            │  waxlab-app
├──────────────────────────────────────────────────────────────┤
│ Adaptadores  RealFs (operações seguras) · FfmpegTranscoder · │  waxlab-fs, waxlab-media,
│              SQLite · rodio · HTTP das plataformas           │  waxlab-player, waxlab-platforms
└──────────────────────────────────────────────────────────────┘
```

## Crates no estado final

| Crate | Camada | Responsabilidade | Depende de |
|---|---|---|---|
| `waxlab-shared` | base | logging, settings, utilidades puras | — |
| **`waxlab-fs`** (novo) | porta + adaptador | trait `FileSystem`, `RealFs`, `FaultFs` (testes), operações seguras, diferenças de SO | `waxlab-shared` |
| **`waxlab-media`** (novo) | porta + adaptador | registro de formatos/extensões, presets, trait `Transcoder`, `FfmpegTranscoder`, localização de binários | `waxlab-fs`, `waxlab-shared` |
| `waxlab-tag` | domínio + adaptador | modelo de tags e leitura/escrita por formato; escrita via `waxlab-fs` | `waxlab-fs` |
| `waxlab-renamer` | domínio | parser/avaliação de templates, plano de renomeação (puro) | `waxlab-tag` |
| `waxlab-loudness` | domínio + adaptador | medição/ganho (núcleo puro) e aplicação nos arquivos | `waxlab-tag`, `waxlab-media`, `waxlab-fs` |
| `waxlab-player` | adaptador | reprodução (rodio) e decodificação | `waxlab-media` |
| `waxlab-transfer` | aplicação/adaptador | fila de cópia/movimentação de longa duração, sobre `waxlab-fs` | `waxlab-fs` |
| `waxlab-platforms`, `-tagger`, `-autotag`, `-stream`, `-playlist` | adaptadores/aplicação | sem mudança de papel; passam a usar `waxlab-fs`/`waxlab-media` | — |
| **`waxlab-app`** (novo) | aplicação | casos de uso extraídos de `waxlab-ui` (converter, analyzer, explorer, edit/export, stems, similaridade), `JobRunner` | domínio + portas |
| `waxlab-ui` | interface | servidor axum, websocket, handlers finos por feature, streaming HTTP | `waxlab-app` |
| `waxlab-dj`, `waxlab-dj-cli` | interface | binários (GUI e CLI) usando os mesmos casos de uso | `waxlab-ui`/`waxlab-app` |

## Portas (traits) principais

Esboço; a assinatura final é decidida na fase correspondente e registrada em ADR.

```rust
// waxlab-fs
pub trait FileSystem: Send + Sync {
    fn metadata(&self, p: &Path) -> io::Result<Metadata>;
    fn read_dir(&self, p: &Path) -> io::Result<Vec<DirEntry>>;
    fn open_read(&self, p: &Path) -> io::Result<Box<dyn Read + Send>>;
    // Operações seguras: a única forma de mudar o disco
    fn write_atomic(&self, p: &Path, data: &[u8]) -> Result<(), FsError>;
    fn rewrite_in_place(&self, p: &Path, f: &mut dyn FnMut(&Path) -> Result<(), FsError>) -> Result<(), FsError>;
    fn copy(&self, from: &Path, to: &Path, opts: CopyOpts) -> Result<CopyOutcome, FsError>;
    fn move_(&self, from: &Path, to: &Path, opts: MoveOpts) -> Result<MoveOutcome, FsError>;
    fn trash(&self, p: &Path) -> Result<(), FsError>;
    fn delete_permanently(&self, p: &Path) -> Result<(), FsError>;
    fn same_file(&self, a: &Path, b: &Path) -> bool;
}

// waxlab-media
pub trait Transcoder: Send + Sync {
    fn transcode(&self, job: &TranscodeJob, cancel: &CancelToken, progress: &dyn Progress) -> Result<PathBuf, MediaError>;
    fn decode_pcm(&self, p: &Path, spec: PcmSpec, from_ms: u64) -> Result<Box<dyn PcmStream>, MediaError>;
}

// waxlab-app
pub trait Progress: Send + Sync { fn report(&self, event: ProgressEvent); }
pub trait LibraryRepo: Send + Sync { /* consultas/gravações usadas pelos casos de uso */ }
pub trait Clock: Send + Sync { fn now(&self) -> SystemTime; }
```

## Invariantes das operações de arquivo

Toda operação de `waxlab-fs` garante, em qualquer SO, sistema de arquivos (APFS, NTFS, ext4, exFAT,
FAT32, SMB) e ponto de falha (erro, cancelamento, queda de energia, pendrive removido):

1. **Nada se perde:** em todo instante existe o original intacto **ou** o resultado completo.
   Nunca os dois ausentes, nunca um arquivo pela metade com o nome final.
2. **Nada é sobrescrito sem pedido explícito**, e "sobrescrever" substitui de forma atômica —
   o destino antigo só some quando o novo está completo e gravado (`fsync`).
3. **Pastas são mescladas, nunca substituídas inteiras**, salvo pedido explícito.
4. **Identidade de arquivo é real:** `same_file` usa inode (Unix) / índice de arquivo (Windows);
   renomear só a caixa funciona em discos sem distinção de maiúsculas.
5. **Mover entre drives = copiar + verificar (tamanho e, opcionalmente, hash) + apagar origem**;
   a origem só é apagada depois do destino estar durável.
6. **Symlinks e hard links** têm comportamento definido e documentado (nunca perdidos em silêncio).
7. **Temporários** são ocultos, reconhecíveis (`is_safe_rewrite_temp`) e limpos no erro e na
   próxima varredura.
8. **Erros são tipados** (`FsError`: sem espaço, sem permissão, em uso, não existe, conflito…) e
   viram mensagens claras para o usuário.

## Regras de dependência (e como o build as garante)

| Regra | Mecanismo |
|---|---|
| Nenhum `std::fs::{rename, remove_file, remove_dir_all, copy, write}` / `File::create` fora de `waxlab-fs` | `clippy.toml` → `disallowed-methods`, com `#[allow]` só dentro de `waxlab-fs` |
| Nenhum `Command::new("ffmpeg")` fora de `waxlab-media` | `disallowed-methods` para `std::process::Command::new` fora de `waxlab-media`/`waxlab-fs::sys` |
| Domínio sem IO | Crates de domínio não dependem de `waxlab-fs`/`tokio`; revisão |
| `waxlab-ui` sem regra de negócio | Handlers só chamam `waxlab-app`; limite de tamanho por handler |
| Sem `unwrap`/`expect` em produção nos crates críticos | `#![deny(clippy::unwrap_used, clippy::expect_used)]` em `waxlab-fs`, `waxlab-media`, `waxlab-app`, `waxlab-tag` |

## Fluxo de um caso de uso (exemplo: converter)

```
Frontend ──ConverterStart──▶ handler (waxlab-ui/handlers/converter.rs)
                               │ valida/desserializa
                               ▼
                         ConvertFiles::run (waxlab-app)
                               │ JobRunner: lock de execução, StopToken, progresso
                               │ para cada arquivo:
                               │   formats.resolve(preset)            (waxlab-media, puro)
                               │   transcoder.transcode(job, cancel)  (waxlab-media → ffmpeg)
                               │   tags.copy(src, tmp)                (waxlab-tag)
                               │   fs.move_(tmp, out, Replace)        (waxlab-fs, atômico)
                               │   fs.trash(src) se pedido            (waxlab-fs)
                               ▼
                         Progress → eventos tipados ──▶ Frontend
```

Nos testes, o mesmo `ConvertFiles` roda com `FaultFs` e um `Transcoder` falso, sem ffmpeg e sem
disco real.
