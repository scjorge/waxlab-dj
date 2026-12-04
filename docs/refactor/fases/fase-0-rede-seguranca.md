# Fase 0 — Rede de segurança

**Status:** ✅ · **Tamanho:** P · **Depende de:** —

## Objetivo

Antes de mexer na arquitetura, garantir que qualquer quebra seja detectada automaticamente nos três
sistemas. Sem isso, refatorar é andar no escuro.

## Escopo

- Entra: CI com testes em Windows/macOS/Linux, ferramentas de qualidade, harness de testes de
  protocolo, fixtures de áudio, consolidação do trabalho pendente.
- Não entra: mudanças de arquitetura ou de comportamento.

## Tarefas

- [x] **0.1 Consolidar o ponto de partida.** As mudanças de 2026-12-04 (~40 arquivos) entram em
      commits temáticos (fallback ffmpeg no player, robustez multiplataforma, energia v2, etc.).
      Criar a tag `refactor-baseline` para referência.
- [x] **0.2 CI de testes** — `.github/workflows/ci.yml`, matriz `windows-2022`, `macos-latest`,
      `ubuntu-24.04`:
  - instalar ffmpeg (`choco install ffmpeg -y`, `brew install ffmpeg`, `apt-get install -y ffmpeg`);
  - dependências Linux iguais ao `build.yml` (`libasound2-dev`, `libwebkit2gtk-4.1-dev`, …);
  - build do client antes (o frontend é embutido no binário);
  - `cargo test --workspace --release`;
  - cache de `~/.cargo` e `target/`.
- [x] **0.3 Testes ignorados/condicionais visíveis.** Testes que pulam sem ffmpeg passam a imprimir
      `SKIP: ffmpeg ausente`; no CI, uma variável `WL_REQUIRE_FFMPEG=1` transforma o pulo em falha.
- [x] **0.4 Ferramentas de qualidade.**
  - `rustfmt.toml` (padrão do projeto) e um commit só de `cargo fmt --all` (isolado, para não
    poluir revisões).
  - `clippy.toml` + job `cargo clippy --workspace --all-targets` como **aviso** (não bloqueia
    ainda); registrar a contagem inicial de avisos em Notas.
  - `client/`: ESLint (flat config, plugin vue + typescript) e scripts `lint`, `test` no
    `package.json`.
- [x] **0.5 Script local multiplataforma** — `scripts/test-all.sh`: testes no macOS nativo, no
      Linux via Docker e compilação + testes sob Wine para Windows, reaproveitando a imagem
      `waxlabdj-builder:amd64` e os volumes de cache do `scripts/build.sh`. (Comandos validados
      em 2026-12-04; ver Notas.)
- [x] **0.6 Harness de testes de protocolo** — `crates/waxlab-ui/tests/common/mod.rs`:
  - sobe o servidor axum em porta livre com `HOME`/config em `TempDir`;
  - cliente websocket com `send(action)` e `expect(event, timeout)`;
  - primeiro teste: `PlayerLoad` de um `.opus` gerado + `/audio_info` + `/waveform`.
- [x] **0.7 Fixtures de áudio** — módulo `test_support` (crate `waxlab-test-support`, só
      `dev-dependency`) que gera via ffmpeg: seno WAV/FLAC/MP3/M4A/OGG/Opus/AIFF, com e sem tags,
      com capa, extensão maiúscula, nome com acentos/emoji/espaços.
- [x] **0.8 Testes de caracterização** dos fluxos que serão refatorados nas próximas fases
      (comportamento atual congelado): Explorer copiar/mover/apagar/renomear, Converter, Loudness,
      Renamer, salvar tag. Bugs conhecidos (A1–A4) entram como testes `#[ignore = "A1 — Fase 1"]`.
- [x] **0.9 `CLAUDE.md`** na raiz apontando para este guia e para as regras permanentes.

## Critérios de pronto

- [x] Todo push/PR roda testes nos 3 SOs, com ffmpeg, e falha se algo quebrar. *(1ª execução verde: run 47422286020, commit `dede8d2`)*
- [x] `cargo fmt --check` limpo; contagem de avisos do clippy registrada.
- [x] `npm run lint` e `npm run test` existem no client (mesmo que com poucos testes).
- [x] Harness de protocolo com pelo menos 1 teste passando nos 3 SOs.
- [x] Testes de caracterização cobrindo Explorer, Converter, Loudness, Renamer e salvar tag.

## Riscos e rollback

