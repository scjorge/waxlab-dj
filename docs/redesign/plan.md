# Plano de redesign do WaxLab DJ

> Inspiração: o djay Pro, pela fluidez, pela tipografia, pela densidade organizada e pelo feedback
> imediato. Vamos usar os **princípios** dele, sem copiar o visual nem os elementos da marca: o
> WaxLab mantém a própria identidade (o verde-água `#00D2BF`).
>
> Este documento é só o plano. Nenhum código foi alterado.
> Mockups (simulação em HTML, renderizados com Playwright):
> - [mockups/library.png](mockups/library.png): o navegador da biblioteca (Tag), com o inspetor e o player
> - [mockups/export.png](mockups/export.png): o Export & Sync durante um sync
>
> Os mockups usam a fonte do sistema (SF Pro) no lugar da Inter, que este plano propõe embutir.
> Os nomes de faixas e artistas são fictícios.

---

## 1. Diagnóstico: o que pesa hoje

O que segue foi observado nos screenshots do `visual.spec.ts` e das telas do Export & Sync.

| # | Problema | Onde aparece |
|---|---|---|
| D1 | **Telas de texto, não de interface.** Blocos empilhados com títulos cinza pequenos, sem cards nem hierarquia | Export & Sync, Library, Tools |
| D2 | **Tipografia.** A Dosis é condensada e arredondada: boa para logo, cansativa em tabelas e números. Não tem algarismos tabulares, então BPM e tempo "dançam" | App inteiro |
| D3 | **Navegação em abas maiúsculas** no topo (9 itens): ocupa a faixa mais valiosa da tela e não mostra estado (sync rodando, análise, pendências) | Shell |
| D4 | **Não há tokens de cor nem de superfície.** São 70 cores hex soltas em 44 arquivos, além de `bg-darker`, `text-grey-5` etc. Não existe noção de profundidade | `tokens.scss` tem só espaço e tipografia |
| D5 | **Espaço mal usado.** O conteúdo fica na esquerda e os números colados na borda direita (Export, tabelas) | Export & Sync, Tag |
| D6 | **Quase nada se mexe.** São 30 arquivos com alguma transição, sem curva nem duração padrão, e progresso só como texto | App inteiro |
| D7 | **O player parece uma barra de ferramentas**: muitos controles pequenos do mesmo peso, e a forma de onda ocupa pouco | Player dock |
| D8 | **Estados vazios e de carregamento** são texto centralizado, sem skeleton nem chamada clara para a ação | Library, Edit, Playlists |
| D9 | **Ícones e tamanhos misturados** (903 usos de `mdi-*`, em pesos e tamanhos variados) | App inteiro |
| D10 | **Toasts no topo à direita**, por cima das ações principais. O helper `scripts/notify.ts` já resolve a posição num lugar só | App inteiro |

## 2. Princípios (o que trazer do djay Pro)

1. **Profundidade por superfícies, não por bordas.** Quatro tons de fundo (app → painel → card →
   elevado), linhas quase invisíveis e sombra suave com um brilho de 1 px no topo dos cards.
2. **Os dados contam a história.** Arte do álbum, forma de onda em 3 bandas, tonalidade colorida
   (Camelot), barra de energia. O olho acha a faixa sem ler.
3. **Números grandes e estáveis.** BPM, tempo, contagens: fonte com algarismos tabulares, peso
   600 e tamanho que dá destaque.
4. **Uma ação principal por área**, com brilho de destaque. O resto fica ghost ou em ícone.
5. **Feedback contínuo.** Toda ação longa tem progresso no lugar onde foi pedida, e na barra do
   topo enquanto você navega por outras telas.
6. **Movimento com propósito.** Durações curtas e uma curva só, e nada que atrase a próxima ação.
   Quem usa "reduzir movimento" no sistema não vê animação.
7. **Densidade organizada.** Linhas de 44 px na tabela, grade de 4/8 px e colunas alinhadas.

## 3. Sistema visual (tokens)

