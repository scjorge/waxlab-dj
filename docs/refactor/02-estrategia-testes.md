# 02 — Estratégia de testes

Objetivo: que "seguro e confiável" seja uma afirmação **provada a cada commit**, nos três
sistemas, e não uma impressão de revisão.

## Pirâmide

| Nível | O que testa | Ferramenta | Onde |
|---|---|---|---|
| Unitário | Regras puras: templates, loudness, energia, parsers, registro de formatos | `cargo test` | `#[cfg(test)]` no próprio módulo |
| Contrato de porta | A mesma bateria roda contra `RealFs` (diretório temporário) e `FaultFs` | `cargo test` | `waxlab-fs/tests/contract.rs` |
| Injeção de falha | Disco cheio, permissão negada, arquivo em uso, falha no N-ésimo passo | `FaultFs` | `waxlab-fs/tests/faults.rs`, testes dos casos de uso |
| Propriedades | Invariantes sobre milhares de entradas geradas | `proptest` | `waxlab-fs`, `waxlab-renamer` |
| Regressão | Cada bug já encontrado | `cargo test` | junto do módulo; índice em [regressoes.md](regressoes.md) |
| Fixtures de áudio | Ida e volta de tags e decodificação por formato | ffmpeg gera os arquivos no teste | `tests/fixtures` gerado em temp |
| Integração de protocolo | Backend real com `HOME` temporário: envia ações, confere eventos | harness Rust (tokio + tungstenite) | `crates/waxlab-ui/tests/protocol_*.rs` |
| Frontend unitário | scripts/stores/composables | `vitest` | `client/src/**/*.spec.ts` |
| Ponta a ponta (smoke) | Fluxos críticos na interface | Playwright | `client/e2e/` |
| Manual em máquina real | Checklist curto por SO | humano | [fases/fase-7-validacao.md](fases/fase-7-validacao.md) |

## Injeção de falha — como funciona

`FaultFs` envolve o `RealFs` e recebe um roteiro de falhas:

```rust
let fs = FaultFs::new(RealFs::new())
    .fail_on(Op::Rename, Nth(2), FsError::NoSpace)   // 2º rename falha com disco cheio
    .fail_on(Op::Write, After(4096), FsError::Io);    // escrita falha após 4 KiB
```

Para cada operação segura, um teste percorre **todos os pontos de falha possíveis**
(`for n in 1..=passos`) e confere a invariante:

> Depois da falha: o original está intacto **ou** o resultado está completo; nenhum arquivo com o
> nome final está truncado; nenhum temporário fica para trás (ou é reconhecível e limpável).

"Queda de energia" é simulada interrompendo a operação no passo N (sem rodar o código de limpeza)
e verificando o estado do diretório.

## Propriedades (exemplos)

- Mover/copiar qualquer sequência de arquivos e pastas preserva o multiconjunto de conteúdos
  (nada some, nada duplica sem pedido).
- Nenhum template do renamer, com quaisquer tags (incluindo controle, emoji, nomes reservados do
  Windows), gera nome inválido em Windows, macOS ou Linux.
- `same_file(a, b)` é reflexivo e simétrico, e verdadeiro para grafias diferentes do mesmo arquivo
  em discos sem distinção de maiúsculas.

## Regressão

Regra: **bug encontrado → teste que falha → correção → teste passa**. Todo teste de regressão
leva um comentário com o ID de [regressoes.md](regressoes.md) (`// R-007`).

## Isolamento (obrigatório)

- Nenhum teste toca o banco/configuração real do usuário: usar `HOME` temporário
  (`tempfile::TempDir`) e variáveis de ambiente do app apontando para ele.
- Nenhum teste lê ou escreve em drives externos.
- Arquivos de áudio são gerados pelo ffmpeg dentro do diretório temporário do teste.
- Testes que dependem do ffmpeg pulam com aviso explícito se ele não existir — **no CI ele é
  instalado**, então lá nunca pulam.

## CI (matriz)

Arquivo: `.github/workflows/ci.yml` (separado do `build.yml` de release).

| Job | Windows | macOS | Linux |
|---|---|---|---|
| `cargo fmt --check` | | | ✔ |
| `cargo clippy --all-targets -- -D warnings` | ✔ | ✔ | ✔ |
| `cargo test --workspace` (com ffmpeg instalado) | ✔ | ✔ | ✔ |
| Testes de protocolo | ✔ | ✔ | ✔ |
| `vue-tsc --noEmit` + `eslint` + `vitest` | | | ✔ |
| Playwright smoke | | | ✔ |
| Cobertura (`cargo-llvm-cov`) | | | ✔ |

Instalação do ffmpeg no CI: `choco install ffmpeg` (Windows), `brew install ffmpeg` (macOS),
`apt-get install ffmpeg` (Linux).

## Metas de cobertura (linhas)

| Crate | Meta |
|---|---|
| `waxlab-fs` | ≥ 90% |
| `waxlab-media` | ≥ 80% |
| `waxlab-app` (casos de uso que mexem em arquivos) | ≥ 80% |
| `waxlab-tag`, `waxlab-renamer`, `waxlab-loudness` | ≥ 70% |
| Demais | sem meta; não pode cair |

## Verificação local antes de concluir uma tarefa

```bash
cargo fmt --all
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo clippy --workspace --all-targets --offline
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo test --workspace --release --offline
cd client && npx vue-tsc --noEmit -p . && npx vite build
```

Linux e Windows localmente (Docker, mesmo builder do `scripts/build.sh`): ver
[fases/fase-0-rede-seguranca.md](fases/fase-0-rede-seguranca.md), tarefa 0.5.
