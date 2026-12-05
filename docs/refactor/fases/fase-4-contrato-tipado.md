# Fase 4 — Contrato tipado front ↔ back

**Status:** ✅ · **Tamanho:** M · **Depende de:** Fase 3

## Objetivo

Uma mudança no backend que quebre o frontend deve **falhar na compilação**, não no uso. Elimina a
classe de bug do tipo R-014 (`json.track` × `json.status.track`).

## Escopo

- Entra: geração de tipos TypeScript a partir do Rust para ações e eventos; cliente websocket
  tipado; versão de protocolo; testes de contrato.
- Não entra: reescrever componentes (Fase 6).

## Tarefas

- [x] **4.1 Escolher o gerador** (`ts-rs` ou `specta`) e registrar ADR.
- [x] **4.2 Eventos tipados no backend**: substituir `json!({...})` por structs/enum `ServerEvent`
      serializáveis, por feature.
- [x] **4.3 Gerar tipos** em `client/src/generated/protocol.ts` num passo de build
      (`cargo test export_bindings` ou `build.rs`); CI falha se o arquivo gerado estiver desatualizado.
- [x] **4.4 Cliente tipado**: `send<A extends Action>(a)` e `on<E extends ServerEvent['action']>(...)`
      em `client/src/scripts/`, substituindo envios literais (feature por feature).
- [x] **4.5 Versão de protocolo**: `Init` troca `protocolVersion`; incompatibilidade gera aviso
      claro.
- [x] **4.6 Testes de contrato**: para cada ação, o harness de protocolo valida que os eventos
      emitidos desserializam nos tipos gerados (mesmo schema dos dois lados).

## Critérios de pronto

- [x] Nenhum `json!` de evento no backend; nenhum envio literal de ação no frontend.
- [x] Tipos gerados versionados e verificados no CI.
- [x] Mudar o nome de um campo de evento no Rust quebra o `vue-tsc`.

## Riscos e rollback

- Migração feature por feature; o cliente antigo e o tipado convivem até o fim.

## Notas de execução

- 2026-12-05 — **4.1 concluída.** [ADR 006](../decisoes/006-contrato-tipado-ts-rs.md): `ts-rs` 12
  (estável; o `specta` 2 ainda é rc).
  - Infraestrutura:
    - `waxlab_app::events::{to_value, event_value!, CommonEvent}`: um enum de eventos
      `#[serde(tag = "action")]` vira o JSON do sink com `Value::from(evento)`;
    - `CommonEvent::Error` é o `error {message}` de todas as features.
  - Gerador: `waxlab-ui` `handlers::bindings`.
    - Percorre as dependências dos tipos raiz e escreve `client/src/generated/protocol.ts` com as
      uniões `ClientAction` e `ServerEvent`.
    - O teste `bindings_are_up_to_date` falha se o arquivo versionado estiver desatualizado;
      `WL_UPDATE_BINDINGS=1` regrava o arquivo.
  - Piloto: explorer.
    - Eventos `ExplorerEvent`: `explorerList` ok e com falha são variantes com o mesmo nome de
      ação, o que vira uma união no TS; `explorerOpDone` tem `op` tipado.
    - As ações do explorer são `ExplorerAction` (`optional_fields = nullable`: um `Option` que
      o cliente pode omitir vira `campo?: T | null`).
    - Os tipos de job do `waxlab-transfer` ganharam o derive.
    - O JSON enviado não mudou: os testes do explorer passam sem alteração.
- 2026-12-05 — **4.2 concluída** (três commits, por grupos de features).
  - Cada feature de `waxlab-app` tem um enum de eventos (`ConverterEvent`, `LibraryEvent`,
    `StreamEvent`, `TagsEvent`…), raiz da união `ServerEvent`; nenhum `json!` de evento sobrou
    (restam só o documento padrão de projeto do Edit e as sondas das rotas HTTP, que não são eventos).
  - Formas comuns: `events::Status`, `events::FileOutcome` (`{status: "ok", outputPath}` |
    `{status: "error", error}`), `CommonEvent::{error, notify}`; respostas da biblioteca
    `{ok, data?, error?}` via `library::outcome`.
  - Pontos ainda em `JsonValue` (documentados no tipo): `repoManifest` do autotagger, o documento
    do projeto do Edit, o `config` do `configCallback` e as configurações (`settings`).
  - R-032: duas structs `TrackMatch` geravam uma só declaração; o gerador agora acusa nomes
    repetidos (teste) e as do streaming viraram `StreamTrackMatch`/`StreamMatchReason`.