Tudo entra em `client/src/style/tokens.scss`, seguindo e ampliando o ADR 001. Os componentes usam
só tokens: uma regra nova do ESLint recusa hex soltos em `.vue`/`.scss` fora dos tokens (veja a
fase 1).

### 3.1 Tipografia
- **Fonte:** a **Inter** (licença OFL, como a Dosis), variável e **embutida** no app, que funciona
  offline. Na UI inteira, com `font-variant-numeric: tabular-nums` nos números.
- **Dosis:** fica só no logotipo, para não perder a identidade.
- **Mono:** continua para caminhos, códigos de tag e templates.
- **Escala:** 11 / 12 / 13 (base) / 15 / 18 / 24 / 32 px. O 13 passa a ser o corpo (hoje é 14
  com Dosis, que é mais estreita).
- **Pesos:** 400 / 500 / 600 / 700. Títulos com `letter-spacing: -0.02em`. Rótulos de seção em
  11 px, maiúsculos, com espaçamento `0.06em`.
- **Maiúsculas:** só nos rótulos pequenos de seção. As abas e a navegação passam a usar
  maiúsculas e minúsculas normais.

### 3.2 Cores
| Token | Valor | Uso |
|---|---|---|
| `--bg-0` … `--bg-3` | `#0A0B0D` `#111317` `#171A1F` `#1F2329` | app, painel, card, elevado |
| `--line`, `--line-strong` | branco 6% e 10% | divisórias e bordas |
| `--text-1/2/3` | `#F3F5F8` `#A3ABB8` `#687080` | principal, secundário, apagado |
| `--accent`, `--accent-soft` | `#00D2BF` e 14% | ação principal, seleção, foco |
| `--ok` `--warn` `--err` | `#3DDC84` `#F5C04A` `#FF5D5D` | estados (mapeados nos tons do `notify`) |
| `--wave-low/mid/high` | azul, laranja, branco | forma de onda em 3 bandas |
| `--key-1A` … `--key-12B` | roda Camelot | badges de tonalidade, iguais em todo o app |
| `--pl-*` | 8 cores | cor de playlist (a cor que o usuário já escolhe hoje) |

As cores do Quasar (`$primary`, `$dark`…) passam a vir desses tokens. `bg-darker` e `text-grey-*`
são substituídos aos poucos (veja a fase 6).

### 3.3 Forma, elevação e espaço
- **Raio:** 6 (controles), 10 (painéis e linhas selecionadas), 14 (cards e diálogos) e pill.
- **Sombra:** `--shadow-1` (card: 1 px de brilho interno + sombra curta) e `--shadow-2`
  (menus, diálogos e toasts: sombra longa). O vidro (`backdrop-filter`) fica só para toasts e
  menus flutuantes.
- **Espaço:** a escala de 2 a 32 px continua igual. Somam-se `--row-h` (44 px na tabela) e
  `--sidebar-w` (232 px).

### 3.4 Movimento
- `--ease: cubic-bezier(0.2, 0.8, 0.2, 1)`. Durações: `--t-fast` 120 ms (hover, press),
  `--t-med` 200 ms (painéis, menus, troca de abas) e `--t-slow` 320 ms (troca de tela, diálogos).
- **O que anima:** hover, seleção, entrada de diálogo e menu (fade + 4 px), troca de tela
  (fade 120 ms), barras de progresso (largura com transição), números que mudam (interpolação
  curta) e skeletons enquanto carrega.
- **O que não anima:** tabelas com milhares de linhas, a forma de onda (desenhada em canvas a
  60 fps) e tudo, quando `prefers-reduced-motion` está ligado.

### 3.5 Ícones
- Continuam os **Material Design Icons** (já embutidos), mas só a variante **outline**, em três
  tamanhos (16 / 20 / 24). Isso evita trocar uma biblioteca em 903 lugares.
- Um componente `WlIcon` fixa tamanho e cor por token. Os ícones sólidos ficam só para estado
  ativo.

