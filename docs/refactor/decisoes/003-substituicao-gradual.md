# ADR 003 — Substituição gradual (*strangler*), sem reescrita

- **Data:** 2026-12-04
- **Status:** aceita
- **Fase:** todas

## Contexto

O app tem ~48 mil linhas de Rust e ~30 mil de frontend, em uso. Uma reescrita pararia entregas
por meses e reintroduziria bugs já corrigidos (ver [regressoes.md](../regressoes.md)).

## Decisão

Cada camada nova nasce ao lado da antiga; os chamadores migram um por vez, cada migração em commit
próprio e reversível, protegida por testes de caracterização (Fase 0.8). A implementação antiga é
removida quando fica sem chamadores. O app permanece funcional e publicável ao fim de cada tarefa.

## Alternativas consideradas

- **Reescrita completa** — risco e custo altos, sem entrega intermediária.
- **Branch longa de refatoração** — conflitos constantes com features e revisão impraticável.

## Consequências

- Período de convivência entre código antigo e novo (reexports temporários, delegações).
- Progresso mensurável por tarefa no painel do [README](../README.md).
- Novas features podem voltar após as Fases 0–2, já sobre as camadas novas.
