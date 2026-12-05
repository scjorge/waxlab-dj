# 00 — Diagnóstico (a foto do "antes")

Levantado em 2026-12-04, sobre o código da branch `master` (incluindo as mudanças ainda não
commitadas daquela data). Os números servem de linha de base para medir o progresso.

## Tamanho

| Item | Valor |
|---|---|
| Rust (14 crates) | ~48.700 linhas |
| `waxlab-ui` | ~18.000 linhas (37% do Rust) |
| `crates/waxlab-ui/src/socket.rs` | 4.973 linhas |
| `handle_message` (socket.rs) | **~3.800 linhas em uma única função, 142 ações** |
| Maiores arquivos Rust | `socket.rs` 4.973 · `similarity/db.rs` 3.396 · `transfer/engine.rs` 2.028 · `similarity/discovery.rs` 1.682 · `autotag/lib.rs` 1.539 |
| Maiores arquivos do frontend | `Edit.vue` 5.779 · `i18n.ts` 3.095 · `QuickTag.vue` 2.939 · `PlayerBar.vue` 2.423 · `Playlists.vue` 2.246 · `Discovery.vue` 2.141 |

## Avaliação por princípio

| Dimensão | Estado | Nota |
|---|---|---|
| Modularidade macro | 14 crates, grafo sem ciclos, `tag`/`shared` na base | 🟢 |
| **S** — Responsabilidade única | `handle_message` mistura protocolo, regra de negócio e disco; `waxlab-ui` concentra converter, analyzer, stems, similaridade, explorer | 🔴 |
| **O/L** — Aberto/fechado, substituição | Bons: `AudioSource` (7 impls), plataformas (`match_track` ×17), `Tag` (ID3/FLAC/MP4/Vorbis) | 🟢 |
| **I** — Segregação de interfaces | Traits de tag grandes, mas coesos | 🟡 |
| **D** — Inversão de dependência | Ausente: `std::fs`, ffmpeg, SQLite e HTTP chamados direto; 33 globais/locks só em `socket.rs` | 🔴 |
| DRY | Ver "Duplicações" abaixo | 🔴 |
| Tratamento de erros | 566 `unwrap`/`expect` fora de testes; 51 `.lock().unwrap()` | 🟠 |
| Contrato front ↔ back | JSON livre por string de `action`; sem tipos compartilhados | 🟠 |
| Testes Rust | 76 testes / 48,7 mil linhas | 🔴 |
| Testes frontend | Nenhum (sem script `test`/`lint` no `package.json`) | 🔴 |
| CI | `.github/workflows/build.yml` só compila; não roda testes | 🔴 |
| Ferramentas | Sem `rustfmt.toml`, `clippy.toml`, ESLint | 🟠 |

### Testes por crate (linha de base)

| Crate | Testes | Linhas |
|---|---|---|
| waxlab-autotag | 0 | 2.415 |
| waxlab-dj | 0 | 401 |
| waxlab-dj-cli | 0 | 526 |
| waxlab-loudness | 10 | 1.410 |
| waxlab-platforms | 7 | 6.143 |
| waxlab-player | 3 | 975 |
| waxlab-playlist | 0 | 114 |
| waxlab-renamer | 4 | 1.502 |
| waxlab-shared | 3 | 608 |
| waxlab-stream | 17 | 4.950 |
| waxlab-tag | 11 (+2 integração) | 4.695 |
| waxlab-tagger | 0 | 1.322 |
| waxlab-transfer | 6 | 5.539 |
| waxlab-ui | 15 | 18.059 |

## Duplicações (onde os bugs nascem)

### 12 implementações de "gravar/copiar/mover com segurança"

Cada uma com garantias diferentes:

