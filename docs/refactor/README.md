# Refatoração de arquitetura — WaxLab DJ

> **Premissa do app:** nunca perder, corromper ou sobrescrever indevidamente um arquivo do usuário,
> em Windows, macOS e Linux. Este guia existe para que essa premissa seja **provada por testes e
> garantida pela arquitetura**, e não dependa de revisões manuais.

Este é o guia vivo da refatoração. Toda sessão de trabalho (humana ou de IA) começa lendo este
arquivo, segue a fase em andamento e, ao terminar uma tarefa, marca o checklist da fase e atualiza
o painel abaixo **no mesmo commit** da mudança.

## Painel de status

Legenda: ⬜ não iniciada · 🔄 em andamento · ✅ concluída · ⏸️ pausada

| Fase | Nome | Tamanho | Status | Progresso | Concluída em (commit) |
|---|---|---|---|---|---|
| 0 | [Rede de segurança](fases/fase-0-rede-seguranca.md) | P | ✅ | 9/9 tarefas · CI verde nos 3 SOs | 2026-12-04 (`dede8d2`) |
| 1 | [Camada de arquivos `waxlab-fs`](fases/fase-1-waxlab-fs.md) | G | ✅ | 21/21 tarefas · 3 SOs + cobertura ≥ 90% (teste com pendrive no 7.3) | 2026-12-04 (`bee160b`) |
| 2 | [Mídia `waxlab-media`](fases/fase-2-waxlab-media.md) | M | ✅ | 7/7 tarefas · A8 corrigido (casos de uso com `FakeTranscoder` na Fase 3) | 2026-12-04 (`72b25a6`) |
| 3 | [Casos de uso e handlers](fases/fase-3-casos-de-uso.md) | G | ✅ | 22/22 tarefas · CI verde nos 3 SOs · cobertura `waxlab-app` 84,6% | 2026-12-05 (`d762a89`) |
| 4 | [Contrato tipado front ↔ back](fases/fase-4-contrato-tipado.md) | M | ✅ | 6/6 tarefas · CI verde nos 3 SOs (contrato + amostras gravadas) | 2026-12-05 (`ecf2eb6`) |
| 5 | [Erros e concorrência](fases/fase-5-erros-concorrencia.md) | M | ✅ | 7/7 tarefas · CI verde nos 3 SOs (locks, `unwrap`, rede e processos bloqueados pelo clippy) | 2026-12-05 (`82d8f94`) |
| 6 | [Frontend](fases/fase-6-frontend.md) | G | 🔄 | 8/8 tarefas · falta CI verde nos 3 SOs (vitest + Playwright, critério de pronto) | — |
| 7 | [Validação real](fases/fase-7-validacao.md) | P | 🔄 | 3/5 tarefas (7.1, 7.2, 7.5) · 7.3 checklist manual e 7.4 beta ficam com o usuário | — |

**Fase atual:** 7 — Validação real (Fases 0–5 concluídas; Fase 6 com 8/8 tarefas, aguardando CI verde)
**Novas features:** liberadas após as Fases 0–2, sempre construídas sobre as camadas novas.

## Como usar este guia

1. Leia [00-diagnostico.md](00-diagnostico.md) (a foto do "antes") e
   [01-arquitetura-alvo.md](01-arquitetura-alvo.md) (para onde vamos).
2. Abra o arquivo da fase atual em [`fases/`](fases/). Cada fase tem: objetivo, escopo, tarefas em
   checklist, critérios de pronto, riscos/rollback e notas de execução.
3. Trabalhe uma tarefa por vez. Ao concluir:
   - marque `- [x]` na tarefa;
   - anote em **Notas de execução** o que foi feito, decisões e surpresas;
   - atualize o **Progresso** no painel acima (tarefas concluídas / total);
   - se tomou uma decisão de arquitetura, registre um ADR em [`decisoes/`](decisoes/);
   - se encontrou um bug, registre em [regressoes.md](regressoes.md) junto com o teste que o cobre.
4. Uma fase só vira ✅ quando **todos** os critérios de pronto dela estiverem conferidos.

## Regras permanentes (valem desde já)

1. **Bug encontrado → teste de regressão primeiro**, depois a correção. Registrar em
   [regressoes.md](regressoes.md).
2. **Nenhuma operação de arquivo fora de `waxlab-fs`** (após a Fase 1; o `clippy` passa a bloquear).
3. **Nenhuma chamada ao ffmpeg ou decisão de formato fora de `waxlab-media`** (após a Fase 2).
4. **Toda mudança passa nos testes de Windows, macOS e Linux** (após a Fase 0).
5. **Feature nova entra como caso de uso** na camada de aplicação, nunca direto no handler.
6. Arquivos > ~800 linhas ou funções > ~80 linhas são sinalizados em revisão.
7. **Testes nunca tocam o banco/configuração real do usuário nem drives externos**: usar `HOME`
   isolado e arquivos gerados em diretório temporário.
8. Refatorar sem mudar comportamento visível, salvo quando a fase disser explicitamente
   (correções de bug documentadas).

## Mapa dos documentos

| Documento | Conteúdo |
|---|---|
| [00-diagnostico.md](00-diagnostico.md) | Estado atual com números, problemas e evidências |
| [01-arquitetura-alvo.md](01-arquitetura-alvo.md) | Camadas, portas, crates, regras de dependência |
| [02-estrategia-testes.md](02-estrategia-testes.md) | Pirâmide de testes, injeção de falha, CI |
| [fases/](fases/) | Uma página por fase, com checklist |
| [decisoes/](decisoes/) | ADRs: registros curtos de decisões de arquitetura |
| [regressoes.md](regressoes.md) | Cada bug encontrado → teste que impede a volta |

## Estratégia geral

Substituição gradual (padrão *strangler*), **nunca reescrita do zero**: a camada nova nasce ao lado
da antiga, os chamadores migram um a um, e a implementação antiga é apagada quando ficar sem uso.
O app funciona e é publicável ao fim de cada tarefa. Ver
[decisoes/003-substituicao-gradual.md](decisoes/003-substituicao-gradual.md).
