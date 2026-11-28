# OneTagger no Mac: build, teste e atualização

## Pré-requisitos (uma vez só)

| Ferramenta | Instalação |
|---|---|
| Xcode Command Line Tools | `xcode-select --install` |
| Rust | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh -s -- -y` |
| Node.js | https://nodejs.org (ou `brew install node`) |
| pnpm | `npm install -g pnpm` |
| cargo-bundle (só para gerar o `.app`) | `cargo install cargo-bundle --version 0.6.1 --locked` |

> **SDK mais novo que as Command Line Tools.** Se o macOS instalar um SDK mais novo
> que o linker das Command Line Tools (ex.: CLT 26 + SDK 27), o link falha com
> `unknown architecture arm64e.x1-macos`. O script `scripts/build.sh` detecta isso e
> usa o SDK compatível mais novo. Manualmente:
> `export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk`.
> A solução definitiva é atualizar as Command Line Tools em *Ajustes do Sistema →
> Atualização de Software*.

## Build

```bash
scripts/build.sh               # as 3 plataformas
scripts/build.sh mac           # só uma: mac | windows | linux
scripts/build.sh mac linux     # várias
scripts/build.sh --skip-ui mac # só Rust mudou
```

Tudo vai para a pasta `build/` na raiz:

| Plataforma | Saída |
|---|---|
| macOS (arquitetura do Mac) | `build/mac/OneTagger.app`, `build/mac/onetagger-cli`, `OneTagger-<versão>-mac-<arch>.zip` |
| Windows x86_64 | `build/windows/OneTagger.exe`, `onetagger-cli.exe`, `WebView2Loader.dll`, `OneTagger-<versão>-windows-x86_64.zip` |
| Linux x86_64 | `build/linux/onetagger`, `build/linux/onetagger-cli`, `OneTagger-<versão>-linux-x86_64.tar.gz` |

- **macOS:** compila nativamente, então só roda num Mac.
- **Windows e Linux:** precisam do **Docker** aberto. A imagem de build
  (`scripts/docker/Dockerfile`: Debian + Rust + mingw-w64 + webkit2gtk) é criada no primeiro
  uso, e o cache do cargo fica nos volumes `onetagger-cargo-*`.
- **Windows:** o build é cruzado (`x86_64-pc-windows-gnu`). O `.exe` sai sem ícone, porque o
  ícone só é embutido quando se compila num Windows. Para rodar, ele precisa do WebView2
  Runtime, que já vem no Windows 10/11 atualizado, e do `WebView2Loader.dll` na mesma pasta
  do `.exe`. O script já copia essa DLL e a inclui no zip.
- **Linux:** precisa de `libwebkit2gtk-4.1` e `libasound2` instaladas na máquina onde for rodar.
- **Tempo:** no Apple Silicon, Windows e Linux rodam em emulação amd64. O primeiro build
  demora bem mais. Os seguintes reaproveitam `target/docker-*`.

## Rodar

```bash
target/release/onetagger                    # janela
target/release/onetagger --server --browser # abre no navegador
```

A porta padrão é `36913`, a mesma do OneTagger oficial. Para rodar os dois ao mesmo
tempo, use outra porta:

```bash
ONETAGGER_PORT=36914 target/release/onetagger
```

As configurações ficam na mesma pasta do OneTagger oficial e são **compartilhadas** entre os dois.
Com outra porta, o redirect do Spotify passa a ser `http://127.0.0.1:<porta>/spotify`, e
esse endereço precisa estar cadastrado no seu app do Spotify.

## Desenvolvimento (hot reload da UI)

São dois processos. A configuração já está em `.claude/launch.json`:

```bash
ONETAGGER_PORT=36914 target/release/onetagger --server
VITE_BACKEND_PORT=36914 pnpm --dir client exec vite --host 127.0.0.1 --port 8090
```

Abra http://127.0.0.1:8090. Alterações em `client/src` recarregam na hora. Alterações
em Rust exigem `cargo build --release` e reiniciar o backend.