| Local | Função | Observação |
|---|---|---|
| `waxlab-shared/src/lib.rs:347` | `write_atomic`, `write_json_atomic` | temp + fsync + rename |
| `waxlab-shared/src/lib.rs:386` | `copy_dir_recursive` | sem atomicidade |
| `waxlab-tag/src/lib.rs:139` | `safe_rewrite` (+ `copy_for_rewrite`) | clone APFS/btrfs, temp + rename |
| `waxlab-tag/src/repair.rs` | saída do ffmpeg → rename | própria |
| `waxlab-loudness/src/apply.rs:73` | `write_atomic` | segunda versão |
| `waxlab-loudness/src/lib.rs:~626` | backup `.wltmp-bak` | própria |
| `waxlab-renamer/src/lib.rs:189` | `copy_atomic` | própria |
| `waxlab-ui/src/lib.rs:~413` | converter `.wlconv` | própria |
| `waxlab-ui/src/socket.rs:~965` | export do Edit `.edit-tmp` | própria |
| `waxlab-ui/src/stems.rs:500` | `write_stereo_wav_atomic` | própria |
| `waxlab-ui/src/similarity/embedding.rs:380` | `save_embedding_atomic` | própria |
| `waxlab-ui/src/similarity/db.rs:435` | `save_atomic` | própria |
| `waxlab-ui/src/browser.rs:303–400` | `copy_recursive`, `copy_entries`, `move_entries` | **sem nenhuma garantia** (ver bugs) |
| `waxlab-transfer/src/engine.rs:1662` | `copy_single_file_atomic` | a mais robusta, não reaproveitada |
| `waxlab-autotag/src/lib.rs:1258` | `move_file` | própria |

Evidência do custo: o bug de `File::open(..).sync_all()` (falha sempre no Windows) estava copiado
em **6** dessas implementações (corrigido em 2026-12-04, ver [regressoes.md](regressoes.md)).

### Formatos e ffmpeg

- **3 tabelas de presets do ffmpeg**, já divergentes: `waxlab-ui/src/lib.rs:~247`
  (`format_ffmpeg_args`), `waxlab-ui/src/socket.rs:~951` (ConvertAudio), `socket.rs:~1059` (Edit).
  O Converter tem `opus`, `mp3_256`, `mp3_192`; o Edit não.
- **3 listas de extensões suportadas**, divergentes: `waxlab-tag/src/lib.rs:33` (`EXTENSIONS`, 10),
  `waxlab-ui/src/lib.rs:~289` (`EXTS`, inclui `wma`), `waxlab-ui/src/similarity/db.rs:~2269`
  (inclui `alac`).
- **13 pontos** que criam processo do ffmpeg diretamente (hoje via `waxlab_shared::sys::command`).
- Até 2026-12-04 havia 3 cópias de `find_ffmpeg` (consolidadas em `waxlab_shared::sys::ffmpeg`).

### Controle de execução de tarefas longas

Cada ferramenta reimplementa "parar, drenar trabalho em andamento, impedir execução dupla,
progresso":

- `StopSignal`: `STOP_TAGGING` (autotag), `STOP_LOUDNESS`, `ANALYZER_STOP`, `CONVERTER_STOP`,
  `RENAMER_STOP`, `REPAIR_STOP`.
- Locks de execução: `REPAIR_RUN`, `LOUDNESS_RUN`, `CONVERTER_RUN`, `ANALYZER_RUN`.
- Contador de geração: `MANUAL_TAG_GEN`.
- A lógica de drenar o `JoinSet` ao parar está copiada em Analyzer, Repair, Converter e Loudness.

## Bugs conhecidos ainda abertos (entram nas fases)

| # | Onde | Problema | Fase |
|---|---|---|---|
| A1 | `browser.rs::move_entries` | Com "sobrescrever", **apaga o destino (inclusive pasta inteira com `remove_dir_all`) antes de mover**; se o mover falhar, o conteúdo antigo já foi perdido; pastas são substituídas em vez de mescladas | 1 |
| A2 | `browser.rs::move_entries` (fallback entre drives) | `copy_recursive` ignora symlinks e depois `remove_dir_all(src)` os apaga | 1 |
| A3 | `browser.rs::copy_entries` | "Sobrescrever" grava direto sobre o destino (`std::fs::copy` trunca antes); queda no meio = arquivo truncado | 1 |
| A4 | `browser.rs` | Comparações `dst == src` exatas; ignoram disco sem distinção de maiúsculas | 1 |
| A5 | Windows | Caminhos > 260 caracteres falham (sem manifesto `longPathAware`) — **7.1:** a biblioteca padrão já usa `\\?\` sozinha (teste de contrato com 300+ caracteres em todas as operações do `waxlab-fs`); manifesto `longPathAware` no `.exe`; a checagem de lixeira resolvia mal o drive de caminho longo (R-043). Testes verdes na CI Windows (47545773948) | 7 |
| A6 | `crates/waxlab-dj/build.rs` | `#[cfg(windows)]` avalia o host: build cruzado via Docker não aplica o ícone — **7.2 ✅:** alvo por `CARGO_CFG_TARGET_OS`, `llvm-rc` no build cruzado; conferido no `.exe` do Docker (ICON, GROUP_ICON, MANIFEST) | 7 |
| A7 | `client/src` | Webview pode não tocar `.opus` nativamente (não verificado) — **6.8:** decisão por `canPlayType` com codec, fallback pelo backend em erro ou travamento, e2e por formato no Chromium; WebKit no checklist 7.3 | 6/7 |

