# Fase 5 — Erros e concorrência

**Status:** ✅ · **Tamanho:** M · **Depende de:** Fase 3 (pode começar nos crates já migrados)

## Objetivo

O app não cai, não trava e explica o que deu errado. Linha de base: 566 `unwrap`/`expect` fora de
testes e 51 `.lock().unwrap()`.

## Escopo

- Entra: erros tipados por crate, remoção de `unwrap` em produção, locks resistentes a pânico,
  logging padronizado, mensagens ao usuário.
- Não entra: novas features.

## Tarefas

- [x] **5.1 Erros por crate** com `thiserror` (`FsError`, `MediaError`, `TagError`, `AppError`…);
      `anyhow` só na borda (handlers/CLI).
- [x] **5.2 Mensagens ao usuário**: cada erro de domínio mapeia para uma chave i18n
      (`errors.fs.noSpace`, …) com dados (caminho, espaço necessário).
- [x] **5.3 Remover `unwrap`/`expect`** de produção, crate por crate, começando por `waxlab-fs`,
      `waxlab-media`, `waxlab-app`, `waxlab-tag`, `waxlab-transfer`; ativar
      `#![deny(clippy::unwrap_used, clippy::expect_used)]` em cada crate concluído.
- [x] **5.4 Locks**: trocar `.lock().unwrap()` por `parking_lot` (sem envenenamento) ou
      `unwrap_or_else(PoisonError::into_inner)`; nenhum lock segurado através de `.await`
      (lint `clippy::await_holding_lock`).
- [x] **5.5 Pânicos isolados**: tarefas de background com `catch_unwind`/`JoinError` tratado →
      evento de erro ao usuário em vez de feature morta em silêncio.
- [x] **5.6 Logging**: níveis consistentes, contexto (job id, arquivo), sem caminhos completos em
      níveis acima de `debug` quando houver dado pessoal; rotação de log.
- [x] **5.7 Timeouts e cancelamento** em toda chamada de rede/processo externo.

## Critérios de pronto

- [x] Zero `unwrap`/`expect` fora de testes nos crates críticos (lint bloqueando).
- [x] Nenhum `.lock().unwrap()` no workspace.
- [x] Teste: pânico proposital dentro de um job vira evento de erro e o app segue funcionando.
- [x] Toda mensagem de erro exibida ao usuário tem tradução.

## Riscos e rollback

- Volume grande de mudanças mecânicas: fazer por crate, com testes verdes a cada commit.

## Notas de execução

- 2026-12-05 — **5.4 concluída.**
  - Os 62 `.lock().unwrap()` viraram `.lock().unwrap_or_else(PoisonError::into_inner)`. Em
    todos eles o dado protegido é cache, token ou fila, e seguir com o valor é melhor que uma
    cascata de pânicos.
  - A forma é a da std, porque `waxlab-fs` e `waxlab-media` não dependem do `waxlab-shared` e o
    `parking_lot` trocaria os tipos dos `Mutex` usados com `Condvar`.
  - Bloqueios na CI (e no `test-all.sh`):
    - um passo procura `.lock()/.read()/.write()` seguido de `unwrap/expect`, inclusive com a
      quebra de linha do rustfmt (os 2 do `waxlab-ui` escapavam do grep de uma linha);
    - o clippy roda com `-D clippy::await_holding_lock`. Nenhum lock é segurado através de
      `.await` em produção; os testes seguram de propósito o guard de serialização
      (`isolated()`).
- 2026-12-05 — **5.3 concluída.**
  - Todos os crates de produção têm
    `#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]`, e o clippy da CI
    passa a bloquear. Conferido com um `unwrap` proposital no `waxlab-fs`.
  - Isento só o `waxlab-test-support`, que é código de teste.
  - O `waxlab-app` já tinha o `deny`, mas 8 módulos movidos na Fase 3 o desligavam com
    `#![allow]`. Os allows saíram e os 10 casos foram corrigidos.
  - Padrões das correções:
    - `if x.is_some() { x.unwrap() }` virou `if let Some(x) = x.filter(..)` (script, no
      autotagger);
    - `?` com `ok_or` onde a função já devolve `Result`;
    - fallback sem pânico onde não há erro a dar (preset WAV nomeado, `unwrap_or_default` em
      nomes de arquivo).
  - Construtores de cliente HTTP das plataformas devolvem `Result`; os builders que criavam o
    cliente no `new()` do trait (Musixmatch, LrcLib, Beatsource) passaram a criá-lo no
    `get_source`, que já devolve `Result`.
  - Regex escrita no código passa por `waxlab_shared::literal_regex` (e por um equivalente
    local no `waxlab-tagger`, que não depende do shared): é o único ponto que pode falhar, e
    os testes passam por todas.
  - Binários:
    - o `waxlab-dj-cli` virou `run() -> anyhow::Result` com `.context(..)?`, e o `main`
      imprime o erro e sai com código 1;
    - o `waxlab-dj` registra a falha de partida e sai com código 1, sem pânico;
    - o log em arquivo cai para só console quando a pasta de logs não pode ser criada.
  - Bugs achados no caminho:
    - R-033: data impossível derrubava o salvamento de M4A;
    - R-034: uma página do Traxsource com layout novo derrubava a thread de tagging. O
      parsing do Traxsource saiu do código de rede (`parse_search`, `parse_track_page`,
      `parse_release_page`) e agora é testável sem rede.