## 4. Estrutura do app (shell)

Veja o mockup [library.png](mockups/library.png).

1. **Barra lateral à esquerda** no lugar das abas do topo. Ela tem grupos:
   - **Biblioteca:** Collection, Tag, Discovery, Explorer, Export & Sync.
   - **Playlists:** a árvore, com a cor de cada uma e a contagem.
   - **Criar:** Edit, Stream, Tools.

   Cada item pode mostrar estado (um ponto quando há algo pendente, mini progresso quando roda).
   A barra recolhe para só ícones (64 px) em telas pequenas.
2. **Barra do topo fina (52 px):**
   - **Busca global com ⌘K/Ctrl+K:** faixas, artistas, playlists e comandos.
   - **Pílula de tarefas em segundo plano:** progresso do job atual; clicando, abre o painel que
     já existe.
   - **Configurações.**
3. **Inspetor à direita** (opcional, por tela, recolhível):
   - **Conteúdo:** arte grande, título, BPM/tonalidade/energia em cards, mood e situação editáveis
     ali mesmo, e o gênero do modelo com a confiança.
   - **Substitui:** os painéis de checkbox longos do Tag.
4. **Player na base (132 px):**
   - Arte grande, hot cues coloridos e transporte central com o play em destaque.
   - A forma de onda em 3 bandas passa a ser a maior área, com marcadores de cue.
   - BPM e tonalidade em leitores grandes; os controles finos (grid, tap, pitch) ficam num popover.