## Contrato front ↔ back

- O backend desserializa `Action` (enum serde, 142 variantes) — tipado no Rust.
- O frontend envia objetos literais e lê respostas por nome de campo, sem tipos gerados.
- Exemplo de bug causado: Loudness lia `json.track` quando o backend mandava `json.status.track`.

## Frontend

- Estado global no objeto `$1t` (`client/src/scripts/onetagger.ts`, 1.626 linhas).
- Lógica de negócio dentro dos componentes; componentes de 2–6 mil linhas.
- Sem testes, sem lint.

## O que já está bom e deve ser preservado

- Separação em crates e grafo sem ciclos.
- Traits `AudioSource`, plataformas de tagging e `Tag`.
- `safe_rewrite` (tags) e `copy_single_file_atomic` (transfer) como bases de desenho.
- `StopSignal`/`StopToken` por execução (base do futuro `JobRunner`).
- `waxlab_shared::sys` (sync, command oculto, busca de binários, `same_file`) — embrião do
  `waxlab-fs`.

## Depois (2026-12-05, fim das Fases 0–6 e das partes automatizáveis da Fase 7)

Mesmas medidas da linha de base, sobre a branch `refact`.

| Item | Antes (2026-12-04) | Depois |
|---|---|---|
| Crates Rust | 14 | 18 (`waxlab-fs`, `waxlab-media`, `waxlab-app`, `waxlab-test-support`) |
| Linhas Rust | ~48.700 | ~67.000 (inclui ~365 testes e os casos de uso que saíram do `waxlab-ui`) |
| `waxlab-ui` | ~18.000 linhas | 3.706 linhas (só protocolo e handlers finos) |
| `socket.rs` / `handle_message` | 4.973 linhas, uma função de ~3.800 com 142 ações | 134 linhas; uma ação por handler em `handlers/` |
| Maior arquivo Rust | `socket.rs` 4.973 | `similarity/db.rs` 3.523 (SQLite, sem regra de arquivo) |
| Testes Rust | 76 | 365 `#[test]` (386 casos com os parametrizados); CI nos 3 SOs |
| Cobertura | — | `waxlab-fs` ≥ 90%; `waxlab-app` (features de arquivo) 84,6% |
| `unwrap`/`expect` fora de testes | 566 | 0: o clippy bloqueia em todos os crates de produção |
| `.lock().unwrap()` | 51 | 0 (`PoisonError::into_inner`, lint bloqueando) |
| Operações de disco fora de `waxlab-fs` | 12 implementações de "gravar/copiar/mover com segurança" | 0 (o `clippy::disallowed_methods` bloqueia) |
| ffmpeg / decisão de formato fora de `waxlab-media` | espalhados | 0; um registro de formatos (`formats.rs`) |
| Contrato front ↔ back | JSON livre | `generated/protocol.ts` gerado do Rust, checado na CI |
| Maior arquivo do frontend | `Edit.vue` 5.779 | `scripts/quicktag.ts` 753; maior `.vue`: 598 |
| `i18n.ts` | 3.095 linhas | 26 arquivos por feature e idioma; teste de chaves e placeholders |
| Objeto global `$1t` | 1.626 linhas | fachada de 122 linhas sobre 10 stores |
| Testes frontend | nenhum | vitest 134 · Playwright 34 (fluxos no disco, formatos, capturas) |
| ESLint | sem lint | 0 problemas, bloqueando na CI (era 293 na linha de base da Fase 0) |
| CI | só compilava | testes Rust + Playwright em Windows/macOS/Linux, cobertura, clippy, fmt, lint |
| Bugs com teste de regressão | — | R-001…R-043 e A1–A8 em `regressoes.md` |

Ainda em aberto (só em máquina real, checklist 7.3 e beta 7.4): pendrive exFAT removido no meio
de uma movimentação, lixeira em pendrive no Windows (R-024), reprodução em WebKit (A7), app
fechado à força durante um lote, console piscando no Windows.
