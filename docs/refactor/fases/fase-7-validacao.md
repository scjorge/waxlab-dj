# Fase 7 — Validação real

**Status:** ⬜ · **Tamanho:** P · **Depende de:** Fases 1–6 (o checklist manual pode rodar ao fim
de cada fase)

## Objetivo

Confirmar em máquinas reais o que os testes automatizados garantem, e fechar as pendências
específicas de cada SO.

## Tarefas

- [ ] **7.1 Caminhos longos no Windows**: manifesto com `longPathAware` e/ou prefixo `\\?\` dentro
      do `waxlab-fs`; teste com caminho de 300+ caracteres (A5).
- [ ] **7.2 Ícone e recursos do `.exe` no build cruzado**: `build.rs` usar
      `CARGO_CFG_TARGET_OS` em vez de `#[cfg(windows)]` e um compilador de recursos que funcione no
      Linux (`embed-resource` + `llvm-rc`) (A6).
- [ ] **7.3 Checklist manual por SO** (Windows 10/11, macOS atual, Ubuntu LTS), sempre com cópia de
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
- [ ] **7.4 Beta**: grupo pequeno de usuários com backup; coleta de logs; triagem de bugs com a regra
      "regressão primeiro".
- [ ] **7.5 Atualizar o diagnóstico** (`00-diagnostico.md`, seção "depois") com os números finais.

## Critérios de pronto

- [ ] Checklist 7.3 completo nos três SOs, sem perda de dados.
- [ ] A5 e A6 fechados.
- [ ] Nenhum bug crítico aberto do beta.

## Notas de execução

—