5. **Toasts em baixo à direita**, em vidro, com ícone de estado e ação ("Desfazer", "Abrir o
   log"). Basta mudar `NOTIFY_POSITION` e os tons em `scripts/notify.ts`.

> A troca das abas pela barra lateral é uma decisão de arquitetura de UI: ela entra num
> **ADR 004 (shell e navegação)**, que registra o porquê e os atalhos de teclado mantidos.

## 5. Componentes (`client/src/components/ui/`)

São peças novas e reutilizáveis, mostradas na `/ui-gallery`, cada uma com spec. Depois que existem,
mudar o visual do app é editar o componente ou o token.

| Componente | O que faz | Substitui |
|---|---|---|
| `WlAppShell`, `WlSidebar`, `WlNavItem` | barra lateral com grupos, estado e versão recolhida | abas do topo em `App.vue` |
| `WlTopBar`, `WlCommandPalette` | barra fina, busca ⌘K | header atual |
| `WlCard` | superfície com padding, raio e sombra (variantes `hero` e `flat`) | `div` com `bg-darker` |
| `WlStat` | rótulo pequeno + número grande + legenda | chips cinza de contagem |
| `WlProgress` | barra fina com brilho; variantes `inline`, `phases` (passos) e `ring` | textos "rodando…" |
| `WlChip`, `WlFilterChip` | chip neutro ou ativo, removível | `q-chip` com estilos soltos |
| `WlKeyBadge` | tonalidade Camelot com a cor da roda | textos de key |
| `WlEnergyMeter`, `WlMiniWave` | energia em 10 barras; forma de onda pequena na linha | estrelas, nada |
| `WlTrackTable` | tabela virtualizada, arte, colunas alinhadas, seleção, linha "tocando" | tabelas do Tag, Playlists, Discovery |
| `WlInspector` | painel lateral recolhível com seções | painéis de checkbox do Tag |
| `WlEmptyState`, `WlSkeleton` | ilustração, frase, ação principal; carregamento | textos centralizados |
| `WlTimeline` | histórico com pontos de estado | histórico do Export, logs |
| `WlIcon` | ícone em tamanho e cor de token | `q-icon` com tamanhos soltos |

Os componentes que já existem (`WlDialog`, `WlSegmented`, `WlSection`, `WlSlider`, `WlPathText`,
`WlFormGrid`) ganham os tokens novos sem mudar a API. As telas que os usam melhoram sozinhas.

## 6. Telas

As telas aparecem na ordem de execução, com o que muda em cada uma.

1. **Shell:** barra lateral, topo, toasts e player (seção 4).
2. **Tag e Collection** ([library.png](mockups/library.png)):
   - **Tabela:** `WlTrackTable` com arte, título e artista em duas linhas, mini forma de onda,
     BPM, `WlKeyBadge`, energia, gênero e tempo.
   - **Filtros:** em chips acima da tabela.
   - **Edição e cabeçalho:** o inspetor substitui os painéis de checkbox; o cabeçalho tem título
     grande e uma ação principal.
3. **Export & Sync** ([export.png](mockups/export.png)):
   - **Destinos:** lista em cards com estado e mini progresso.
   - **Detalhe:** um card "hero" com progresso por fase, `WlStat` × 4, "O que este sync muda"
     numa tabela compacta e o histórico em `WlTimeline`.
   - **O mockup omite o player** só para mostrar a página inteira; no app ele continua na base.
4. **Playlists:** a árvore vai para a barra lateral, a tabela é a mesma do Tag e o cabeçalho da
   playlist ganha a arte (mosaico das 4 primeiras faixas), a duração total e o BPM médio.
5. **Discovery:** cards de faixa-semente e o "journey" como uma linha de passos com tonalidade e
   energia; a galáxia e o dashboard ganham as cores de token.
6. **Edit:**
   - A timeline usa as cores de banda nas formas de onda.
   - Os painéis de efeito viram cards, com os knobs (`EditFxKnob`) padronizados.
   - Os projetos aparecem em grade com arte.
7. **Tools** (Converter, Loudness, Renamer, Repair, Analyzer, Autotagger):
   - Formulário à esquerda e prévia/resultado à direita.
   - `ToolRunSetup`/`ToolProfileFooter` ganham `WlCard`, e o progresso usa `WlProgress`.
8. **Diálogos e Configurações:** `WlDialog` com raio de 14, cabeçalho maior e rodapé fixo; as
   Configurações em seções com navegação lateral.

## 7. Fluidez e performance

- **Virtualização:** todas as listas grandes passam pela `WlTrackTable`, construída sobre
  `q-virtual-scroll`, que já é usado em 49 lugares. Isso dá rolagem a 60 fps com 50 mil faixas.
- **Mini forma de onda por linha:** precisa de dados novos no backend.
  - Hoje o `audioview.rs` gera a forma de onda RGB sob demanda, só para o player.
  - A proposta é guardar um resumo de ~120 pontos por faixa na análise (`waxlab-app`, analyzer)
    e no banco da biblioteca, e desenhar com canvas compartilhado.
  - Sem esses dados, a coluna fica oculta. **Isso é uma feature com spec própria** (veja a fase 5).
- **Arte do álbum:**
  - Miniaturas em cache (já existe `albumart.ts`), com carregamento lazy e placeholder em
    gradiente determinístico pela faixa (como no mockup).
- **Respostas otimistas:** salvar tags, mudar mood ou adicionar a uma playlist atualiza na hora,
  com "Desfazer" no toast.
- **Sem saltos de layout:** skeletons com o mesmo tamanho do conteúdo final e números tabulares.
- **Troca de tela:** as views ficam vivas com `keep-alive` onde é seguro (Tag, Playlists), para
  não recarregar listas.

## 8. Acessibilidade e conforto

- Contraste AA em todo texto (`--text-2` sobre `--bg-2` passa; `--text-3` só para texto não
  essencial).
- Anel de foco visível (2 px, verde-água) em tudo que é focável, e navegação completa por
  teclado na barra lateral e na tabela.
- `prefers-reduced-motion` desliga as animações.
- **Densidade** nas Configurações: confortável (padrão, linhas de 44 px) ou compacta (36 px), para
  notebooks de 1280×800.
- O idioma não muda: todas as strings novas existem em `en` e `pt-BR` (a regra do `i18n.spec.ts`
  continua).

## 9. Fases

Cada fase é mergeável sozinha, mantém o app funcionando e segue o CLAUDE.md: screenshots antes e
depois com Playwright contra o binário release, baselines do `visual.spec.ts` atualizados de
propósito, `layout.spec.ts` verde e guards de tamanho e duplicação.

| Fase | Entrega | Tamanho | Critério de pronto |
|---|---|---|---|
| **0. Decisões** | ADR 004 (shell e navegação) e ADR 005 (tipografia e tokens de cor); este plano revisado com você | P | ADRs aceitos |
| **1. Fundação** | Tokens novos (cor, superfície, movimento, tipo); a Inter embutida; o Quasar alimentado pelos tokens; regra do ESLint contra hex soltos; tons do `notify` nos tokens | M | App com a fonte e as cores novas; nenhuma tela quebrada; `visual.spec` atualizado |
| **2. Componentes** | `WlCard`, `WlStat`, `WlProgress`, `WlChip`, `WlKeyBadge`, `WlEnergyMeter`, `WlEmptyState`, `WlSkeleton`, `WlTimeline`, `WlIcon` na `/ui-gallery`, com specs | M | Galeria com todos; specs do vitest |
| **3. Shell** | Barra lateral, topo com ⌘K e pílula de tarefas, toasts em baixo à direita, player redesenhado | G | e2e de navegação e atalhos; todos os e2e verdes |
| **4. Export & Sync** | A tela do mockup (primeira tela completa: valida os componentes) | P | Screenshot igual ao mockup em espírito; e2e de export verde |
| **5. Biblioteca** | `WlTrackTable` + `WlInspector` no Tag e na Collection; spec e backend da mini forma de onda | G | Rolagem fluida com 10 mil faixas (medido no e2e); spec aceito |
| **6. Demais telas** | Playlists, Discovery, Edit, Tools, diálogos e Configurações; remoção de `bg-darker`/`text-grey-*`/hex restantes | G | Zero hex fora dos tokens; baseline de tamanho mantido |
| **7. Polimento** | Movimento fino, densidade compacta, revisão de contraste e foco, revisão dos textos | P | Checklist de acessibilidade; você aprova nas telas reais |

**Ordem recomendada:** 0 → 1 → 2 → 4 → 3 → 5 → 6 → 7. O Export & Sync vem antes do shell porque
é uma tela pequena e isolada: prova os componentes e o visual sem mexer na navegação do app
inteiro.

## 10. Riscos e decisões em aberto

1. **A barra lateral no lugar das abas** muda o hábito de quem já usa. Mitigação: manter os
   atalhos e as rotas (`#/library`, `#/tag`…), e a barra recolhida mostra só ícones. Decisão no
   ADR 004.
2. **Inter vs. Dosis:** a Dosis é parte da cara atual. Proposta: Dosis só no logo. Alternativa:
   manter a Dosis nos títulos grandes e a Inter no resto.
3. **Mini forma de onda** exige backend (análise + banco). Se não entrar, a tabela fica sem essa
   coluna e o resto do redesign não depende dela.
4. **Tamanho do trabalho na fase 6:** são 70 hex e muitos `text-grey-*`. A regra do ESLint
   começa avisando só nos arquivos tocados e passa a bloquear quando chegar a zero, como foi feito
   com as regras de layout.
5. **Tema claro:** fica fora deste plano. Os tokens de superfície deixam a porta aberta.
6. **Marca:** "djay Pro" é só referência de princípios. Nenhum asset, ícone ou layout literal dele
   entra no app.

## 11. Como medir

- **Antes e depois por tela**, em pares, nos mesmos dados (a fixture de e2e, e depois a biblioteca
  analisada sintética que está nos pendentes).
- **Fluidez:** quadros por segundo na rolagem da tabela e tempo até a primeira linha na troca de
  tela, medidos no Playwright.
- **Consistência:** contagem de hex soltos, de `text-grey-*` e de tamanhos de ícone fora da
  escala, todos indo a zero.
- **Sua avaliação nas telas reais** ao fim das fases 4, 5 e 7.