- 2026-12-05 — **4.4 concluída.**
  - `client/src/scripts/protocol.ts`: `Send` (`send('acao', {params})`, parâmetros checados
    contra `ClientAction`), `encodeAction`, `EventOf<'acao'>`, `EventsWithPrefix<'prefixo'>`,
    `hasPrefix` (type guard) e `EventBus`.
  - `onetagger.ts` recebe `ServerEvent`; os ganchos e os handlers dos módulos (explorer, transfers,
    stream, streamplayer, stems, repair, playlists, manualtag…) recebem o evento estreitado;
    os tipos locais que duplicavam os do protocolo viraram aliases dos gerados (stream,
    repair, quicktag, autotagger, loudness, analyzer).
  - Campos de texto com valores fixos ganharam tipo literal no Rust (`PlaylistNode.kind`,
    `RepairFileResult.state`).
  - O `explorerOpDone` não traz mais `deleted` desde que apagar virou job de transferência: a
    leitura morta saiu do cliente (a sincronização dos caminhos salvos ao apagar vem pelo
    `onSyncBatch` dos jobs — não é regressão).
  - R-014 ✅: o Loudness lendo um campo inexistente agora é erro do `vue-tsc`.
  - Ficam com `any` só o barramento interno da UI (`onQuickTagEvent`) e o `fromJson` das
    configurações (JSON livre, Fase 6).
- 2026-12-05 — **4.3 concluída.** O arquivo é gerado pelo teste `bindings_are_up_to_date` (não por
  `build.rs`: gerar no build escreveria no repositório a cada compilação). Na CI, o passo
  "TypeScript contract is up to date" roda esse teste nos 3 SOs (o teste ignora `\r\n`, então o
  checkout do Windows não acusa diferença) e o job `client-checks` roda o `vue-tsc` contra o
  arquivo versionado.
- 2026-12-05 — **4.5 concluída.**
  - A versão é uma impressão digital (FNV-1a de 64 bits) do próprio contrato gerado, e não um
    número mantido à mão: qualquer mudança de mensagem muda a versão, sem depender de lembrar.
  - O `protocol.ts` exporta `PROTOCOL_VERSION`; o `init` traz `protocolVersion`, calculado uma vez
    pelo servidor (`handlers::bindings::protocol_version`); o teste
    `protocol_version_matches_the_generated_constant` garante que os dois são o mesmo valor.
  - Se diferirem (UI em cache, build misturado), o cliente mostra um aviso fixo com
    "Recarregar" (en/pt) e registra no console. Conferido no app real, com `HOME` temporário:
    versões iguais, nenhum aviso.
- 2026-12-05 — **4.6 concluída.**
  - O harness de protocolo (`tests/common`) grava cada evento recebido em
    `$WL_CONTRACT_SAMPLES/<pid>.jsonl`.
  - `scripts/check-contract.mjs` guarda uma amostra por formato (até 8 por ação), escreve cada uma
    como `const eN: ServerEvent = {…}` e roda o `tsc --strict`: campo faltando, tipo errado ou
    campo a mais falham.
  - Hoje: 263 eventos, 76 formatos, 72 ações, sem erros.
  - Controle negativo: um `loudnessProgress {track}` (a forma do R-014) e um
    `explorerOpDone {op: "delete", deleted}` (a forma antiga) foram recusados.
  - Roda na CI após os testes, nos 3 SOs, e no `scripts/test-all.sh mac`.
- 2026-12-05 — **Critérios de pronto conferidos.**
  - Renomear `status` → `state` em `LoudnessEvent::LoudnessProgress` fez o teste de bindings
    falhar ("out of date"). Depois de regenerar, o `vue-tsc` acusou `Loudness.vue` e
    `QuickTag.vue`. A mudança foi revertida.
  - Os envios do cliente passam todos por `send`/`encodeAction` (nenhum objeto `{action}` montado
    à mão).
- 2026-12-05 — **Fase 4 concluída.** CI do `ecf2eb6` verde nos 3 SOs: teste do contrato
  (`protocol.ts` em dia), amostras de eventos gravadas e checadas pelo `tsc` em macOS, Linux e
  Windows, `vue-tsc` no job do cliente.