> No modo dev a UI usa `ws://<host>:VITE_BACKEND_PORT/ws`. O OneTagger oficial não aceita
> conexões vindas do Vite, por isso o backend de dev precisa ser o deste projeto.

## Testes

```bash
cargo test --release -p onetagger-loudness   # normalização (inclui referência EBU Tech 3341)
cargo test --release -p onetagger-renamer
cd client && npx vue-tsc --noEmit            # checagem de tipos da UI
```

Os testes de `onetagger-platforms` acessam os sites (Beatport etc.) e dependem de rede.

### Testar a normalização pela linha de comando

```bash
target/release/onetagger-cli loudness -p ~/Music/Pasta --dry-run    # só analisa
target/release/onetagger-cli loudness -p ~/Music/Pasta              # grava tags (alvo -18 LUFS)
target/release/onetagger-cli loudness -p ~/Music/Pasta -t -23 -m album --skip-tagged
target/release/onetagger-cli loudness --help
```

## Atualizar

### Instalar a sua versão nova

```bash
scripts/build.sh mac
osascript -e 'quit app "OneTagger"'
rm -rf /Applications/OneTagger.app
cp -R build/mac/OneTagger.app /Applications/
```

> O bundle usa o mesmo nome e o mesmo identificador (`com.marekkon5.onetagger`) do app
> oficial, então **substitui** o oficial em `/Applications`. Para manter os dois instalados,
> mude `name` e `identifier` em `[package.metadata.bundle]` no
> `crates/onetagger/Cargo.toml`.

### Trazer atualizações do projeto original

```bash
git remote rename origin upstream          # uma vez: o original vira "upstream"
git remote add origin <url-do-seu-fork>    # uma vez
git fetch upstream
git merge upstream/master                  # resolva conflitos, se houver
scripts/build.sh
```

## O que esta versão muda

- **Quick Tag:**
  - O cabeçalho de colunas fica alinhado com a lista (modos normal e compacto), fixo no
    topo ao rolar, e clicar numa coluna ordena por ela.
  - No modo lista, clique com o botão direito no cabeçalho para escolher as colunas.
    Dá para esconder colunas e ativar colunas de tag (Album, Album Artist, Label, Track #,
    Composer, Remixer, Grouping, Comment, ISRC, Copyright, Filename, Format) ou de
    qualquer outra tag pelo nome. As colunas novas também ordenam e redimensionam.
  - O modo lista mostra a capa do álbum em miniatura, do tamanho da linha.
  - No modo lista, as colunas são redimensionáveis: arraste a borda direita do cabeçalho.
    Duplo clique volta à largura padrão, e as larguras ficam salvas.
  - Músicas sem título ou artista, ou sem nenhuma tag, também aparecem. O título vira o
    nome do arquivo.
  - BPM e Key também são lidos de tags não padrão (`TXXX:BPM`, `TXXX:KEY`,
    `TXXX:INITIALKEY`, `TEMPO`), e BPM decimal é arredondado.
- **Painéis laterais do Quick Tag:** arraste a borda de um painel para mudar a largura, e
  use a seta no meio da borda para ocultar ou mostrar (pastas e tags/moods). Largura e
  estado ficam salvos.
- **Edit Tags dentro do Quick Tag:** a aba Edit Tags foi removida. Clique com o botão
  direito numa música → "Edit tags" (ou o botão EDIT TAGS no painel direito, com uma
  música selecionada) abre um modal com o mesmo editor: tags de texto, nova tag, capas,
  comentários, letras e POPM do ID3 e a opção ID3v2.4. Salve com Save, Save & close ou
  Ctrl/⌘ + S; fechar com alterações pergunta se quer salvar ou descartar. Depois de
  salvar, a lista do Quick Tag recarrega com as tags novas.
