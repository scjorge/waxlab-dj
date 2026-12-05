# ADR 006 — Contrato front ↔ back gerado com `ts-rs`

- **Data:** 2026-12-05
- **Status:** aceita
- **Fase:** 4

## Contexto

O websocket troca JSON sem contrato. O backend desserializa 143 ações (enums serde por feature
desde a Fase 3) e emite cerca de 200 eventos montados com `json!`. O frontend envia ações com
nomes literais (cerca de 144 chamadas `send('…')`) e trata os eventos num `switch` sobre
`json.action`, lendo os campos sem tipo. Um campo renomeado de um lado quebra o outro só em uso
(R-014: `json.track` × `json.status.track`).

Os tipos precisam sair do Rust, que é onde as mensagens são de fato (des)serializadas, e o
`vue-tsc` precisa falhar quando o Rust muda.

## Decisão

1. **Gerador: `ts-rs` 12** (`serde-compat`, `serde-json-impl`, `no-serde-warnings`). O derive
   `TS` lê os mesmos atributos serde que definem o formato real (`tag = "action"`,
   `rename_all = "camelCase"`, `flatten`, `rename`, `skip`), então o tipo gerado é o formato da
   mensagem.
2. **Eventos tipados no backend.** Cada feature do `waxlab-app` tem um enum de eventos
   (`#[serde(tag = "action")]`, um variant por evento). Os casos de uso montam eventos por ele,
   nunca com `json!`. O transporte continua sendo o `EventSink` de JSON: o evento é serializado
   na emissão (`Events::send`). Assim os testes que leem `RecordingSink` não mudam.
3. **Ações.** Os enums `Action` por feature do `waxlab-ui` (Fase 3) ganham o derive `TS`.
4. **Um arquivo gerado**, `client/src/generated/protocol.ts`, com a união `ClientAction` (todas
   as ações), a união `ServerEvent` (todos os eventos) e os tipos de que dependem. Ele é gerado
   por um teste do `waxlab-ui` (`protocol_bindings`), que percorre as dependências de cada tipo
   raiz e escreve as declarações em ordem estável. O teste **compara** o arquivo versionado com
   o gerado e falha se diferirem. `WL_UPDATE_BINDINGS=1` regrava o arquivo. Na CI isso roda
   junto com os testes, nos 3 SOs.
5. **Inteiros como `number`** (`Config::with_large_int("number")`): o JSON do serde manda
   inteiros como números, e os valores (bytes, ms, contagens) cabem em `number`.
6. **Tipos de domínio aninhados** (faixa de streaming, arquivo do Quick Tag, job de transferência,
   status do tagger…) ganham o derive `TS` no próprio crate (dependência `ts-rs` normal, sem
   feature). Um payload que ainda não tem tipo vira `unknown` explicitamente
   (`#[ts(type = "unknown")]`), nunca `any`. Esses casos ficam listados nas notas da fase e
   diminuem feature por feature.
7. **Cliente tipado** (`client/src/scripts/protocol.ts`): `send<A extends ClientAction>(a)` e
   `on<K extends ServerEvent['action']>(k, handler)`, que estreita o tipo do evento pelo nome.
   O cliente antigo e o tipado convivem durante a migração, feature por feature.

## Alternativas consideradas

- **`specta`** — exporta para várias linguagens e tem coleção de tipos em tempo de execução, mas
  a versão 2 ainda é *release candidate* (2.0.0-rc.28) e muda de API entre rcs. O projeto não
  precisa de outras linguagens.
- **JSON Schema (`schemars`) + gerador TS no frontend** — duas ferramentas e um passo de build a
  mais no cliente. O schema ficaria entre o Rust e o TS sem ganho para este caso.
- **Escrever os tipos TS à mão** — é o que existe hoje, sem nada que impeça a divergência.

## Consequências

- Renomear um campo de evento ou de ação no Rust muda `protocol.ts`. O teste de bindings
  reprova até o arquivo ser regravado, e o `vue-tsc` reprova o código que usa o nome antigo.
- Os crates de domínio ganham uma dependência leve (`ts-rs`, só macros e traits).
- `serde_json::Value` vira `JsonValue` no TS. Um campo assim é um ponto do contrato sem tipo e
  deve ser raro.
- O formato das mensagens não muda nesta fase: o frontend atual continua funcionando enquanto
  a migração anda.
