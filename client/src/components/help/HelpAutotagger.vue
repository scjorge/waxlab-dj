<!-- Help dialog content for the autotagger screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <div class='q-mt-md text-subtitle2 text-center text-primary text-bold text-uppercase'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Auto Tag' : 'Getting started with Auto Tag' }}</div>
        <div class='q-mt-xs text-center'>
        <q-badge color='primary'>
            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
        </q-badge>
        </div>                  

        <!-- Page 1 -->
        <div v-if='page == 0'>
            <template v-if='locale !== "pt-BR"'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Automatically tag your local audio files, from several online platforms,
                    based on <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artist</span></q-badge> & <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Title</span></q-badge> tag, filename or playlist. <br> Or identify tracks with <b>Shazam</b>.<br>
            </div>
            <div class='row' style='width: 94%; margin-left:5%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>How does it work?</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                It reads the <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artist</span></q-badge> & <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Title</span></q-badge> tag from your local MP3, AIFF, FLAC & M4A files (or filename or playlist), <br>feeds it into the search engine of the selected platforms, fetches the tags & writes it to your files.<p></p>
                When no tags or proper filename is present, you can enable <span @click='$1t.url("https://shazam.com")' class='clickable doc-link'>Shazam</span> to identify the track & still fetch tags.<br>
                                
                <span @click='$1t.url("https://beatport.com")' class='clickable doc-link'>Beatport</span> , <span @click='$1t.url("https://junodownload.com")' class='clickable doc-link'>Juno Download</span> & <span @click='$1t.url("https://traxsource.com")' class='clickable doc-link'>Traxsource</span> are based on a method called scraping. <br>
                <span @click='$1t.url("https://beatsource.com")' class='clickable doc-link'>Beatsource</span> , <span @click='$1t.url("https://developer.apple.com/library/archive/documentation/AudioVideo/Conceptual/iTuneSearchAPI/index.html")' class='clickable doc-link'>iTunes</span> & <span @click='$1t.url("https://musicbrainz.org")' class='clickable doc-link'>MusicBrainz</span> are based on their API.
                <span @click='$1t.url("https://discogs.com")' class='clickable doc-link'>Discogs</span> & <span @click='$1t.url("https://spotify.com")' class='clickable doc-link'>Spotify</span> too, but need a free account.
            
            </div>
            </div>
            <div class='row' style='width: 94%; margin-left:5%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>What does it do?</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Fetches metadata automatically & writes tags to your audio files.  Fully configurable. Set to overwrite or add/fill in when empty.
            </div>
            <div class='row text-subtitle2 text-grey-4 q-pt-sm' style='width: 100%; margin-left: 16.8%; line-height: 24px'>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album Art / Cover</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Resolution is platform dependent</q-tooltip>
                    </q-icon>                            
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Title</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Version</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Available from: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Available from: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• MusicBrainz &#x2008;• Spotify</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Catalog No.</span></q-badge></div>
                
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album</span></q-badge></div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>BPM</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Available from: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Juno Download &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Style / Subgenre</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Style is available from: &#x2008;• Discogs &#x2008;• Bandcamp  &#x2008;/  &#x2008;Subgenre from: &#x2008;• Beatport</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track No.</span></q-badge></div>

                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album Artist</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artist</span></q-badge></div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Key</span></q-badge>
                <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>Available from: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                    
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Label</span></q-badge></div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Duration</span></q-badge></div>
                
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Remixers</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>Available from: &#x2008;• Beatport &#x2008;• Beatsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Publish Date</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Available from: &#x2008;• Beatport</q-tooltip>
                    </q-icon><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Release Date</span></q-badge></div>
                
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Release ID</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track ID</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>Available from: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>URL</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Other</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Specific tags only for some platforms: &#x2008;• Beatport &#x2008;• Discogs</q-tooltip>
                    </q-icon>
                </div>
                </div>
            </div>
            
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>
                <span class='q-pl-md'>Not all platforms have the same tags available. Hover over the help <q-icon name='mdi-help-circle-outline' style='margin-bottom: -2px;' class='q-pb-xs text-grey-6'></q-icon> icons for more info</span> <br>
            </div>
            </template>
            <template v-else>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                Preencha automaticamente as tags dos seus arquivos de áudio locais a partir de várias plataformas online,
                    com base nas tags <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artista</span></q-badge> & <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Título</span></q-badge>, nome do arquivo ou playlist. <br> Ou identifique faixas com o <b>Shazam</b>.<br>
            </div>
            <div class='row' style='width: 94%; margin-left:5%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Como funciona?</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Ele lê as tags <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artista</span></q-badge> & <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Título</span></q-badge> dos seus arquivos MP3, AIFF, FLAC e M4A locais (ou nome do arquivo ou playlist), <br>busca nas plataformas selecionadas, obtém os metadados e grava nos arquivos.<p></p>
                Quando não houver tags nem nome adequado, você pode ativar o <span @click='$1t.url("https://shazam.com")' class='clickable doc-link'>Shazam</span> para identificar a faixa e buscar as tags.<br>
                                
                <span @click='$1t.url("https://beatport.com")' class='clickable doc-link'>Beatport</span>, <span @click='$1t.url("https://junodownload.com")' class='clickable doc-link'>Juno Download</span> e <span @click='$1t.url("https://traxsource.com")' class='clickable doc-link'>Traxsource</span> usam extração direta (scraping). <br>
                <span @click='$1t.url("https://beatsource.com")' class='clickable doc-link'>Beatsource</span>, <span @click='$1t.url("https://developer.apple.com/library/archive/documentation/AudioVideo/Conceptual/iTuneSearchAPI/index.html")' class='clickable doc-link'>iTunes</span> e <span @click='$1t.url("https://musicbrainz.org")' class='clickable doc-link'>MusicBrainz</span> usam suas APIs.
                <span @click='$1t.url("https://discogs.com")' class='clickable doc-link'>Discogs</span> e <span @click='$1t.url("https://spotify.com")' class='clickable doc-link'>Spotify</span> também, mas exigem uma conta gratuita.
            
            </div>
            </div>
            <div class='row' style='width: 94%; margin-left:5%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>O que ele faz?</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                Busca metadados automaticamente e grava tags nos seus arquivos de áudio. Totalmente configurável: sobrescreva ou preencha apenas quando vazio.
            </div>
            <div class='row text-subtitle2 text-grey-4 q-pt-sm' style='width: 100%; margin-left: 16.8%; line-height: 24px'>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Capa do Álbum</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>A resolução depende da plataforma</q-tooltip>
                    </q-icon>                            
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Título</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Versão</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Disponível em: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Disponível em: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• MusicBrainz &#x2008;• Spotify</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Nº de Catálogo</span></q-badge></div>
                
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Álbum</span></q-badge></div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>BPM</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Disponível em: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Juno Download &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gênero</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Estilo / Subgênero</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Estilo disponível em: &#x2008;• Discogs &#x2008;• Bandcamp  &#x2008;/  &#x2008;Subgênero em: &#x2008;• Beatport</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Nº da Faixa</span></q-badge></div>

                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artista do Álbum</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artista</span></q-badge></div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Tom</span></q-badge>
                <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>Disponível em: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                    
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gravadora</span></q-badge></div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Duração</span></q-badge></div>
                
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Remixers</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>Disponível em: &#x2008;• Beatport &#x2008;• Beatsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Data de Publicação</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Disponível em: &#x2008;• Beatport</q-tooltip>
                    </q-icon><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Data de Lançamento</span></q-badge></div>
                
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ID Lançamento</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ID Faixa</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>Disponível em: &#x2008;• Beatport &#x2008;• Beatsource &#x2008;• Traxsource</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>URL</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Outras</span></q-badge>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>Tags específicas apenas para algumas plataformas: &#x2008;• Beatport &#x2008;• Discogs</q-tooltip>
                    </q-icon>
                </div>
                </div>
            </div>
            
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>
                <span class='q-pl-md'>Nem todas as plataformas possuem as mesmas tags disponíveis. Passe o mouse sobre os ícones <q-icon name='mdi-help-circle-outline' style='margin-bottom: -2px;' class='q-pb-xs text-grey-6'></q-icon> para mais informações</span> <br>
            </div>
            </template>
        </div>

        <!-- Page 2 -->
        <div v-if='page == 1'>
            <template v-if='locale !== "pt-BR"'>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Step-by-step guide</div>
            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>1.<span class='text-number text-bold text-grey-10'>_</span> </span><span class='q-pl-sm'>Check the box to fetch from particular platform</span> <br>
                <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>Drag & drop the cards to reorder fallback.<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> <q-badge color='primary' class='text-uppercase text-black'>Next</q-badge></span> <br>
                <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>Paste the path directly or<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> the browse <q-icon name='mdi-open-in-app' class='q-mb-xs'></q-icon> icon</span> <br>
                                            <span class='text-number text-bold text-grey-6'>4. </span><span class='q-pl-sm'>Check the box to fetch stated tag.<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> <q-badge color='primary' class='text-uppercase text-black'>Next</q-badge></span> <br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Beatport</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>5. </span><span class='q-pl-sm'>Select <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album Art</span></q-badge> resolution. 500x500 is native, above will upscale</span> <br>
                <span class='text-number text-bold text-grey-6'>6. </span><span class='q-pl-sm'>Drag slider to set amount of search page results to scan for the most corresponding track</span> <br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Discogs</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>7. </span><span class='q-pl-sm'>Enter token - To obtain token, create a free account on <span @click='$1t.url("https://discogs.com")' class='clickable doc-link'>Discogs </span></span> <br>
                <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>Go to <span @click='$1t.url("https://www.discogs.com/settings/developers")' class='clickable doc-link'>Discogs.com/settings/developers</span> &<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> 'Generate token'</span> <br>
                <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>Select it & copy/paste the current token</span><p></p>
                <span class='text-number text-bold text-grey-6'>8. </span><span class='q-pl-sm'>Select <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Style/Subgenre</span></q-badge> tag to fetch both, if it should merge them, or write elsewhere</span> <br>
                <span class='text-number text-bold text-grey-6'>9. </span><span class='q-pl-sm'>Drag slider to set amount of album search results to check.<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> <q-badge color='primary' class='text-uppercase text-black'>Next</q-badge></span><br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Advanced</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>10.</span><span class='q-pl-sm'>Enable toggle <q-icon name='mdi-toggle-switch' class='text-grey-4'></q-icon> to activate stated options</span><br>
                <span class='text-number text-bold text-grey-10'>_&nbsp;</span><span class='q-pl-md'>Hover over the help <q-icon name='mdi-help-circle-outline' class='q-pb-xs text-grey-6'></q-icon> icons for more info</span> <br>
                <span class='text-number text-bold text-grey-10'>_&nbsp;</span><span class='q-pl-sm'><span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> the start <q-icon name='mdi-play-circle' class='q-mb-xs text-primary' ></q-icon> icon to process</span> <p><br></p>
            </div>
            </div>
            </template>
            <template v-else>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Passo a passo</div>
            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>1.<span class='text-number text-bold text-grey-10'>_</span> </span><span class='q-pl-sm'>Marque a caixa para buscar na plataforma desejada</span> <br>
                <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>Arraste os cards para reordenar a prioridade.<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> <q-badge color='primary' class='text-uppercase text-black'>Próximo</q-badge></span> <br>
                <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>Cole o caminho ou<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> no ícone de procurar <q-icon name='mdi-open-in-app' class='q-mb-xs'></q-icon></span> <br>
                <span class='text-number text-bold text-grey-6'>4. </span><span class='q-pl-sm'>Marque as tags que deseja buscar.<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> <q-badge color='primary' class='text-uppercase text-black'>Próximo</q-badge></span> <br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Beatport</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>5. </span><span class='q-pl-sm'>Selecione a resolução da <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Capa do Álbum</span></q-badge>. 500x500 é nativo; acima disso faz upscale</span> <br>
                <span class='text-number text-bold text-grey-6'>6. </span><span class='q-pl-sm'>Ajuste o controle deslizante para definir quantos resultados de busca verificar</span> <br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Discogs</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>7. </span><span class='q-pl-sm'>Informe o token - Para obter um token, crie uma conta gratuita no <span @click='$1t.url("https://discogs.com")' class='clickable doc-link'>Discogs</span></span> <br>
                <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>Acesse <span @click='$1t.url("https://www.discogs.com/settings/developers")' class='clickable doc-link'>Discogs.com/settings/developers</span> e<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> em 'Generate token'</span> <br>
                <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>Copie e cole o token gerado</span><p></p>
                <span class='text-number text-bold text-grey-6'>8. </span><span class='q-pl-sm'>Escolha como tratar <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gênero</span></q-badge> e <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Estilo/Subgênero</span></q-badge></span> <br>
                <span class='text-number text-bold text-grey-6'>9. </span><span class='q-pl-sm'>Defina a quantidade de resultados de álbuns a verificar.<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> <q-badge color='primary' class='text-uppercase text-black'>Próximo</q-badge></span><br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Avançado</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>10.</span><span class='q-pl-sm'>Ative os botões <q-icon name='mdi-toggle-switch' class='text-grey-4'></q-icon> para habilitar as opções desejadas</span><br>
                <span class='text-number text-bold text-grey-10'>_&nbsp;</span><span class='q-pl-md'>Passe o mouse nos ícones <q-icon name='mdi-help-circle-outline' class='q-pb-xs text-grey-6'></q-icon> para ver mais detalhes</span> <br>
                <span class='text-number text-bold text-grey-10'>_&nbsp;</span><span class='q-pl-sm'><span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> no ícone iniciar <q-icon name='mdi-play-circle' class='q-mb-xs text-primary' ></q-icon> para processar</span> <p><br></p>
            </div>
            </div>
            </template>
        </div>

    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const $1t = get1t();
const { locale } = useI18n();
</script>