- **Loudness (nova aba):** análise EBU R128 / ITU-R BS.1770 com loudness integrado,
  loudness range e true peak. O botão Start/Analyze fica fixo no rodapé, e o painel de
  progresso (arquivos, %, tempo decorrido e restante, último arquivo) fica fixo no topo. Grava tags ReplayGain de faixa e de álbum, e cada pasta é
  tratada como um álbum. Também grava `R128_*` em Opus. O áudio não é alterado.
  - Alvos: ReplayGain 2.0 (−18 LUFS), EBU R128 (−23 LUFS), streaming (−14 LUFS) ou um valor
    personalizado
  - Opções: proteção contra clipping (true peak), pular arquivos já marcados, só analisar
  - Formatos: MP3/AIFF/WAV (ID3 `TXXX`), FLAC/OGG/Opus (Vorbis comments), M4A (`----:com.apple.iTunes`)
  - **Change volume:** altera o próprio áudio, por ganho de faixa ou de álbum (pasta), para
    que qualquer player ou app de DJ toque no volume alvo:
    - MP3: sem perdas, ajusta o `global_gain` de cada frame (como o mp3gain), em passos de
      1,5 dB. O resíduo vai para a tag ReplayGain.
    - WAV / AIFF: escala as amostras PCM no próprio arquivo.
    - FLAC: decodifica, aplica o ganho e recodifica sem perdas, mantendo tags e capas.
    - Opus: altera o ganho do cabeçalho, sem tocar no áudio.
    - M4A (AAC/ALAC) e OGG Vorbis: não suportados, recebem só as tags.
    - Antes de alterar, o original é copiado para `_onetagger_backup/` dentro da pasta
      escolhida. Para desfazer, basta copiar o backup de volta. A pasta de backup é ignorada
      nas análises. Também dá para desligar o backup (sem volta).
    - CLI: `onetagger-cli loudness -p <pasta> --apply track` (ou `album`, `--no-backup`).
