# ADR 001 — Arquitetura em camadas (hexagonal)

- **Data:** 2026-12-04
- **Status:** aceita
- **Fase:** todas

## Contexto

A regra de negócio está espalhada entre o handler do websocket (`handle_message`, ~3.800 linhas) e
o crate `waxlab-ui` (37% do Rust). Disco, ffmpeg, banco e rede são chamados diretamente, o que
impede testar falhas e faz cada feature reimplementar as mesmas operações críticas
(ver [00-diagnostico.md](../00-diagnostico.md)).

## Decisão

Adotar camadas com dependências apontando para dentro: Interface → Aplicação → Domínio, com Portas
(traits) implementadas por Adaptadores. Novos crates: `waxlab-fs`, `waxlab-media`, `waxlab-app`.
`waxlab-ui` fica restrito a servidor, handlers finos e streaming HTTP.

## Alternativas consideradas

- **Manter a estrutura e só limpar duplicações** — não resolve a impossibilidade de testar falhas
  nem impede a duplicação de voltar.
- **Reescrever do zero** — risco alto, meses sem entrega; ver ADR 003.
- **Microserviços/processos separados** — complexidade desnecessária para um app desktop.

## Consequências

- Casos de uso testáveis com dublês (`FaultFs`, `FakeTranscoder`, `EventSink` de teste).
- CLI e GUI compartilham a lógica.
- Custo: mais crates e traits; disciplina garantida por `clippy` e revisão.
