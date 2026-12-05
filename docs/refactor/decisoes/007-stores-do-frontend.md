# ADR 007 — Stores do frontend: módulos com `ref` e barramento de eventos, sem Pinia

- **Data:** 2026-12-05
- **Status:** aceita
- **Fase:** 6

## Contexto

Todo o estado do cliente e a reação às mensagens do servidor moravam no singleton `$1t`
(`client/src/scripts/onetagger.ts`, 1.626 linhas): um `switch` de cerca de 600 linhas sobre
`json.action`, o carregamento da tela Tag, configurações, autotagger, player, atalhos de teclado,
mensagens do SO. As telas recebiam mensagens por ganchos de slot único (`$1t.onXEvent = …`):
uma segunda tela que registrasse o mesmo gancho tirava os eventos da primeira, sem erro nenhum
(R-036).

As telas usam o `$1t` em cerca de 1.500 pontos (`$1t.settings.value`, `$1t.player.value`,
`$1t.send(…)` …). Trocar tudo de uma vez seria arriscado demais, mesmo com o smoke da 6.6.

## Decisão

1. **Barramento de eventos** (`EventBus` em `scripts/protocol.ts`, instância `events` em
   `scripts/events.ts`): qualquer número de ouvintes por mensagem, tipados pelo contrato gerado
   (ADR 006). Nas telas, `useServerEvent(s)` se desinscreve sozinho ao desmontar. Um ouvinte com
   erro não tira a mensagem dos outros.
2. **Stores como módulos ES** em `client/src/stores/`, um por área: `connection` (websocket,
   `send`, despacho), `app`, `settings`, `autotagger`, `player`, `quicktag`, `manualtag`,
   `files` (explorer, transferências, playlists, atualização da biblioteca), `keyboard`, `os`.
   Cada um exporta seus `ref` no nível do módulo, funções de ação e um `registerXEvents()`.
3. **Ordem de entrega:** cada mensagem vai primeiro aos stores (`storeEvents`, um barramento
   próprio) e depois às telas (`events`). Uma tela que reage a uma mensagem já vê o estado que
   ela mudou. Mensagem sem nenhum ouvinte vai ao log.
4. **`$1t` vira fachada fina:** as propriedades apontam para os mesmos `ref` e funções dos
   stores. Os ganchos de UI entre telas que ainda existem (`onQuickTagEvent`,
   `onPlayerTrackEnded`, `tagEditorSave` …) são acessores sobre objetos `…Hooks` dos stores.
   `get1t()` liga os ouvintes, a conexão e o teclado no primeiro uso, numa ordem explícita.
5. Código novo importa direto de `stores/`; as telas migram aos poucos, ao serem quebradas (6.3).

## Alternativas consideradas

- **Pinia** — mais uma dependência e um modelo (`defineStore`, `storeToRefs`) para chegar ao
  mesmo lugar. O app não usa SSR nem precisa de devtools de store, e os `ref` de módulo já são
  reativos e testáveis com vitest. Trocar `$1t.x.value` por `store.x` também mudaria os 1.500
  pontos de uso de uma vez.
- **Manter o `$1t` e só dividir o `switch` em funções** — o estado continuaria preso numa
  classe gigante, com dependências escondidas em `this`.
- **Stores se registrando no `events` ao importar** — a ordem entre store e tela dependeria da
  ordem dos imports. O barramento próprio mais o registro explícito deixam isso fixo.

## Consequências

- O `onetagger.ts` caiu de 1.528 para cerca de 120 linhas. A lógica fica em módulos de 12 a 570
  linhas, cada um com suas dependências declaradas no `import`.
- Os stores se importam entre si (ex.: `settings` ↔ `player`). Isso é seguro porque os valores
  importados só são lidos dentro de funções, nunca durante a avaliação do módulo. Regra: nada de
  ler o store de outro módulo no nível superior.
- Testes unitários de store (6.5) podem chamar `storeEvents.emit(…)` e olhar os `ref`, sem DOM.
- Os ganchos de slot único que sobraram são chamadas de UI entre telas (uma dona cada), não
  mensagens do servidor. Saem quando as telas donas forem quebradas.
