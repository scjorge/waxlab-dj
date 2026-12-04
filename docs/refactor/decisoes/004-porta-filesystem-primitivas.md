# ADR 004 — `FileSystem` é a porta das primitivas; operações seguras são código único sobre ela

- **Data:** 2026-12-04
- **Status:** aceita
- **Fase:** 1

## Contexto

O esboço em [01-arquitetura-alvo.md](../01-arquitetura-alvo.md) punha as operações seguras
(`copy`, `move_`, `write_atomic`…) como métodos do trait `FileSystem`. Nesse desenho o `FaultFs`
teria de reimplementar cada operação segura para injetar falhas, e o que seria testado seria uma
cópia, não o código que roda em produção.

## Decisão

- O trait `FileSystem` (`crates/waxlab-fs/src/fs.rs`) contém só **primitivas**: leitura
  (`symlink_metadata`, `metadata`, `read_dir`, `read_link`, `same_file`) e mudanças elementares
  (`create_dir`, `copy_file_new`, `write_new`, `sync_file`, `sync_dir`, `rename`, `remove_file`,
  `remove_dir`, `symlink`, `trash`).
- As operações seguras ficam em `ops.rs` como funções livres sobre `&dyn FileSystem`
  (`copy`, `move_`, `write_atomic`, `rename`, `create_dir`, `create_dir_all`,
  `delete_permanently`, `trash`, `unique_dest_path`). O mesmo código roda contra `RealFs` (produção)
  e contra `FaultFs` (testes), que falha em qualquer passo (`fail_step`, `fail_on`) ou simula queda
  (`crash_after`).
- Política de conflito única, `Conflict`:
  - `Skip`: mantém o que existe. Pastas continuam sendo mescladas: só os arquivos novos entram.
  - `Replace`: mescla pastas e substitui arquivos de forma atômica.
  - `KeepBoth`: o item que chega recebe um nome livre (`song (copy).mp3`).
- Resultado tipado `Transfer { dest, files, replaced, skipped, bytes }`.
- `waxlab-fs` não depende de nenhum crate interno. `waxlab-shared` depende dele e reexporta
  `sys` até a tarefa 1.21. Isso inverte o "depende de `waxlab-shared`" da tabela de crates e evita
  dependência circular.

## Alternativas consideradas

- **Operações seguras como métodos do trait**: obrigaria o `FaultFs` a duplicar a lógica.
  Descartada.
- **Trait genérico (`impl FileSystem`) em vez de `dyn`**: o ganho de desempenho é desprezível
  diante do custo de E/S, e `dyn` simplifica os chamadores e a injeção.

## Consequências

- Os testes de varredura (`crates/waxlab-fs/tests/faults.rs`) falham em **cada passo** de cada
  operação e verificam a invariante "original intacto **ou** resultado completo".
- Uma operação nova só precisa de primitivas existentes para ganhar teste de falha automaticamente.
- Mover para o mesmo destino resolvido como o mesmo arquivo (`same_file`) nunca faz nada destrutivo:
  é um no-op, ou um rename só de caixa quando o nome do arquivo muda.
- Pendente (tarefas seguintes):
  - progresso e cancelamento em `copy` (1.7/1.13);
  - hash opcional no mover entre drives;
  - rename sem sobrescrita atômico no kernel (`renameat2(RENAME_NOREPLACE)` / `renamex_np(RENAME_EXCL)`).
    Hoje há verificação de existência antes do rename, com uma janela de corrida mínima.
