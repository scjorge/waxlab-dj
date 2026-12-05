# Fase 7 — Validação real

**Status:** ⬜ · **Tamanho:** P · **Depende de:** Fases 1–6 (o checklist manual pode rodar ao fim
de cada fase)

## Objetivo

Confirmar em máquinas reais o que os testes automatizados garantem, e fechar as pendências
específicas de cada SO.

## Tarefas

- [x] **7.1 Caminhos longos no Windows**: manifesto com `longPathAware` e/ou prefixo `\\?\` dentro
      do `waxlab-fs`; teste com caminho de 300+ caracteres (A5).
- [x] **7.2 Ícone e recursos do `.exe` no build cruzado**: `build.rs` usar
      `CARGO_CFG_TARGET_OS` em vez de `#[cfg(windows)]` e um compilador de recursos que funcione no
      Linux (`embed-resource` + `llvm-rc`) (A6).
- [ ] **7.3 Checklist manual por SO** (com o usuário) (Windows 10/11, macOS atual, Ubuntu LTS), sempre com cópia de
      segurança dos arquivos de teste:
  - [ ] Explorer: copiar, mover (mesmo disco e para pendrive exFAT), sobrescrever, mesclar pasta,
        apagar para a lixeira, renomear só a caixa.
  - [ ] Remover o pendrive no meio de uma movimentação → nada perdido.
  - [ ] Salvar tags em MP3, FLAC, M4A, OGG, Opus, WAV, AIFF.
  - [ ] Converter (paralelo + parar), Loudness (aplicar + backup), Renamer (copiar/mover).
  - [ ] Player: tocar cada formato, buscar posição, `.opus`. No macOS (WKWebView) e no Linux
        (WebKitGTK), tocar cada formato nos dois caminhos: o padrão e com Configurações › Geral ›
        "Sempre transmitir" ligado (A7, ver 6.8). Esperado: todos tocam; nenhum fica mudo.
  - [ ] Nenhuma janela de console piscando (Windows).
  - [ ] App fechado à força durante um lote → reabrir sem arquivos temporários visíveis e sem
        perda.
- [ ] **7.4 Beta** (com o usuário): grupo pequeno de usuários com backup; coleta de logs; triagem de bugs com a regra
      "regressão primeiro".
- [x] **7.5 Atualizar o diagnóstico** (`00-diagnostico.md`, seção "depois") com os números finais.

## Critérios de pronto

- [ ] Checklist 7.3 completo nos três SOs, sem perda de dados.
- [x] A5 e A6 fechados. (A6 conferido no `.exe` do build cruzado; A5 com `long_paths.rs` e `a5_the_drive_of_a_long_path_is_found` verdes na CI Windows 47539301363 e 47545773948)
- [ ] Nenhum bug crítico aberto do beta.

## Notas de execução

- 2026-12-05 — **7.1 (A5), 7.2 (A6) e 7.5 feitas.** A 7.3 e a 7.4 precisam de máquinas reais e
  de pessoas, e ficam com o usuário.
  - 7.1:
    - `waxlab-fs` `tests/long_paths.rs`: com um caminho de mais de 300 caracteres, criam-se
      pastas, grava-se atômico, copia-se (substituir e manter os dois), renomeia-se (inclusive só
      a caixa), move-se, edita-se no lugar, grava-se via temporário, nome livre, copia-se e
      mescla-se pasta, apaga-se. Nenhum temporário sobra. Passa no macOS e compila para Windows
      (cargo-xwin). A execução no Windows vem com a CI.
    - A biblioteca padrão do Rust já põe `\\?\` em caminho longo, então não foi preciso prefixo
      próprio.
    - R-043: a checagem de lixeira chamava `GetVolumePathNameW` sem o prefixo, e num caminho
      longo o drive "não existia" e contava como "tem lixeira". Agora a raiz é resolvida também
      pela forma estendida, e drive desconhecido recusa a lixeira (nada é apagado).
    - Manifesto `longPathAware` embutido no `.exe` (era sem manifesto nenhum), para as APIs do
      Windows fora da biblioteca padrão (lixeira do Shell, webview), quando o sistema tem caminhos
      longos ativados.
    - Não testado: lixeira com caminho longo (API do Shell; nunca é chamada num teste), que vai
      para o checklist 7.3. O ffmpeg do Windows trata caminho longo sozinho desde a versão 6.
  - 7.2: o `build.rs` decide pelo alvo (`CARGO_CFG_TARGET_OS`), não pelo host.
    - No Windows usa o `winres`, como antes.
    - No build cruzado usa `llvm-rc` (MSVC; ou `windres` para GNU) e passa o `.res` ao linker.
      Nenhuma dependência nova.
    - `scripts/build.sh` exige o ícone (`WAXLAB_REQUIRE_ICON=1`). Fora dele falta de compilador de
      recursos é aviso.
    - Conferido com `llvm-readobj` no `.exe` do Docker: antes, nenhum recurso; agora `ICON`,
      `GROUP_ICON` e `MANIFEST` (`longPathAware`).
  - 7.5: seção "Depois" em `00-diagnostico.md`.
  - Não feito localmente: rodar os testes de Windows sob Wine (`scripts/test-all.sh windows`
    instala o Wine no container, o que é um download) e o clippy de Windows (não está na imagem).
    Os dois rodam na CI.
