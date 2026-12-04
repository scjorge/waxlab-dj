# WaxLab DJ — guia para sessões de desenvolvimento

## Refatoração de arquitetura em andamento

Leia **[docs/refactor/README.md](docs/refactor/README.md)** antes de qualquer mudança. Ele tem o
painel de status, a fase atual e as regras permanentes. Ao concluir uma tarefa de fase: marque o
checklist da fase, anote em "Notas de execução", atualize o painel do README **no mesmo commit** e
registre bugs encontrados em `docs/refactor/regressoes.md`.

Regras permanentes (resumo; detalhes no README do guia):

1. Bug encontrado → teste de regressão primeiro, depois a correção.
2. Nenhuma operação que altera disco fora de `waxlab-fs` (após a Fase 1).
3. Nenhuma chamada ao ffmpeg / decisão de formato fora de `waxlab-media` (após a Fase 2).
4. Mudanças passam nos testes de Windows, macOS e Linux.
5. Feature nova entra como caso de uso (camada de aplicação), não direto no handler.

## Premissa do produto

Nunca perder, corromper ou sobrescrever indevidamente arquivos do usuário, em nenhum SO.

## Build e testes (macOS)

```bash
cd client && npx vue-tsc --noEmit -p . && npx vite build && cd ..
touch crates/waxlab-ui/src/lib.rs   # o frontend é embutido no binário
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo build --release -p waxlab-dj --offline
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo test --workspace --release --offline
```

Linux e Windows: imagem Docker `waxlabdj-builder:amd64` (ver `scripts/build.sh` e
`docs/refactor/fases/fase-0-rede-seguranca.md`, Notas de execução).

## Isolamento em testes (obrigatório)

- Nunca usar o banco/configuração real do usuário: rodar o backend com `HOME` temporário.
- Nunca escrever em drives externos do usuário.
- Gerar arquivos de áudio de teste com ffmpeg em diretório temporário; não abrir arquivos pessoais.
- Áudio sempre na saída padrão do sistema.
