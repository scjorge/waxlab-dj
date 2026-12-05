# Registro de regressões

Cada bug encontrado recebe um ID, a causa e o teste que impede que ele volte. Testes de regressão
levam um comentário com o ID (`// R-007`).

Status: ✅ coberto por teste · ⚠️ corrigido sem teste automatizado · ❌ aberto

| ID | Data | Área | Bug | Causa | Teste | Status |
|---|---|---|---|---|---|---|
| R-001 | 2026-12-04 | Arquivos (Windows) | Salvar tags, Converter, backup do Loudness, Renamer (copiar/mover entre drives) e Repair falhavam sempre no Windows com "Acesso negado" | `File::open(p)?.sync_all()`: `FlushFileBuffers` exige handle com escrita | `waxlab-shared::sys::tests::sync_file_works_on_existing_file`; `waxlab-tag/tests/safe_rewrite.rs` (rodados sob Wine) | ✅ |
| R-002 | 2026-12-04 | Processos (Windows) | Cada chamada a ffmpeg/cmd/yt-dlp abria uma janela de console | App GUI sem `CREATE_NO_WINDOW` | — (comportamento visual) | ⚠️ |
| R-003 | 2026-12-04 | Converter | Reconverter `Track.MP3` → mp3 com "apagar original" apagava a saída em macOS/Windows | Comparação de caminho exata em disco sem distinção de maiúsculas | `waxlab-ui::converter_tests::uppercase_extension_with_delete_keeps_the_output` | ✅ |
| R-004 | 2026-12-04 | Renamer | Renomear só a caixa (`song` → `Song`) era ignorado em macOS/Windows | `to.exists()` verdadeiro para o próprio arquivo; rename direto é no-op em alguns FS | `waxlab-renamer::rename_tests::case_only_rename_applies` (Mac, Linux, Windows/Wine) | ✅ |
| R-005 | 2026-12-04 | Explorer (Windows) | "Mostrar no Explorer" falhava com caminhos com espaços | Aspas do argumento `/select,` geradas pela std | — | ⚠️ |
| R-006 | 2026-12-04 | Renamer (Windows) | Tags com tab/quebra de linha geravam nome inválido | Caracteres de controle não removidos | — (coberto na Fase 1, propriedade de nomes) | ⚠️ |
| R-007 | 2026-12 | Renamer | Template com tags ausentes gerava `" - .mp3"` e renomeava | Nome sem caractere alfanumérico aceito | `waxlab-renamer::rename_tests::empty_rendered_name_is_refused` | ✅ |
| R-008 | 2026-12 | Converter | Dois arquivos com o mesmo nome base (`a.flac` + `a.wav`) em paralelo gravavam a mesma saída | Sem reserva de saída entre workers | `waxlab-ui::converter_tests::parallel_workers_never_share_an_output` | ✅ |
| R-009 | 2026-12 | Converter | Parar deixava temporário/saída parcial | Sem temp + rename e sem matar o ffmpeg | `waxlab-ui::converter_tests::converts_via_temp_and_replaces_in_place` | ✅ |
| R-010 | 2026-12 | Player | `.opus` e `.ogg` com Opus não tocavam | Decodificador nativo só Vorbis | `waxlab-player::ffmpeg::tests::{decodes_opus_and_seeks, ogg_holding_opus_falls_back_to_ffmpeg}` | ✅ |
| R-011 | 2026-12 | Loudness | `.opus` não era medido | Sem fallback ffmpeg | `waxlab-loudness::tests::opus_measured_via_ffmpeg_matches_wav` | ✅ |
| R-012 | 2026-12 | Energia | 40 de 66 faixas saturavam em 1.0 | Faixas calibradas com sinal sintético | `waxlab-ui::similarity::embedding::energy_tests` | ✅ |
| R-013 | 2026-12 | Converter (UI) | Lista virtual mostrava 0 linhas | `shallowRef` mutado no lugar | — (frontend sem testes; Fase 6) | ⚠️ |
| R-014 | 2026-12 | Tag (UI) | Loudness lia `json.track` em vez de `json.status.track` | Contrato front/back não tipado | — (Fase 4) | ⚠️ |
| R-015 | 2026-12-04 | Explorer | Renomear só a caixa no Explorer era ignorado em exFAT/SMB/Wine (mesma classe de R-004, numa cópia separada da lógica) | Rename direto é no-op nesses FS | `explorer_characterization::rename_case_only_changes_the_name` (Mac, Linux, Windows/Wine) | ✅ |
| A1 | 2026-12-04 | Explorer | Mover com "sobrescrever" apaga o destino (pasta inteira) antes de mover — **confirmado: arquivo só do destino é apagado** | `remove_dir_all` antes do `rename` | `explorer_characterization::a1_move_folder_with_overwrite_merges_instead_of_deleting_destination`; `waxlab-fs` `faults::a1_move_folder_merge_same_drive` (falha em cada passo) | ✅ 1.12 |
| A2 | 2026-12-04 | Explorer | Copiar pasta (e mover entre drives) perde symlinks — **confirmado** | `copy_recursive` pula symlinks, depois `remove_dir_all(src)` | `explorer_characterization::a2_copying_a_folder_keeps_symlinks`; `waxlab-fs` `contract::a2_symlinks_are_copied_and_moved_as_symlinks` | ✅ 1.12 |
| A3 | 2026-12-04 | Explorer | Copiar com "sobrescrever" pode deixar arquivo truncado | `std::fs::copy` direto sobre o destino | `waxlab-fs` `faults::a3_copy_replace_never_leaves_a_truncated_file` (falha e queda em cada passo) | ✅ 1.12 |
| R-016 | 2026-12-04 | Arquivos | Copiar um arquivo somente leitura (cartão travado, modo 0444) falharia no flush da cópia | `sync_file` abria com escrita também no Unix | `waxlab-fs` `sys::tests::sync_file_works_on_read_only_file`, `contract::read_only_source_can_be_copied_and_replaced` | ✅ |
| R-017 | 2026-12-04 | Edit (export) | Exportar sobre um arquivo existente com erro/Parar no ffmpeg destruía o arquivo | ffmpeg `-y` gravando direto no destino | `waxlab-fs` `contract::write_via_temp_failure_leaves_the_existing_file_and_no_temporary` | ✅ 1.16 |
| R-018 | 2026-12-04 | Edit (mixdown) | Mixdown com nome de arquivo existente o sobrescrevia | Sem nome livre | `waxlab-fs` `contract::unique_dest_path_never_returns_a_taken_name` | ✅ 1.16 |
| R-019 | 2026-12-04 | Arquivos | Queda no meio de um rename só de caixa deixava a única cópia com nome `.wltmp`, que o scanner de temporários apagaria | Intermediário com marcador descartável | `waxlab-fs` `faults::rename_case_only_crash_leaves_a_recoverable_temporary`; `contract::remove_temp_file_refuses_anything_but_temporaries` | ✅ 1.8 |
| R-020 | 2026-12-04 | Downloads | Download interrompido podia substituir o arquivo por um vazio/truncado | Escrita direta no nome final | `waxlab-fs` `contract::write_via_temp_refuses_an_empty_result` | ✅ 1.19 |
| R-021 | 2026-12-04 | Transfer | Mover pasta no mesmo drive com "sobrescrever" apagava arquivos que só existiam no destino | Pasta de destino renomeada e apagada | `waxlab-transfer` `tests::r021_same_volume_move_overwrite_merges_folders` | ✅ 1.13 |
| R-022 | 2026-12-04 | Transfer | "Pular idênticos" num mover apagava a origem quando tamanho e data coincidiam, sem comparar conteúdo | Identidade por metadados | `waxlab-transfer` `tests::r022_skip_identical_move_compares_content_before_deleting_source` | ✅ 1.13 |
| R-023 | 2026-12-04 | Transfer | Cancelar com limpeza apagava destinos já concluídos de um mover (a única cópia) | Limpeza sem checar se a origem ainda existe | `waxlab-transfer` `tests::r023_cancel_cleanup_never_deletes_the_only_copy_of_a_moved_file` | ✅ 1.13 |
| R-024 | 2026-12-04 | Lixeira (Windows) | "Mover para a lixeira" em pendrive/cartão/rede no Windows pode apagar de vez (esses drives não têm lixeira) | Lixeira sem checar o tipo de drive | `waxlab-fs` `contract::local_disk_has_a_recycle_bin` (só o lado do disco local; pendrive real na Fase 7) | ⚠️ 1.9 |
| R-025 | 2026-12-04 | Player | `.aac` e `.wma` não tocavam | Sem decoder nativo, e o fallback ffmpeg só valia para formatos com decoder nativo | `waxlab-player` `ffmpeg::tests::aac_and_wma_play_through_ffmpeg` | ✅ 2.5 |
| R-026 | 2026-12-04 | Converter / Edit / análise (Windows) | Parar uma conversão com o ffmpeg instalado via Chocolatey/Scoop não parava nada: o ffmpeg seguia até o fim do arquivo (achado no CI: teste de cancelamento rodou 1 h) | O `ffmpeg.exe` desses gerenciadores é um shim que roda o ffmpeg real como filho; `Child::kill` matava só o shim | `waxlab-media` `tests/transcoder_real.rs::r026_cancel_stops_ffmpeg_started_through_a_shim` (wrapper `.cmd`/`sh`) | ✅ 2.5 |
| A8 | 2026-12-04 | Converter | Preset "ogg" usa `libvorbis`, ausente no ffmpeg do Homebrew (e outros builds): converter para OGG falha | Preset fixo sem fallback para o encoder `vorbis` nativo | `waxlab-media` `presets::tests::a8_ogg_falls_back_to_the_native_vorbis_encoder`, `tests/presets_real.rs`; `waxlab-ui` `converter_tests::a8_converts_to_ogg_and_opus_on_any_ffmpeg_build` | ✅ 2.3 |
| A4 | 2026-12-04 | Explorer | Mesmo arquivo com outra grafia tratado como destino diferente — **confirmado no macOS: copiar com sobrescrever zera o arquivo (0 bytes); mover com sobrescrever apaga o arquivo** | `dst == src` exato | `explorer_characterization::a4_copy_onto_itself_through_other_case_keeps_content`, `a4_move_onto_itself_through_other_case_keeps_the_file`; `waxlab-fs` `contract::a4_same_file_through_other_case_is_never_destroyed` | ✅ 1.12 |

Ao mover um item ⚠️ para ✅, preencha a coluna **Teste**.
