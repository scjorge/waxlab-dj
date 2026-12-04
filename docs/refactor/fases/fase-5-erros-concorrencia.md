# Fase 5 — Erros e concorrência

**Status:** ⬜ · **Tamanho:** M · **Depende de:** Fase 3 (pode começar nos crates já migrados)

## Objetivo

O app não cai, não trava e explica o que deu errado. Linha de base: 566 `unwrap`/`expect` fora de
testes e 51 `.lock().unwrap()`.

## Escopo

- Entra: erros tipados por crate, remoção de `unwrap` em produção, locks resistentes a pânico,
  logging padronizado, mensagens ao usuário.
- Não entra: novas features.

## Tarefas

- [ ] **5.1 Erros por crate** com `thiserror` (`FsError`, `MediaError`, `TagError`, `AppError`…);
      `anyhow` só na borda (handlers/CLI).
- [ ] **5.2 Mensagens ao usuário**: cada erro de domínio mapeia para uma chave i18n
      (`errors.fs.noSpace`, …) com dados (caminho, espaço necessário).
- [ ] **5.3 Remover `unwrap`/`expect`** de produção, crate por crate, começando por `waxlab-fs`,
      `waxlab-media`, `waxlab-app`, `waxlab-tag`, `waxlab-transfer`; ativar
      `#![deny(clippy::unwrap_used, clippy::expect_used)]` em cada crate concluído.
- [ ] **5.4 Locks**: trocar `.lock().unwrap()` por `parking_lot` (sem envenenamento) ou
      `unwrap_or_else(PoisonError::into_inner)`; nenhum lock segurado através de `.await`
      (lint `clippy::await_holding_lock`).
- [ ] **5.5 Pânicos isolados**: tarefas de background com `catch_unwind`/`JoinError` tratado →
      evento de erro ao usuário em vez de feature morta em silêncio.
- [ ] **5.6 Logging**: níveis consistentes, contexto (job id, arquivo), sem caminhos completos em
      níveis acima de `debug` quando houver dado pessoal; rotação de log.
- [ ] **5.7 Timeouts e cancelamento** em toda chamada de rede/processo externo.

## Critérios de pronto

- [ ] Zero `unwrap`/`expect` fora de testes nos crates críticos (lint bloqueando).
- [ ] Nenhum `.lock().unwrap()` no workspace.
- [ ] Teste: pânico proposital dentro de um job vira evento de erro e o app segue funcionando.
- [ ] Toda mensagem de erro exibida ao usuário tem tradução.

## Riscos e rollback

- Volume grande de mudanças mecânicas: fazer por crate, com testes verdes a cada commit.

## Notas de execução

—