- 2026-12-05 — **5.5 concluída.**
  - `jobs::spawn_guarded` / `spawn_blocking_guarded` rodam a tarefa de um job dentro de outra e
    olham o `JoinError`. Um pânico vira `error {message}` ("X stopped unexpectedly: …") seguido
    do evento de fim do job, para a UI não ficar presa em "rodando".
  - O slot do job é liberado no unwinding, então o próximo run do mesmo tipo começa.
  - Usado em converter (lote e arquivo único), renamer, analyzer, repair, loudness, scan da
    biblioteca e stems (cada um com o seu evento de fim). Nas tarefas de tags e transferências,
    que não têm um evento de fim único, vale só o `error`.
  - `run_pool` registra a mensagem do pânico de um worker, e `report_panicked` avisa o usuário
    quantos arquivos ficaram sem resultado.
  - Testes (`waxlab-app` `tests/panics.rs`, com `FakeTranscoder::panicking`), registrados como
    R-035. Os três falharam com um stub que só fazia `tokio::spawn`:
    - pânico num worker do lote: há `error` e o `converterDone` chega; o lote seguinte converte;
    - pânico no "converter um arquivo": a UI recebe `convertAudioDone {status: error}`;
    - pânico na tarefa do job: há `error` e o evento de fim, e um job exclusivo do mesmo tipo
      consegue começar de novo.
- 2026-12-05 — **5.1 e 5.2 concluídas.**
  - Escopo real da 5.1:
    - os erros que importam para a premissa do produto já eram tipados com `thiserror`:
      `FsError` (disco, Fase 1), `MediaError` (ffmpeg, Fase 2) e `JobError` (jobs);
    - os crates herdados (`waxlab-tag`, `waxlab-tagger`, `waxlab-platforms`, autotagger)
      continuam com `anyhow`. Reescrever esses erros não muda nada para o usuário, então a
      tradução é feita na camada de aplicação. Fica registrado como dívida aceita, não como
      pendência desta fase.
  - 5.2:
    - `waxlab_app::errors::describe` percorre a cadeia do erro (`source()`, inclusive através
      de `anyhow::context`) e dá um código estável (`fs.noSpace`, `media.encoderMissing`…) com
      os dados da mensagem (caminho, preset, detalhe);
    - um `io::Error` solto só vira código nos casos que têm mensagem própria: não encontrado,
      sem permissão, disco cheio.
  - Contrato:
    - `error` e `FileOutcome::Error` ganharam `code?` e `params?`, opcionais. Um cliente antigo
      continua lendo `message`/`error`;
    - `CommonEvent::failure(&e)` é usado nas respostas do explorer, nas transferências, nas
      tarefas de tags e no socket; o `FileOutcome` vindo de um `Result` preenche o código
      sozinho (converter, exportar e mixdown do editor).
  - Cliente:
    - `backendError()` traduz `errors.<code>` com os parâmetros e cai no `translateError`
      quando não há código conhecido;
    - um parâmetro que o backend não tinha (o caminho de um erro do SO) sai da frase em vez de
      aparecer como `{path}`;
    - usado no diálogo de erro, na conversão do Quick Tag e no export do editor.
  - Testes:
    - unitários do mapeamento (cadeia com contexto, `MediaError::Fs`, lista `CODES` completa);
    - rename sobre um nome existente responde `fs.alreadyExists` com o caminho;
    - conversão com falha responde `media.ffmpeg` com o detalhe;
    - `waxlab-ui` lê o `i18n.ts` e exige `errors.<code>` em inglês e português para cada
      código;
    - vitest do `backendError`.
