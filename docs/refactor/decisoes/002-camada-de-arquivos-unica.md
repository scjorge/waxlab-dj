# ADR 002 — Camada única de operações de arquivo (`waxlab-fs`)

- **Data:** 2026-12-04
- **Status:** aceita
- **Fase:** 1

## Contexto

Existem 15 implementações diferentes de gravar/copiar/mover "com segurança", com garantias
diferentes. O bug de `fsync` no Windows (R-001) estava copiado em 6 delas. O Explorer não usa
nenhuma e pode perder dados (A1–A3). A premissa do produto é nunca perder arquivos do usuário.

## Decisão

Toda alteração de disco passa por `waxlab-fs`, que oferece um conjunto pequeno de operações
seguras (`write_atomic`, `rewrite_in_place`, `copy`, `move_`, `trash`, `delete_permanently`) com
invariantes documentadas e testadas por injeção de falhas (`FaultFs`) nos três SOs. O `clippy`
(`disallowed-methods`) proíbe as funções de `std::fs` que alteram disco fora desse crate.

## Alternativas consideradas

- **Corrigir cada implementação no lugar** — a duplicação continua e bugs voltam em cópias novas.
- **Biblioteca externa de operações atômicas** — nenhuma cobre clone APFS, exFAT/AppleDouble,
  renomear só caixa, identidade de arquivo no Windows e mover entre volumes com as nossas
  garantias; pode ser usada internamente onde servir.

## Consequências

- Um só lugar para auditar, otimizar e testar.
- Mudança de comportamento intencional no Explorer: pastas passam a ser mescladas.
- Exige disciplina de migração (Fase 1.C) e exceções documentadas (`// fs-exempt: motivo`).
