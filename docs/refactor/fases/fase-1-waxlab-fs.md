# Fase 1 — Camada de arquivos `waxlab-fs`

**Status:** ✅ · **Tamanho:** G · **Depende de:** Fase 0

## Objetivo

Uma única camada, auditada e testada com injeção de falhas, por onde passa **toda** alteração de
disco do app. É a fase que materializa a premissa do produto. Ver
[ADR 002](../decisoes/002-camada-de-arquivos-unica.md) e as invariantes em
[01-arquitetura-alvo.md](../01-arquitetura-alvo.md#invariantes-das-operações-de-arquivo).

## Escopo

- Entra: crate `waxlab-fs`; trait `FileSystem`; `RealFs`; `FaultFs`; 6 operações seguras; migração
  das 15 implementações listadas no diagnóstico; correção de A1–A4; bloqueio via clippy.
- Não entra: ffmpeg/formatos (Fase 2); reorganizar handlers (Fase 3).

## Tarefas

### 1.A Fundação

- [x] **1.1 Criar o crate** `crates/waxlab-fs` e mover para ele `waxlab_shared::sys`
      (`sync_file`, `sync_dir`, `same_file`, `command`, `find_bin`, `ffmpeg`), mantendo reexport
      temporário em `waxlab-shared` para não quebrar chamadores.
- [x] **1.2 `FsError` tipado** (`thiserror`): `NotFound`, `AlreadyExists`, `PermissionDenied`,
      `InUse` (Windows sharing violation / EBUSY), `NoSpace` (ENOSPC / ERROR_DISK_FULL),
      `CrossDevice`, `Conflict`, `Cancelled`, `Io(io::Error)`; conversão de `io::Error` por SO;
      mensagem amigável (`user_message()`) em PT/EN via chave i18n.
- [x] **1.3 Trait `FileSystem` + `RealFs`** (assinaturas em ADR antes de implementar). Operações de
      leitura (`metadata`, `read_dir`, `open_read`, `exists`) e as operações seguras abaixo.
- [x] **1.4 `FaultFs`**: decorador com roteiro de falhas (`fail_on(op, nth, erro)`,
      `crash_after(step)` que interrompe sem limpeza) e registro das operações executadas.

### 1.B Operações seguras (cada uma com testes de contrato + falha + propriedade)

- [x] **1.5 `write_atomic(path, bytes)`** — temp oculto no mesmo diretório → escrita → `sync_file`
      → rename → `sync_dir`. Substitui `waxlab_shared::write_atomic`, `write_json_atomic`,
      `waxlab-loudness/apply.rs::write_atomic`.
- [x] **1.6 `rewrite_in_place(path, f)`** — base do `safe_rewrite` atual (clone APFS/btrfs ou cópia
      com metadados, `f` altera o temp, fsync, rename, preserva symlink, trata hard link e
      AppleDouble `._` em exFAT). `waxlab-tag::safe_rewrite` passa a delegar.
- [x] **1.7 `copy(from, to, opts)`** — arquivo: temp + fsync + rename (substitui
      `renamer::copy_atomic` e reaproveita o melhor de `transfer::copy_single_file_atomic`,
      incluindo progresso e cancelamento). Pasta: recursiva, **mescla** por padrão, política de
      conflito (`Skip | Replace | KeepBoth`), symlinks copiados como symlinks.
- [x] **1.8 `move_(from, to, opts)`** — mesmo volume: rename (com o passo duplo para mudança só de
      caixa); volumes diferentes: `copy` + verificação (tamanho; hash opcional) + `sync` +
      remoção da origem **por último**. Conflito com destino existente: substituição atômica
      (arquivo) ou mescla (pasta) — **nunca apagar o destino antes**.
- [x] **1.9 `trash(path)` / `delete_permanently(path)`** — wrapper do crate `trash` com fallback e
      erro claro quando a lixeira não existe (pendrive FAT, rede).
- [x] **1.10 `unique_dest_path`** — mover de `waxlab-transfer::fs_utils` e usar `same_file` e
      comparação sem distinção de maiúsculas em macOS/Windows.
- [x] **1.11 Nomes válidos multiplataforma** — `sanitize_component(name)`: caracteres proibidos,
      controle, nomes reservados (`CON`, `NUL`, `COM1`…), ponto/espaço final, limite de 255 bytes;
      teste de propriedade (R-006). Unificar com `transfer::sanitize_fat_component` e
      `stream::sanitize_filename`.

### 1.C Migração (uma tarefa por chamador; cada uma com teste de caracterização da Fase 0 passando)

- [x] **1.12 Explorer** (`waxlab-ui/src/browser.rs`): `copy_entries`, `move_entries`,
      `delete_entries`, rename, mkdir, duplicate → `waxlab-fs`. **Corrige A1, A2, A3, A4**: remover
      os `#[ignore]` dos testes de caracterização.
- [x] **1.13 Transfer** (`waxlab-transfer/src/engine.rs`, `fs_utils.rs`): usar `copy`/`move_`;
      manter o modelo de fila/retomada; `light_sync`/`durability_barrier` viram detalhe do `RealFs`.
- [x] **1.14 Tags** (`waxlab-tag/src/lib.rs::safe_rewrite`, `repair.rs`).
- [x] **1.15 Renamer** (`waxlab-renamer/src/lib.rs::rename_one`, `copy_atomic`).
- [x] **1.16 Converter** (`waxlab-ui/src/lib.rs::convert_audio_with_config`) e export do Edit
      (`socket.rs` `.edit-tmp`).
- [x] **1.17 Loudness** (backup `.wltmp-bak`, `apply.rs`).
- [x] **1.18 Stems** (`stems.rs::write_stereo_wav_atomic`), embeddings
      (`similarity/embedding.rs::save_embedding_atomic`), índice (`similarity/search.rs`),
      `similarity/db.rs::save_atomic`.
- [x] **1.19 Autotag** (`waxlab-autotag/src/lib.rs::move_file`), downloads (`waxlab-stream`),
      settings (`waxlab-shared`), projetos do Edit (`EditSaveProject`/`EditDeleteProject`…).

### 1.D Trava

- [x] **1.20 `clippy.toml` `disallowed-methods`**: `std::fs::{rename, remove_file, remove_dir,
      remove_dir_all, copy, write}`, `std::fs::File::create`, `trash::delete` — permitidos só em
      `waxlab-fs` (via `#[allow]` local). Exceções justificadas (ex.: escrita em diretório temporário
      próprio) documentadas com comentário `// fs-exempt: motivo`.
- [x] **1.21 Remover** os reexports temporários e as implementações antigas.

## Critérios de pronto

- [x] Nenhum uso de métodos proibidos fora de `waxlab-fs` (clippy bloqueando, `-D warnings` neste lint).
- [x] Bateria de contrato passa contra `RealFs` e `FaultFs` nos 3 SOs.
- [x] Para cada operação segura: teste percorrendo todos os pontos de falha confirma a invariante
      "original intacto **ou** resultado completo".
- [x] Testes de propriedade de mover/copiar (conteúdo preservado) e de nomes válidos.
- [x] A1–A4 corrigidos, com testes de regressão (atualizar [regressoes.md](../regressoes.md)).
- [x] Cobertura de `waxlab-fs` ≥ 90%.
- [ ] Teste manual: copiar/mover pasta grande entre disco interno e pendrive exFAT, removendo o
      pendrive no meio (macOS e Windows reais) — nada perdido. *(Transferido para o checklist 7.3.)*

## Riscos e rollback

- **Mudança de comportamento do Explorer** (pastas passam a ser mescladas): é correção de bug;
  comunicar no changelog. Se necessário, opção explícita "substituir pasta".
- **Desempenho** (fsync por arquivo em lotes grandes): `RealFs` agrupa `sync_dir` por diretório
  (como o `durability_barrier` do transfer); medir com 10 mil arquivos pequenos antes/depois.
- Migração é por chamador: cada tarefa 1.12–1.19 é um commit reversível isoladamente.

## Notas de execução

- 2026-12-04 — **1.1–1.4, 1.8, 1.10, 1.12 concluídas.**
  - **1.1:** `crates/waxlab-fs` criado; `sys` foi movido para lá, e `waxlab-shared` reexporta
    (`pub use waxlab_fs::sys`) até a 1.21. O `waxlab-fs` não depende de crate interno; o
    `waxlab-shared` depende dele (ver ADR 004).
    `sys::sync_file` no Unix passou a usar um handle só de leitura, porque o fsync não exige
    escrita. No Windows, um arquivo somente leitura tem o atributo removido durante o flush e
    restaurado depois. Antes, copiar um arquivo 0444 (de um cartão travado) falhava no flush.
  - **1.2:** `FsError` classifica códigos do Unix (EBUSY, ETXTBSY, EXDEV, ENOSPC, EDQUOT) e do
    Windows (32/33 em uso, 17 outro drive, 39/112 disco cheio). Cada variante tem uma
    `i18n_key()` (`fs.error.*`); as traduções no front entram na Fase 4.
  - **1.3:** [ADR 004](../decisoes/004-porta-filesystem-primitivas.md) decide que o trait tem só
    primitivas e que as operações seguras são código único em `ops.rs`.
  - **1.4:** `FaultFs` com `fail_step`, `fail_on`, `crash_after` e `log`.
  - **Testes:**
    - `tests/contract.rs`: 19 casos, rodados contra `RealFs` e `FaultFs` transparente;
    - `tests/faults.rs`: varredura de falha e queda em todos os passos de `write_atomic`, copiar
      com substituição (A3), mesclar pasta copiando ou movendo (A1), mover arquivo ou pasta no
      mesmo drive e entre drives (simulado com `CrossesDevices` no 1º rename), e rename só de caixa;
    - propriedade: 25 árvores aleatórias, com gerador determinístico (sem `proptest`, porque o
      build é offline).
  - **1.8:** `move_` nunca apaga o destino antes. Entre drives, a origem de cada arquivo só sai
    depois da cópia verificada (tamanho) e sincronizada. O mesmo arquivo com outra grafia vira
    no-op ou rename só de caixa (A4).
  - **1.12:** o Explorer (`copy_entries`, `move_entries`, `delete_entries`, `rename_entry`,
    `create_dir`, `duplicate_entries`) usa só `waxlab-fs`; `copy_recursive` e `is_same_entry` foram
    removidos. Os testes A1, A2 e A4 perderam o `#[ignore]` e passam. A3 fica coberto pela
    varredura de falhas do `copy`.
  - **Mudança de comportamento** (correção de bug, vai no changelog):
    - "sobrescrever" agora mescla pastas;
    - mover um item para a própria pasta não cria mais `song (copy).mp3`, é no-op;
    - symlinks são copiados como symlinks.
  - **Surpresas nos 3 SOs:**
    - sob Wine, `std::fs::copy` devolve 0 bytes copiados, embora copie o conteúdo. A contagem de
      bytes agora vem do tamanho verificado do temporário;
    - o Wine sem locale UTF-8 não cria nomes não ASCII (`ç`): o `test-all.sh` exporta
      `LANG=C.UTF-8`.
- 2026-12-04 — **1.5–1.7, 1.9, 1.11, 1.13–1.21 concluídas.**
  - **Migração (1.13–1.19):** commits `477efd5` (tags, repair, renamer, loudness), `cfcef6e`
    (converter, export/mixdown do Edit, projetos, stems, similaridade), `25dc340` (settings, logs,
    autotag, downloads, yt-dlp) e `48990bb` (transfer). Duas operações novas sustentam a
    migração:
    - `write_via_temp(target, produce)`: um produtor externo (ffmpeg, download, render) grava num
      temporário oculto com a mesma extensão; resultado vazio é recusado, e o destino só é
      trocado de forma atômica no fim;
    - `rewrite_in_place(path, f)`: base do `safe_rewrite` das tags.
  - **Bugs encontrados e corrigidos na migração** (todos em [regressoes.md](../regressoes.md)):
    R-017 (export do Edit), R-018 (mixdown sobrescrevia), R-019 (intermediário do rename de caixa
    era descartável), R-020 (download truncado), R-021/R-022/R-023 (transfer).
  - **1.7:** `copy_with` e `move_with` aceitam `Control { cancel, progress }`. O cancelamento é
    checado **entre** arquivos: cada arquivo do destino está completo ou ausente, e, num mover,
    cada arquivo continua na origem ou já está completo no destino. O progresso é por arquivo; o
    transfer mantém o seu progresso por bytes. Teste: `faults::{copy_with_cancels_between_files,
    move_with_cancels_between_files_across_drives}`.
  - **1.9:** `trash` confere antes que todos os caminhos existem (nada vai para a lixeira se
    algum faltar) e devolve `FsError::TrashUnavailable` quando o sistema recusa. No Windows,
    recusa de antemão em drive removível ou de rede: ali o "mover para a lixeira" apagaria de vez
    (R-024). Confirmação com pendrive real na Fase 7.
  - **1.11:** `sanitize_component` (caracteres proibidos, controle, nomes reservados, ponto/espaço
    final, 255 bytes preservando a extensão, idempotente) substitui
    `transfer::sanitize_fat_component` e `stream::sanitize_filename`. O renamer sanitiza cada parte
    do nome gerado (R-006).
  - **1.20:** `clippy.toml` proíbe `std::fs::{rename, remove_file, remove_dir, remove_dir_all, copy,
    write, create_dir, create_dir_all}`, `File::create` e `trash::{delete, delete_all}`. A trava
    roda no CI e no `scripts/test-all.sh` para macOS, Linux e Windows (`cargo xwin clippy`). As
    exceções têm `#[allow]` com comentário `fs-exempt` (auto-update, WAV gravado em temp próprio).
    Atenção: o clippy guarda cache e não reavalia quando só o `clippy.toml` muda; para conferir,
    toque os fontes.
  - **1.21:** o reexport `waxlab_shared::sys` saiu; `copy_atomic`, `copy_recursive`,
    `is_same_entry` e os contadores de temporário próprios foram removidos.
  - **Cobertura:** não dá para medir localmente (o LLVM do Rust é mais novo que o do Xcode, e o
    build é offline). O job `fs-coverage` do CI roda `cargo llvm-cov -p waxlab-fs
    --fail-under-lines 90`.
  - **Pendente para fechar a fase:** o teste manual com pendrive (remover no meio da cópia em
    macOS e Windows reais) fica para a Fase 7, que é a validação real.
- 2026-12-04 — **Fase fechada.** A cobertura de linhas do `waxlab-fs` no CI (Linux) está acima de
  90%: foi de 83,8% para 90,2% com `tests/edges.rs` (erros, nomes inválidos, conflitos, nomes longos,
  cópia curta detectada, symlink entre drives) e testes do `RealFs`. As linhas ainda descobertas
  no Linux são, quase todas, o rename só de caixa: o disco do Linux diferencia maiúsculas, e esse
  caminho é exercitado no macOS e no Windows. O teste manual com pendrive foi transferido para o
  checklist 7.3 (Fase 7), que já previa remover o pendrive no meio de uma movimentação.