- **Stream (nova aba):** sub-abas Spotify, TIDAL, YouTube e SoundCloud, usando as APIs oficiais. O
  passo a passo para conectar cada conta aparece na própria aba.
  - Navegação: curtidas, playlists, busca (faixas, álbuns, artistas, playlists), álbuns de
    um artista e a lista de faixas de cada coleção.
  - Busca cruzada: em cada faixa, o botão de lupa ou "Check all" procura a música nas outras
    plataformas. Primeiro pelo ISRC (Spotify e TIDAL); se não achar, por título, artista e
    duração, com pontuação. ✓ verde = mesmo ISRC, ✓ amarelo = por nome.
  - Login OAuth + PKCE com o callback em `http://127.0.0.1:<porta>/oauth/<plataforma>`.
    Credenciais e tokens ficam em `stream.json`, na pasta de configurações.
  - Limitações das plataformas:
    - Spotify em Development Mode exige Premium do dono do app e aceita até 5 usuários.
      Só mostra os itens de playlists próprias ou colaborativas.
    - Links no campo de busca: cole o link (ou `spotify:track:…`) de uma faixa, álbum,
      playlist ou artista do Spotify ou TIDAL, ou de um vídeo do YouTube, em qualquer aba. O
      app vai para a aba da plataforma do link e abre o item (faixa abre no álbum, destacada).
      Playlists do YouTube por link precisam da chave de API. Também aceita links do
      SoundCloud (faixa, set, perfil e links curtos `on.soundcloud.com`).
    - SoundCloud: conecta com o login oficial (OAuth) de um app seu, criado em
      soundcloud.com/you/apps com o Redirect URI mostrado na aba. Client ID e Client Secret
      vão nos campos da aba ou, para não colar sempre, em
      `crates/onetagger-stream/src/config.rs` (`SOUNDCLOUD_CLIENT_ID`,
      `SOUNDCLOUD_CLIENT_SECRET`, os campos da aba têm prioridade). Mostra curtidas,
      playlists, busca (faixas com paginação, sets, álbuns, artistas) e, no artista, todas
      as faixas dele e os sets. Sem ISRC: a verificação nas outras plataformas é pelo nome.
    - SoundCloud no player: widget oficial do SoundCloud como uma barra fina (crédito e link
      para a faixa), com linha de tempo, ±10 s, play/pause e volume no dock. Faixas só de
      prévia (Go+) tocam 30 s.
    - YouTube funciona sem configurar nada: sem chave, a busca e a verificação usam a mesma
      busca do site youtube.com (sem cota; não é API oficial e pode quebrar se o YouTube
      mudar). Alguns vídeos encontrados assim só tocam no YouTube.
    - A busca do YouTube mostra os mesmos vídeos do youtube.com (não só música), na região do
      seu IP, e carrega mais ao rolar a lista (ou "Load more"). Shorts, canais e playlists
      da página de resultados ficam de fora.
    - A chave de API do YouTube é opcional (Connection settings, validada ao salvar). Com ela
      a busca usa a API oficial e mostra só vídeos que tocam no app, mas há cota: 10 000
      unidades por dia, e cada busca custa 100. Nenhum dos dois modos mostra as playlists.
      Não restrinja a chave por site/domínio, porque o app chama a API pelo computador.
    - Nenhum áudio é baixado. A reprodução usa só os players oficiais (veja abaixo).
  - Player: o botão de play na capa (ou duplo clique na faixa) abre o player, que fica
    embaixo da lista da aba Stream e flutua no canto nas outras abas.
    - YouTube: vídeo completo no player oficial, sem os controles do YouTube (o botão de play
      grande cobria o player pequeno). Embaixo do vídeo ficam linha de tempo (clique ou
      arraste para avançar), voltar/avançar 10 s, play/pause, volume e "YouTube", que abre o
      vídeo no navegador no mesmo ponto. O app abre em `http://localhost:<porta>`, porque o
      YouTube bloqueia a maioria dos clipes de música embutidos em endereço IP.
    - Spotify, dois modos (ícone no player): "Play in the Spotify app" controla o app do
      Spotify aberto no computador ou celular (música inteira, exige Premium e a permissão
      nova, use "Reconnect Spotify" uma vez); "Embedded player" toca a prévia de 30 s, ou a
      música inteira se você estiver logado nele.
    - No modo app, o nome do dispositivo no player abre a lista (computador, celular, caixa
      de som). Escolher um transfere a música para ele e vira o padrão das próximas.
    - TIDAL: o player oficial do TIDAL, recortado só na linha de tempo e no botão de play
      (com cores escuras), embaixo do cartão da música. O TIDAL não informa o tempo nem
      permite avançar por fora, então são os controles dele: clique na linha para avançar
      ou voltar. Toca a música inteira se você estiver logado no TIDAL dentro do player,
      senão a prévia de 30 s (e ele pede login no fim). Leva alguns segundos para aparecer.
    - O play na lista de faixas continua a música pausada de onde parou (todas as plataformas).
    - Só um áudio por vez: tocar uma faixa local (Quick Tag) pausa o stream, e
      dar play no stream pausa a faixa local.
    - Clicar numa faixa encontrada em outra plataforma (✓ ou janela de resultados) abre e toca.
    - Fora da aba Stream, o mini player fica no canto, ao lado dos painéis do Quick Tag.
      Arraste-o pelo título para a esquerda ou a direita; o lado fica salvo.
  - Conexão: o login espera o navegador em segundo plano, com botão Cancelar e limite de
    5 minutos. Erros do login aparecem no painel. Sessão expirada ou revogada desconecta a
    plataforma e mostra o motivo. Erros de API e de rede trazem "Try again".
  - TIDAL: os escopos aceitos são `user.read collection.read playlists.read search.read`
    (o `r_usr` dá erro 1002 na página de login).
  - Playlists do Spotify de outras pessoas aparecem com cadeado: o Spotify não deixa ler
    as faixas delas.
- **Porta configurável:** `ONETAGGER_PORT` no backend e `VITE_BACKEND_PORT` no dev.
- **CLI:** subcomando `loudness`.