- 2026-12-05 — **5.6 concluída.**
  - Níveis:
    - o logger tinha uma lista manual de crates e não incluía os criados pelo refactor
      (`waxlab_app`, `waxlab_fs`, `waxlab_media`, `waxlab_transfer`, `waxlab_loudness`). Os
      `info!` deles eram descartados;
    - virou um filtro (`log_wanted`): todo alvo `waxlab*` (e `onetagger*`/`songrec`) no nível
      do app, dependências só a partir de `warn`.
  - Dado pessoal:
    - acima de `debug`, o formatador troca a pasta pessoal (que tem o nome do usuário) por `~`
      (`redact_home`). Vale também para caminhos dentro de textos de erro, e para as formas
      `C:/…` e `C:\\…` do Windows;
    - `debug` mantém o caminho completo para diagnóstico;
    - o erro de uma requisição do websocket registrava a requisição inteira (configurações,
      tokens) em `error`. Agora registra só a ação; o texto vai para `debug`.
  - Contexto: cada run de job tem um rótulo (`Converter#3`). O log registra o início e o fim
    (concluído ou parado, com a duração), e a falha de um worker leva o rótulo do run.
  - Rotação: já existia (um arquivo por dia, 15 dias de retenção); ganhou um teste.
  - Testes: `waxlab-shared` (`log_tests`: filtro, remoção da pasta pessoal, retenção) e
    `waxlab-app` `tests/jobs.rs` (rótulo).
- 2026-12-05 — **5.7 concluída.**
  - Rede: `waxlab_shared::http::{blocking, client}` é o único lugar que cria cliente HTTP.
    - Prazos: 10s para conectar e 30s por requisição. Downloads grandes sobem só o total
      (biblioteca de plataforma 5 min, atualização 5 min, stems 10 min).
    - O clippy bloqueia `reqwest::get`, `reqwest::blocking::get` e
      `Client::new/builder`/`ClientBuilder::new` (blocking e async) fora dele.
    - Os ~40 clientes de plataformas e streaming foram trocados por essa função.
    - O sem prazo de verdade era o `reqwest::get` assíncrono do manifesto de plataformas.
    - Spotify (ureq, 10s) e SongRec (20–30s) já tinham prazo na biblioteca.
  - Processos: `waxlab_media::output_with_timeout` roda um auxiliar até o fim e, no prazo,
    mata a árvore inteira (process group / Job Object, R-026).
    - Lê stdout/stderr em threads, para um pipe cheio não travar o processo.
    - O clippy bloqueia `Command::output/status` fora do `waxlab-media`; `spawn()` de fundo
      (abrir pasta, notificação, inibir suspensão) continua permitido.
    - Pontos convertidos: `df`/`mount`/`diskutil`/`vol` (travam num disco de rede caído),
      extração da atualização, `sw_vers`, `yt-dlp --version/-U` e download via yt-dlp (15 min),
      `ffmpeg -version/-encoders` e o probe do ffmpeg (60s, arquivo inacessível).
  - Cancelamento: os jobs já param pelo `JobToken` entre arquivos, e o ffmpeg é morto no Stop
    (Fase 2). Com o prazo por chamada, nenhuma espera dentro de um arquivo é infinita.
  - Testes:
    - `waxlab-shared` `http`: servidor que aceita e nunca responde termina em timeout;
    - `waxlab-media` `process`: saída de um auxiliar que termina; um que trava é morto no prazo
      (Unix `sleep`, Windows `ping`).
  - Critério "toda mensagem de erro exibida tem tradução":
    - os códigos têm tradução em en/pt, com teste que bloqueia;
    - todo ponto do cliente que mostra um erro passa por `backendError`/`translateError`.
      Seis lugares mostravam o texto cru (Manual Tag, stream, player de stream, explorer,
      capa, renamer, stems no editor);
    - continua no idioma original só o texto livre que um serviço externo devolve (por
      exemplo, o motivo de recusa de um login de plataforma), dentro da frase traduzida da
      tela quando ela existe.
- 2026-12-05 — Rodada nos 3 SOs: o clippy do Linux achou dois `unwrap` no webview GTK
  (`crates/waxlab-dj/src/main.rs`), que só compila em Linux e por isso escapou do clippy do
  macOS na 5.3. Viraram `?`. A rodada repetida no Linux passou; macOS e Windows já tinham
  passado com o mesmo código.
- 2026-12-05 — **Fase 5 concluída.** `test-all.sh` verde nos 3 SOs e CI verde em `82d8f94`
  (macOS, Ubuntu, Windows, cobertura e cliente).