- Runner do macOS no GitHub é mais lento/caro: limitar a `push` na `master` e PRs.
- Testes instáveis (timing): proibido `sleep` fixo; usar espera por condição com timeout.
- Rollback: o workflow é independente do `build.yml`; basta desativá-lo.

## Notas de execução

- 2026-12-04 — 0.1 concluída: o trabalho pendente foi commitado pelo usuário em `39385c3` ("verify things", 43 arquivos) na branch `refact`; tag `refactor-baseline` aponta para ele. A divisão em commits temáticos não foi feita (o commit já existia).
- 2026-12-04 — 0.2 concluída: `.github/workflows/ci.yml` com 3 jobs: testes Rust em ubuntu-24.04/macos-14/windows-2022 (ffmpeg via apt/brew/choco, client buildado antes), checagens do client (vue-tsc, lint, vitest) e qualidade Rust (fmt bloqueante, clippy como relatório). Os 7 testes de `waxlab-platforms` acessavam sites ao vivo (Beatsource/Beatport/Bandcamp/iTunes/MusicBrainz; 166 s, instáveis) e passaram a `#[ignore = "live network"]` (rodar com `--ignored`). `cargo test --workspace` verde no macOS. **Ainda não executado no GitHub** (depende de push).
- 2026-12-04 — 0.3 concluída: `waxlab_shared::sys::ffmpeg_for_test(nome)` imprime `SKIP` quando falta ffmpeg e entra em pânico com `WL_REQUIRE_FFMPEG=1` (definido no CI). Aplicado em loudness, player, converter e `waxlab-tag/tests/safe_rewrite.rs` (que antes só procurava caminhos Unix e pularia em silêncio no Windows).
- 2026-12-04 — 0.4 concluída:
  - `rustfmt` e `clippy` instalados no toolchain local (`rustup component add`). `rustfmt.toml` com
    `max_width = 120` (menor churn: 1.765 trechos contra 2.112 no padrão de 100). Formatação aplicada
    em commit isolado (`4d4688b`, 85 arquivos, sem mudança de código), listado em
    `.git-blame-ignore-revs` (`git config blame.ignoreRevsFile .git-blame-ignore-revs`).
  - **Linha de base do clippy: 376 avisos** (`--cap-lints warn`). Por crate: platforms 118, ui 81,
    autotag 49, tag 45, tagger 27, transfer 15, renamer 11, dj-cli 8, loudness 7, stream 6, shared 3,
    player 3, playlist 2, dj 1. Inclui **6 de nível deny** em `waxlab-tagger/src/custom.rs:14–22`
    (funções públicas que derreferenciam ponteiro bruto sem `unsafe`; FFI de plataformas
    customizadas) — corrigir na Fase 5. No CI o clippy roda como relatório.
  - Client: ESLint 9 (flat config, `typescript-eslint`, `eslint-plugin-vue`), Vitest 3 + happy-dom;
    scripts `lint`, `test`, `typecheck`. **Linha de base do ESLint: 293 problemas (216 erros, 77
    avisos)** — principais: `no-unused-vars` 76, `no-empty` 62, `prefer-const` 59,
    `no-irregular-whitespace` 55, `ban-ts-comment` 13, `vue/require-v-for-key` 6. No CI, lint só avisa.
  - Primeiro teste de frontend: `src/scripts/camelot.spec.ts` (6 testes). Ele revelou que
    `semitonesBetweenCamelot` documentava o intervalo como -6..+5, mas retorna -5..+6 (trítono = +6);
    comentário corrigido.
- 2026-12-04 — 0.5 concluída: `scripts/test-all.sh [mac|linux|windows|all] [-p crate] [--skip-ui]`.
  Validado: **mac OK, linux OK, windows OK**. Ajustes que a validação exigiu:
  - os executáveis de teste do Windows ficam em subpastas e não achavam `DirectML.dll` (saída 53):
    o script copia as DLLs de runtime para junto deles;
  - sob emulação x86 no Apple Silicon (Docker + Rosetta + Wine), 2 testes derrubam o emulador
    ("rosetta error: invalid gdt selector"): `test_ipc_worker_end_to_end` e
    `missing_file_is_an_error_not_a_crash`. São pulados **só** nesse caso, com aviso; rodam no CI
    Windows real. Alternativa local: desligar "Use Rosetta" no Docker Desktop (usa QEMU).
  - Wine revelou R-015: renomear só a caixa no Explorer era no-op em alguns FS (corrigido).
- 2026-12-04 — 0.6 concluída: `waxlab_ui::build_router()` extraído de `start_async_runtime` (sem
  mudança de comportamento). Nova variável `WAXLAB_DATA_DIR` em `Settings::get_folder()` — necessária
  porque no Windows a pasta de dados não segue `HOME`. Harness em `crates/waxlab-ui/tests/common/mod.rs`
  (`TestServer` em porta livre, `WsClient::send/next/expect`). Primeiros testes em
  `tests/protocol_audio.rs`: `/audio_info`, `/audio`, `/waveform`, `/peaks` com `.opus`; arquivo
  inexistente → 404 sem derrubar o servidor; `waveform` por websocket; e
  `app_data_is_isolated_from_the_user` (prova que a pasta de dados é a temporária). O player abre o
  dispositivo de áudio só quando toca, então os testes rodam em CI sem placa de som.
- 2026-12-04 — 0.7 concluída: crate `waxlab-test-support` (só dev-dependency): `TestDir`, `Fixture`
  (WAV/AIFF/FLAC/MP3/M4A/OGG/Opus, tags, nomes Unicode e extensão maiúscula) gerados via ffmpeg.
  Achado: **o ffmpeg do Homebrew não tem `libvorbis`** → o preset "ogg" do Converter falha nessas
  instalações (A8, registrado em `regressoes.md`, tratado na Fase 2). A fixture cai para o encoder
  `vorbis` nativo.
- 2026-12-04 — 0.8 concluída:
  - `crates/waxlab-ui/tests/explorer_characterization.rs`: 15 testes do comportamento atual do
    Explorer (copiar, conflitos com "(copy)", sobrescrever, pasta recursiva, pasta dentro de si,
    mover, apagar permanente, renomear com validação e só a caixa, criar pasta, duplicar). Lixeira
    não é testada (moveria arquivos para a lixeira real do usuário) — fica para o `FaultFs`.
  - Bugs como testes do comportamento correto, `#[ignore]`: A1, A2, A4 (cópia e movimentação).
    **Rodados com `--ignored`, os 4 falham hoje no macOS**: copiar um arquivo sobre si mesmo por
    outra grafia o deixa com 0 bytes; mover nas mesmas condições o apaga; mover pasta com
    sobrescrever apaga arquivos que só existiam no destino; symlinks somem na cópia.
    A3 (cópia truncada após queda) depende do `FaultFs` (Fase 1.4).
  - Renamer: `copy_mode_keeps_source_and_respects_overwrite` e `stop_before_start_renames_nothing`.
  - Já cobertos antes: salvar tag em 6 formatos (`waxlab-tag/tests/safe_rewrite.rs`), Converter (3),
    Loudness (10).
- 2026-12-04 — 0.9 concluída: `CLAUDE.md` criado na raiz junto com este guia.

Comandos Docker validados em 2026-12-04 (Linux tests + Windows build/tests sob Wine):

```bash
# Linux x86_64 (testes reais com ffmpeg)
docker run --rm --platform linux/amd64 -v "$PWD":/src \
  -v onetagger-cargo-registry:/usr/local/cargo/registry -v onetagger-cargo-git:/usr/local/cargo/git \
  waxlabdj-builder:amd64 bash -c 'apt-get update -qq && apt-get install -y -qq ffmpeg >/dev/null;
  CARGO_TARGET_DIR=/src/target/docker-linux cargo test --release -p <crates>'

# Windows: compilar testes com cargo-xwin e rodar sob Wine
#   CARGO_TARGET_DIR=/src/target/docker-windows CL="-D_WIN32_WINNT=0x0A00" \
#   cargo xwin test --no-run --release --target x86_64-pc-windows-msvc -p <crates>
#   apt-get install -y wine64; WINEDEBUG=-all /usr/lib/wine/wine64 <exe> --test-threads=1
#   (os .exe ficam em target/docker-windows/x86_64-pc-windows-msvc/release/build/<crate>/*/out/)
```

Observação: sob Wine o ffmpeg do Windows não está presente, então testes de ffmpeg pulam lá.

- 2026-12-04 — **Fase 0 concluída.** Primeira execução do CI no GitHub (run 47422286020, commit
  `dede8d2`): testes verdes em `ubuntu-24.04`, `macos-latest` e `windows-2022`; client verde.
  Ajustes de ambiente: `macos-14` não é mais aceito pelo GitHub (trocado por `macos-latest`); um
  runner Ubuntu subiu sem o repositório do Ubuntu no apt (só o da Microsoft) e o passo de
  dependências passou a recriá-lo quando falta.
