<template>
<div>

    <!-- Button -->
    <div class='help-button-container' @click='show = true' v-if='showButton'>
        <q-btn color='primary' class='q-px-md help-button text-bold' style='margin-right: -10px'>
            <q-icon name='mdi-help-circle-outline' class='q-pr-xs' size='xs'></q-icon>
            {{ locale === 'pt-BR' ? 'Ajuda' : 'Help' }}
        </q-btn>
    </div>

    <!-- Dialog -->
    <q-dialog v-model='show' @hide='hide'>
        <q-card class='help-card text-left' @wheel='onHelpWheel'>

            <!-- Page controls -->
            <q-btn 
                class='help-page-icon clickable help-page-icon-forward'
                flat
                round                
                @click='page += 1'
                v-if='page < (pages-1)'
                ><q-icon name='mdi-chevron-right' size='lg'></q-icon>
            </q-btn>
            <q-btn 
                class='help-page-icon clickable help-page-icon-back'
                flat
                round
                @click='page -= 1'
                v-if='page > 0'
                ><q-icon name='mdi-chevron-left' size='lg'></q-icon>
            </q-btn>

            <!-- Auto tagger -->
            <div v-if='route == "autotagger"'>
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
                                    <q-tooltip>Available from:  • Beatport  • Beatsource  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Available from:  • Beatport  • Beatsource  • MusicBrainz  • Spotify</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Catalog No.</span></q-badge></div>
                            
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album</span></q-badge></div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>BPM</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Available from:  • Beatport  • Beatsource  • Juno Download  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Style / Subgenre</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Style is available from:  • Discogs  • Bandcamp   /   Subgenre from:  • Beatport</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track No.</span></q-badge></div>

                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album Artist</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artist</span></q-badge></div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Key</span></q-badge>
                            <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                                    <q-tooltip>Available from:  • Beatport  • Beatsource  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                                
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Label</span></q-badge></div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Duration</span></q-badge></div>
                            
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Remixers</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                                    <q-tooltip>Available from:  • Beatport  • Beatsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Publish Date</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Available from:  • Beatport</q-tooltip>
                                </q-icon><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Release Date</span></q-badge></div>
                            
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Release ID</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track ID</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                                    <q-tooltip>Available from:  • Beatport  • Beatsource  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>URL</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Other</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Specific tags only for some platforms:  • Beatport  • Discogs</q-tooltip>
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
                                    <q-tooltip>Disponível em:  • Beatport  • Beatsource  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Disponível em:  • Beatport  • Beatsource  • MusicBrainz  • Spotify</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Nº de Catálogo</span></q-badge></div>
                            
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Álbum</span></q-badge></div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>BPM</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Disponível em:  • Beatport  • Beatsource  • Juno Download  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gênero</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Estilo / Subgênero</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Estilo disponível em:  • Discogs  • Bandcamp   /   Subgênero em:  • Beatport</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Nº da Faixa</span></q-badge></div>

                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artista do Álbum</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artista</span></q-badge></div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Tom</span></q-badge>
                            <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                                    <q-tooltip>Disponível em:  • Beatport  • Beatsource  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                                
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gravadora</span></q-badge></div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Duração</span></q-badge></div>
                            
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Remixers</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                                    <q-tooltip>Disponível em:  • Beatport  • Beatsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Data de Publicação</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Disponível em:  • Beatport</q-tooltip>
                                </q-icon><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Data de Lançamento</span></q-badge></div>
                            
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ID Lançamento</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ID Faixa</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                                    <q-tooltip>Disponível em:  • Beatport  • Beatsource  • Traxsource</q-tooltip>
                                </q-icon>
                            </div>
                            <div class='col-3 q-mt-xs'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>URL</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Outras</span></q-badge>
                                <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                                    <q-tooltip>Tags específicas apenas para algumas plataformas:  • Beatport  • Discogs</q-tooltip>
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
                            <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>Drag & drop folder, copy/paste path directly or<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> the browse <q-icon name='mdi-open-in-app' class='q-mb-xs'></q-icon> icon</span> <br>
                            <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>Or drag & drop playlist onto the card</span> <br>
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
                            <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>Arraste a pasta, cole o caminho ou<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> no ícone de procurar <q-icon name='mdi-open-in-app' class='q-mb-xs'></q-icon></span> <br>
                            <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>Ou arraste uma playlist M3U para o card</span> <br>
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

            <!-- Audio features -->
            <div v-if='route == "audiofeatures"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com Audio Features' : 'Getting started with Audio Features' }}</div>
                    <div class='q-mt-xs text-center'>
                    <q-badge color='primary'>
                        <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                    </q-badge>
                    </div>    

                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center'>
                            Automatically tag your local audio files, with so called audio features by <b>Spotify</b>, based on <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge> tag or exact match.<br>
                            
                        </div>
                        <div class='row' style='width: 88%; margin-left:12%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>How does it work?</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Follow the setup described on the <span class='text-subtitle3 text-bold'>AUDIO FEATURES</span> entrance
                        <div class='col-10 text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Select a folder with tracks you want to get their audio features fetched for - or drag & drop playlist.<br>
                            Based on the <span class='clickable doc-link' @click='$1t.url(isrcWiki)'>ISRC</span> inside the metadata it will search up the track in Spotify's API & return these values. <br>
                            If no <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge> tag exists, it will search on <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artist</span></q-badge> & <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Title</span></q-badge> tag by exact match.<br>
                            Prominent tag translates the raw values from <q-badge color='grey-9'><span class='textnumber text-grey-2'>0 - 100</span></q-badge> to a meaningful  &nbsp;#description.
                        </div>
                        </div>
                        </div>
                        <div class='row' style='width: 88%; margin-left:12%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Audio features?</div>
                        <div class='col-10 q-mt-lg text-subtitle text-grey-4'>
                                
                        <div class='row text-subtitle2 text-grey-4' style='width: 70%; margin-left: 0%; line-height: 24px'>
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Acousticness</span></q-badge></div>     <div class='text-right text-grey-3 col-8'>#acoustic <span class='text-grey-6'>&nbsp;·&nbsp;</span> #electronic</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Danceability</span></q-badge></div>     <div class='text-right text-grey-3 col-8'>#dance-low <span class='text-grey-6'>&nbsp;·&nbsp;</span> #dance-med <span class='text-grey-6'>&nbsp;·&nbsp;</span> #dance-high</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Energy</span></q-badge></div>           <div class='text-right text-grey-3 col-8'>#energy-low <span class='text-grey-6'>&nbsp;·&nbsp;</span> #energy-med <span class='text-grey-6'>&nbsp;·&nbsp;</span> #energy-high</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Instrumentalness</span></q-badge></div> <div class='text-right text-grey-3 col-8'>#vocal-low <span class='text-grey-6'>&nbsp;·&nbsp;</span> #vocal-med <span class='text-grey-6'>&nbsp;·&nbsp;</span> #vocal-high</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Liveness</span></q-badge></div>         <div class='text-right text-grey-3 col-8'>#live <span class='text-grey-6'>&nbsp;·&nbsp;</span> #recording</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Speechiness</span></q-badge></div>      <div class='text-right text-grey-3 col-8'>#speech <span class='text-grey-6'>&nbsp;·&nbsp;</span> #music</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Valence</span></q-badge></div>          <div class='text-right text-grey-3 col-8'>#positive <span class='text-grey-6'>(happy)</span> <span class='text-grey-6'>&nbsp;·&nbsp;</span> #balanced <span class='text-grey-6'>&nbsp;·&nbsp;</span> #negative <span class='text-grey-6'>(sad, angry)</span></div>
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Popularity</span></q-badge></div>       <div class='text-right text-grey-3 col-8'>#unpopular <span class='text-grey-6'>&nbsp;·&nbsp;</span> #popular</div> 
                        </div>
                        </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-mt-md q-mb-lg q-px-md q-py-md q-my-md text-center' style='line-height: 24px'>
                            For a more in-depth description, check out <span class='clickable doc-link' @click='$1t.url("https://developer.spotify.com/documentation/web-api/reference/#/operations/get-several-audio-features")'>Spotify’s official Audio Features</span> documentation<br>
                            <div class='bg-darker text-subtitle2 text-grey-5 text-center q-pt-xs' style='line-height: 24px'>
                            To look up audio features online for other tracks, check out <span class='clickable doc-link' @click='$1t.url("https://songdata.io")'>SongData.io</span> - Ignore the <span class='clickable doc-link' @click='$1t.url("https://www.reddit.com/r/DJs/comments/m3q97z/key_detection_comparison_spotify_vs_tunebat_vs/")'>keys determined by Spotify</span> though
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center'>
                            Preencha automaticamente seus arquivos de áudio locais com os chamados Audio Features do <b>Spotify</b>, com base na tag <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge> ou correspondência exata.<br>
                        </div>
                        <div class='row' style='width: 88%; margin-left:12%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Como funciona?</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Siga a configuração descrita na tela inicial de <span class='text-subtitle3 text-bold'>AUDIO FEATURES</span>
                        <div class='col-10 text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Selecione uma pasta com as faixas desejadas — ou arraste uma playlist.<br>
                            Com base no <span class='clickable doc-link' @click='$1t.url(isrcWiki)'>ISRC</span> dos metadados, a faixa é buscada na API do Spotify para retornar os valores.<br>
                            Se não houver tag <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ISRC</span></q-badge>, a busca usa correspondência exata de <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Artista</span></q-badge> e <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Título</span></q-badge>.<br>
                            A tag proeminente traduz os valores brutos de <q-badge color='grey-9'><span class='textnumber text-grey-2'>0 - 100</span></q-badge> para uma #descrição significativa.
                        </div>
                        </div>
                        </div>
                        <div class='row' style='width: 88%; margin-left:12%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Audio features?</div>
                        <div class='col-10 q-mt-lg text-subtitle text-grey-4'>
                        <div class='row text-subtitle2 text-grey-4' style='width: 70%; margin-left: 0%; line-height: 24px'>
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Acústica</span></q-badge></div>     <div class='text-right text-grey-3 col-8'>#acoustic <span class='text-grey-6'>&nbsp;·&nbsp;</span> #electronic</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Dançabilidade</span></q-badge></div>     <div class='text-right text-grey-3 col-8'>#dance-low <span class='text-grey-6'>&nbsp;·&nbsp;</span> #dance-med <span class='text-grey-6'>&nbsp;·&nbsp;</span> #dance-high</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Energia</span></q-badge></div>           <div class='text-right text-grey-3 col-8'>#energy-low <span class='text-grey-6'>&nbsp;·&nbsp;</span> #energy-med <span class='text-grey-6'>&nbsp;·&nbsp;</span> #energy-high</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Instrumentalidade</span></q-badge></div> <div class='text-right text-grey-3 col-8'>#vocal-low <span class='text-grey-6'>&nbsp;·&nbsp;</span> #vocal-med <span class='text-grey-6'>&nbsp;·&nbsp;</span> #vocal-high</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Ao Vivo</span></q-badge></div>         <div class='text-right text-grey-3 col-8'>#live <span class='text-grey-6'>&nbsp;·&nbsp;</span> #recording</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Fala</span></q-badge></div>      <div class='text-right text-grey-3 col-8'>#speech <span class='text-grey-6'>&nbsp;·&nbsp;</span> #music</div> 
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Valência</span></q-badge></div>          <div class='text-right text-grey-3 col-8'>#positive <span class='text-grey-6'>(feliz)</span> <span class='text-grey-6'>&nbsp;·&nbsp;</span> #balanced <span class='text-grey-6'>&nbsp;·&nbsp;</span> #negative <span class='text-grey-6'>(triste, tenso)</span></div>
                            <div class='col-4 text-grey-4'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Popularidade</span></q-badge></div>       <div class='text-right text-grey-3 col-8'>#unpopular <span class='text-grey-6'>&nbsp;·&nbsp;</span> #popular</div> 
                        </div>
                        </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-mt-md q-mb-lg q-px-md q-py-md q-my-md text-center' style='line-height: 24px'>
                            Para uma descrição mais detalhada, consulte a documentação oficial de <span class='clickable doc-link' @click='$1t.url("https://developer.spotify.com/documentation/web-api/reference/#/operations/get-several-audio-features")'>Audio Features do Spotify</span><br>
                            <div class='bg-darker text-subtitle2 text-grey-5 text-center q-pt-xs' style='line-height: 24px'>
                            Para consultar audio features online, acesse <span class='clickable doc-link' @click='$1t.url("https://songdata.io")'>SongData.io</span> — mas ignore os <span class='clickable doc-link' @click='$1t.url("https://www.reddit.com/r/DJs/comments/m3q97z/key_detection_comparison_spotify_vs_tunebat_vs/")'>tons detectados pelo Spotify</span>
                            </div>
                        </div>
                        </template>
                    </div>

                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <div class='row' style='width: 100%; margin-left:1%; margin-top:2px'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md text-right'>{{ locale === 'pt-BR' ? 'Tag proeminente' : 'Prominent tag' }}</div>
                        <div class='col-10 q-mt-md text-subtitle2 text-grey-4 q-pl-sm' style='line-height: 24px'>
                            <template v-if='locale !== "pt-BR"'>
                            You can customize the threshold, so it's not only writing the simple value from <q-badge color='grey-9'><span class='textnumber'>0-100</span></q-badge> per audio feature, <br>
                            but also determine when it should translate the value into a meaningful description & write to a <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>custom</span></q-badge> predefined tag frame.
                            </template>
                            <template v-else>
                            Você pode personalizar o limite para não gravar apenas o valor numérico de <q-badge color='grey-9'><span class='textnumber'>0-100</span></q-badge> por atributo, <br>
                            mas também definir quando traduzir o valor em uma descrição e gravar em um campo de tag <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>personalizado</span></q-badge>.
                            </template>
                        </div>
                        </div>

                        <div class='row' style='width: 96%; margin-left:4%; margin-top:2px'>
                        <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Acousticness</span></q-badge>
                                    <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>0 *</span>
                                    </q-badge>
                                    <br>
                                    <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>90 - 100</span>
                                    </q-badge>                        
                        </div>
                        <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                <span class='text-subtitle2 text-grey-4'>
                                    <span class='text-grey-10'>-</span>#electronic <br>
                                    <span class='text-grey-10'>-</span>#acoustic
                                    </span>
                            </div>
                            
                            
                                <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Danceability</span></q-badge>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>0 - 20</span>
                                    </q-badge>
                                    <br>
                                    <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>21 - 79</span>
                                    </q-badge>  
                                    <br>
                                    <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>80 - 100</span>
                                    </q-badge>
                                </div>

                                <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                    <span class='text-subtitle2 text-grey-4'>
                                    <span class='text-grey-10'>-</span>#dance-low <br>
                                    <span class='text-grey-10'>-</span>#dance-med <br>
                                    <span class='text-grey-10'>-</span>#dance-high
                                    </span>
                            </div>
                            
                            <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Energy</span></q-badge>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>0 - 20</span>
                                </q-badge>
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>21 - 79</span>
                                </q-badge>  
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>80 - 100</span>
                                </q-badge>
                                </div>
                                <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                        <span class='text-subtitle2 text-grey-4'>
                                        <span class='text-grey-10'>-</span>#energy-low <br>
                                        <span class='text-grey-10'>-</span>#energy-med <br>
                                        <span class='text-grey-10'>-</span>#energy-high
                                        </span>
                                </div>

                            <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Instrumental</span></q-badge>
                            <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>0 - 50</span>
                                </q-badge>
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>51 - 89</span>
                                </q-badge>  
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>90 - 100</span>
                                </q-badge>
                                </div>

                                <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                    <span class='text-subtitle2 text-grey-4'>
                                    <span class='text-grey-10'>-</span>#vocal-high <br>
                                    <span class='text-grey-10'>-</span>#vocal-med <br>
                                    <span class='text-grey-10'>-</span>#vocal-low
                                    </span>
                            </div>

                            <div class='row' style='width: 100%; margin-left:0%'>
                                <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Liveness</span></q-badge><br>
                            <q-badge color='grey-9'>
                            
                                        <span class='textnumber text-grey-2'>0 *</span>
                                </q-badge>
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>80 - 100</span>
                                </q-badge>                                  
                                </div>

                                <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                    <span class='text-subtitle2 text-grey-4'>
                                    <span class='text-grey-10'>-</span>#recording <br>
                                    <span class='text-grey-10'>-</span>#live
                                    </span>                                
                            </div>
                            

                            <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Speechiness</span></q-badge>
                            <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>0 *</span>
                                </q-badge>
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>70 - 100</span>
                                </q-badge>                                  
                                </div>    
                                
                                <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                    <span class='text-subtitle2 text-grey-4'>
                                    <span class='text-grey-10'>-</span>#music<br>
                                    <span class='text-grey-10'>-</span>#speech
                                    </span>                                
                            </div>
                            
                            
                            <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Valence</span></q-badge>
                            <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>0 - 15</span>
                                </q-badge>
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>16 - 84</span>
                                </q-badge>  
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>85 - 100</span>
                                </q-badge>
                                </div>

                                <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                    <span class='text-subtitle2 text-grey-4'>
                                    <span class='text-grey-10'>-</span>#negative <br>
                                    <span class='text-grey-10'>-</span>#balanced <br>
                                    <span class='text-grey-10'>-</span>#positive
                                    </span>                                
                            </div>

                        <div class='col-1 text-primary text-bold q-mt-lg text-right' style='line-height: 24px'><q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Popularity</span></q-badge>
                            <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>0 *</span>
                                </q-badge>
                                    <br>
                                <q-badge color='grey-9'>
                                        <span class='textnumber text-grey-2'>80 - 100</span>
                                </q-badge>  
                                    <br>                                
                                </div>

                                <div class='col-2 q-mt-lg text-subtitle3 text-grey-4 q-pl-sm' style='line-height: 24px'>
                                <div class='q-pl-xs text-grey-6'>Threshold default</div>
                                    <span class='text-subtitle2 text-grey-4'>
                                        <span class='text-grey-10'>-</span>#unpopular <br>
                                        <span class='text-grey-10'>-</span>#popular
                                    </span>                                
                            </div>

                        </div>
                        </div>
                            <div class='q-pb-xs text-subtitle3 q-my-md text-grey-5 text-center' style='line-height: 36px'>
                                <template v-if='locale !== "pt-BR"'>When threshold is <q-badge color='grey-9'><span class='textnumber text-grey-2'>0 *</span></q-badge>&nbsp; it won't write the Prominent tag</template>
                                <template v-else>Quando o limite for <q-badge color='grey-9'><span class='textnumber text-grey-2'>0 *</span></q-badge>&nbsp; a tag proeminente não será gravada</template>
                            </div>
                        
                        <div class='bg-darker text-subtitle2 text-grey-6 q-px-md q-py-md q-my-md text-center text-caption'>
                            <DJAppIcons></DJAppIcons>                                                                           
                        </div>
                        <div class='text-subtitle3 text-grey-5 text-center text-caption' style='line-height: 24px'>
                            <template v-if='locale !== "pt-BR"'>
                            Which tag frames can be read by your DJ app?<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> on the icon of the app above<br>
                            Also shows you recommended tags to use
                            </template>
                            <template v-else>
                            Quais campos de tag seu app de DJ consegue ler?<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> no ícone do app acima<br>
                            Também mostra as tags recomendadas para usar
                            </template>
                        </div>
                    </div>

                </q-card-section>
            </div>


            <!-- Quicktag -->
            <div v-if='route == "quicktag"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Quick Tag' : 'Getting started with Quick Tag' }}</div>
                    <div class='q-mt-xs text-center'>
                    <q-badge color='primary'>
                        <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                    </q-badge>
                    </div>    

                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Manually tag your local audio files quickly, based on <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Energy</span></q-badge> , 
                            <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge>
                                & other characteristics you defined. <br> Key bind compatible for quick access.<br>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>How does it work?</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Set the path to a folder with tracks you like to quick tag - or drag & drop playlist.<br>
                            Predefine <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Energy</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge> , <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge> & other characteristics. <br>
                            Decide in which tag you want them to write, so you are able to read them out in your favorite DJ software. <br>
                            Key bind them for quick access. Skip through a track to determine the mentioned elements. <br>
                            Hit the <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>keys</span></q-badge> on your keyboard. Or <q-icon name='mdi-cursor-default-outline'></q-icon> &<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span><br>   
                        </div>                        
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%; margin-top: -1px;'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Step-by-step guide</div>
                        <div class='col-10 q-mt-lg q-mb-xs text-subtitle2 text-grey-4' style='line-height: 24px'>  
                            <span class='text-number text-bold text-grey-6'>1. <span class='text-number text-bold text-grey-10'>.</span></span><span><span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> the settings <q-icon name='mdi-cog'></q-icon> icon</span> <br>
                            <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>Set path to a folder which you like to quick tag - or drag & drop playlist</span> <br>
                            <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>Predefine energy level to write to either <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Rating</span></q-badge> or a different tag frame as symbol, like *'s</span> <br>
                            <span class='text-number text-bold text-grey-6'>4. </span><span class='q-pl-sm'>Predefine <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge> & assign a color, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge> & other characteristics</span> <br>
                            <span class='text-number text-bold text-grey-6'>5. </span><span class='q-pl-sm'>Key bind them all to a character on your keyboard for quick access</span> <br>
                            <span class='text-number text-bold text-grey-6'>6. </span><span class='q-pl-sm'>Decide where you want all the above data written to</span> <br>
                            <span class='text-number text-bold text-grey-6'>7. </span><span class='q-pl-sm'>Hit <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>spacebar</span></q-badge> to play/pause a track - skip through it using the arrow  keys <q-icon name='mdi-arrow-left'></q-icon> <q-icon name='mdi-arrow-right'></q-icon> on your keyboard</span> <br>
                            <span class='text-number text-bold text-grey-6'>8. </span><span class='q-pl-sm'>Tag ‘em quickly using the keyboard <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>key</span></q-badge> binds. Or <q-icon name='mdi-cursor-default-outline'></q-icon> &<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span></span><br>
                        </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Tagueie manualmente suas faixas locais rapidamente com base em <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Energia</span></q-badge>, 
                            <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge>, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gênero</span></q-badge>
                                e outras características definidas por você. <br> Compatível com atalhos de teclado.<br>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Como funciona?</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Defina a pasta com as faixas para taguear — ou arraste uma playlist.<br>
                            Pré-defina <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Energia</span></q-badge>, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge>, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gênero</span></q-badge> e outras características. <br>
                            Escolha em qual tag gravar cada item para lê-los no seu software de DJ favorito. <br>
                            Configure atalhos de teclado para acesso rápido e avance pela faixa para classificar. <br>
                            Pressione as <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>teclas</span></q-badge> no teclado ou <q-icon name='mdi-cursor-default-outline'></q-icon> &<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span><br>   
                        </div>                        
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%; margin-top: -1px;'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Passo a passo</div>
                        <div class='col-10 q-mt-lg q-mb-xs text-subtitle2 text-grey-4' style='line-height: 24px'>  
                            <span class='text-number text-bold text-grey-6'>1. <span class='text-number text-bold text-grey-10'>.</span></span><span><span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> no ícone de configurações <q-icon name='mdi-cog'></q-icon></span> <br>
                            <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>Defina a pasta de músicas — ou arraste uma playlist</span> <br>
                            <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>Configure o nível de energia para gravar em <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Rating</span></q-badge> ou outro campo como símbolo (ex: *)</span> <br>
                            <span class='text-number text-bold text-grey-6'>4. </span><span class='q-pl-sm'>Defina <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge> (e cor), <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Gênero</span></q-badge> e tags personalizadas</span> <br>
                            <span class='text-number text-bold text-grey-6'>5. </span><span class='q-pl-sm'>Vincule atalhos de teclado para acesso rápido</span> <br>
                            <span class='text-number text-bold text-grey-6'>6. </span><span class='q-pl-sm'>Escolha onde cada informação será gravada</span> <br>
                            <span class='text-number text-bold text-grey-6'>7. </span><span class='q-pl-sm'>Pressione <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>espaço</span></q-badge> para tocar/pausar e use as setas <q-icon name='mdi-arrow-left'></q-icon> <q-icon name='mdi-arrow-right'></q-icon> para avançar</span> <br>
                            <span class='text-number text-bold text-grey-6'>8. </span><span class='q-pl-sm'>Tagueie rapidamente usando os <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>atalhos</span></q-badge> ou <q-icon name='mdi-cursor-default-outline'></q-icon> &<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span></span><br>
                        </div>
                        </div>
                        </template>
                        
                    </div>

                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md' style='line-height: 24px'>Energy</div>
                        <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>  
                            Tag energy level using stars <q-icon name='mdi-star'></q-icon>.<br>
                            Some DJ software can’t read out the <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Rating</span></q-badge> tag, or simply don’t have the ability to show it. <br>
                            Then you can alternatively set the output to ‘symbol’ instead. Predefine the symbol (a * for example)<br>
                            Also predefine where to write the energy rating by selecting a proper tag frame. <br>                            
                        </div>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px'>Mood</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Predefine your moods & additionally color code them. Use key bindings for quick access. <br>
                            For inspiration what moods you could use, see this <span class='clickable doc-link' @click='$1t.url(moodOverview)'>Moods & other characteristics overview </span> <br>
                            Since the native <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge> tag isn’t read by any DJ software, we need to write it elsewhere. <br>                            
                        </div>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px'>Genre</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            If the genre stated in the original <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge> tag of your tracks, or the ones fetched with <span class='text-subtitle3 text-bold'>AUTO TAG</span> are still not to your liking, <br>
                            predefine them in settings <q-icon name='mdi-cog' class='q-mb-xs'></q-icon> > <span class='text-subtitle3 text-bold'>QUICK TAG</span>.<br>
                                                        
                            <span class='text-subtitle2 text-grey-4'> Tip: When keybinding, use <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>SHIFT</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>CHARACTER</span></q-badge> for a genre. This way you can keep a <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>CHARACTER</span></q-badge> for moods</span>
                        </div>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px; margin-top: 21px;'>Custom</div>
                        <div class='col-10 q-mb-md q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px; margin-top: 21px;'>
                            Whatever you want! Focus on different elements like vibe, instruments, vocals, time to play or situation, etc.
                        </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-6 q-px-md q-py-md q-my-md text-center'>
                            <DJAppIcons></DJAppIcons>                                                                           
                        </div>
                        <div class='text-subtitle3 text-grey-5 text-center text-caption' style='line-height: 24px'>
                            Which tag frames can be read by your DJ app?<span class='text-grey-6 keybind-icon text-caption text-bold'>CLICK</span> on the icon of the app above<br>
                            Also shows you recommended tags to use
                            </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md' style='line-height: 24px'>Energia</div>
                        <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>  
                            Tagueie o nível de energia usando estrelas <q-icon name='mdi-star'></q-icon>.<br>
                            Alguns softwares de DJ não leem a tag <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Rating</span></q-badge> ou não conseguem exibi-la.<br>
                            Nesse caso, você pode definir a saída como "símbolo" (ex: *) e escolher o campo de tag desejado.
                        </div>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px'>Mood</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Pré-defina seus moods e associe cores e atalhos para acesso rápido.<br>
                            Para inspiração, veja esta <span class='clickable doc-link' @click='$1t.url(moodOverview)'>visão geral de Moods e características</span>.<br>
                            Como a tag nativa <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Mood</span></q-badge> não é lida pela maioria dos apps de DJ, grave-a em outro campo.<br>
                        </div>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px'>Gênero</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Se o gênero original na tag <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Genre</span></q-badge> ou o obtido pelo <span class='text-subtitle3 text-bold'>AUTO TAG</span> não estiver do seu agrado,<br>
                            pré-defina seus gêneros em configurações <q-icon name='mdi-cog' class='q-mb-xs'></q-icon> > <span class='text-subtitle3 text-bold'>QUICK TAG</span>.<br>
                            <span class='text-subtitle2 text-grey-4'> Dica: use <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>SHIFT</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>TECLA</span></q-badge> para gêneros e deixe a <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>TECLA</span></q-badge> simples para moods</span>
                        </div>
                        </div>
                        <div class='row' style='width: 93%; margin-left:7%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px; margin-top: 21px;'>Personalizado</div>
                        <div class='col-10 q-mb-md q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px; margin-top: 21px;'>
                            O que você quiser! Foque em clima, instrumentos, vocais, momento do set, situação, etc.
                        </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-6 q-px-md q-py-md q-my-md text-center'>
                            <DJAppIcons></DJAppIcons>                                                                           
                        </div>
                        <div class='text-subtitle3 text-grey-5 text-center text-caption' style='line-height: 24px'>
                            Quais campos de tag seu app de DJ consegue ler?<span class='text-grey-6 keybind-icon text-caption text-bold'>CLIQUE</span> no ícone do app acima<br>
                            Também mostra as tags recomendadas para usar
                        </div>
                        </template>
                                                
                    </div>

                </q-card-section>
            </div>

            <!-- Renamer -->
            <div v-if='route == "renamer"'>
                <q-card-section class='q-pa-lg'>
                    
                    <div class='row'>
                        
                        <!-- List of all things -->
                        <div class='col-3' style='overflow-y: scroll;'>
                            <div style='height: 500px;'>
                                <div class='text-h6 q-py-sm clickable' @click='renamerDoc = null' :class='{"text-primary": !renamerDoc, "text-grey-4": renamerDoc}'>Auto Rename</div>

                                <div class='text-h6 text-grey-4 q-py-sm'>{{ locale === 'pt-BR' ? 'Variáveis' : 'Variables' }}</div>
                                <div v-for='(v, i) in $1t.info.value.renamerDocs.variables' :key='"RDV"+i' class='renamer-doc-token'  @click='renamerDoc = v'>
                                    <RenamerTokenName :token='v' :class='{"text-primary": renamerDoc == v}'></RenamerTokenName>
                                </div>
        
                                <div class='q-my-md'></div>
        
                                <div class='text-h6 text-grey-4 q-py-sm'>{{ locale === 'pt-BR' ? 'Propriedades' : 'Properties' }}</div>
                                <div v-for='(v, i) in $1t.info.value.renamerDocs.properties' :key='"RDP"+i' class='renamer-doc-token'  @click='renamerDoc = v'>
                                    <RenamerTokenName :token='v' :class='{"text-primary": renamerDoc == v}'></RenamerTokenName>
                                </div>
        
                                <div class='q-my-md'></div>
        
                                <div class='text-h6 text-grey-4 q-py-sm'>{{ locale === 'pt-BR' ? 'Funções' : 'Functions' }}</div>
                                <div v-for='(v, i) in $1t.info.value.renamerDocs.functions' :key='"RDF"+i' class='renamer-doc-token'  @click='renamerDoc = v'>
                                    <RenamerTokenName :token='v' :type='false' :class='{"text-primary": renamerDoc == v}'></RenamerTokenName>
                                </div>
                            </div>
                        </div>

                        <!-- Docs -->
                        <div class='col-9 q-pl-xl'>
                            
                            <!-- Not selected -->
                            <div v-if='!renamerDoc' class='text-center'>
                            
                                <div class='q-mt-md text-subtitle2 text-center text-primary text-bold text-uppercase'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Auto Rename' : 'Getting started with Auto Rename' }}</div>
                                <div class='q-mt-xs text-center'>
                                    <q-badge color='primary'>
                                        <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                                    </q-badge>
                                </div>      

                                <template v-if='locale !== "pt-BR"'>
                                <div class='text-grey-4 q-mt-md text-center' style='line-height: 24px'></div>
                                <div class='q-my-sm text-grey-4'>
                                    Automatically rename your files based on tags.<br>
                                    The template string defines the format scheme of the new filename.<br>
                                </div>

                                <div>
                                    <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Dynamic content</div>
                                    <div class='text-grey-4'>
                                        The template string describes the filename scheme for the rename operation based on the tag information.<br>
                                        For example, you can use the following variables:
                                    </div>
    
                                    <div class='q-mt-sm' style="padding-left: 100px;">
                                        <div style='width: 240px; margin: auto;' class='row'>
                                            <div class='col-4 text-left text-grey-4'>
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">artist</span><span class="__renamer_syntax_operator">%</span><br>
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">album</span><span class="__renamer_syntax_operator">%</span><br>                                                
                                            </div>
                                            <div class='col-4 text-left text-grey-4'>                                              
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">title</span><span class="__renamer_syntax_operator">%</span><br>
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">track</span><span class="__renamer_syntax_operator">%</span><br>
                                            </div>                                            
                                        </div>
                                    </div>
                                </div>

                                <div class='q-my-sm text-grey-4'>
                                    Any other variable that is not listed here, you can look up at the left section for a full overview.
                                    Also shows you some typical functions that can be used based on so called regex expressions.
                                </div>    

                                <div class='q-my-sm'>
                                    <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Static content</div>
                                    <div class='text-grey-4'>
                                        Basically any you would like to add to your filenames.
                                        Just add it outside the <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">variable</span><span class="__renamer_syntax_operator">%</span>
                                        
                                    </div>
                                </div>

                                <div>
                                    <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Examples</div>
                                    <HelpRenamerExamples></HelpRenamerExamples>
                                </div>

                                <div class='bg-darker text-subtitle2 text-grey-5 q-py-sm q-my-md text-center' style='line-height: 24px'>
                                    Use &nbsp;<q-badge outline color='grey-5'><span class='text-grey-4'>/</span></q-badge>&nbsp; to define a folder <span class='text-subtitle3 text-grey-5'>(this applies to Windows/macOS/Linux).</span>
                                </div>
                                </template>
                                <template v-else>
                                <div class='text-grey-4 q-mt-md text-center' style='line-height: 24px'></div>
                                <div class='q-my-sm text-grey-4'>
                                    Renomeie seus arquivos automaticamente com base nas tags.<br>
                                    O modelo (template) define o formato do novo nome de arquivo.<br>
                                </div>

                                <div>
                                    <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Conteúdo dinâmico</div>
                                    <div class='text-grey-4'>
                                        O modelo descreve o esquema do nome de arquivo a partir das informações das tags.<br>
                                        Por exemplo, você pode usar as seguintes variáveis:
                                    </div>
    
                                    <div class='q-mt-sm' style="padding-left: 100px;">
                                        <div style='width: 240px; margin: auto;' class='row'>
                                            <div class='col-4 text-left text-grey-4'>
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">artist</span><span class="__renamer_syntax_operator">%</span><br>
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">album</span><span class="__renamer_syntax_operator">%</span><br>                                                
                                            </div>
                                            <div class='col-4 text-left text-grey-4'>                                              
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">title</span><span class="__renamer_syntax_operator">%</span><br>
                                                <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">track</span><span class="__renamer_syntax_operator">%</span><br>
                                            </div>                                            
                                        </div>
                                    </div>
                                </div>

                                <div class='q-my-sm text-grey-4'>
                                    Qualquer outra variável não listada aqui pode ser consultada na barra lateral à esquerda.
                                    Ela também mostra funções úteis que podem ser aplicadas com expressões regulares.
                                </div>    

                                <div class='q-my-sm'>
                                    <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Conteúdo estático</div>
                                    <div class='text-grey-4'>
                                        Qualquer texto fixo que você queira incluir no nome do arquivo.
                                        Basta adicioná-lo fora de <span class="__renamer_syntax_operator">%</span><span class="__renamer_syntax_variable">variável</span><span class="__renamer_syntax_operator">%</span>
                                    </div>
                                </div>

                                <div>
                                    <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Exemplos</div>
                                    <HelpRenamerExamples></HelpRenamerExamples>
                                </div>

                                <div class='bg-darker text-subtitle2 text-grey-5 q-py-sm q-my-md text-center' style='line-height: 24px'>
                                    Use &nbsp;<q-badge outline color='grey-5'><span class='text-grey-4'>/</span></q-badge>&nbsp; para definir uma pasta <span class='text-subtitle3 text-grey-5'>(funciona em Windows/macOS/Linux).</span>
                                </div>
                                </template>
                                
                            </div>

                            <!-- Selected -->
                            <div v-if='renamerDoc'>
                                <RenamerTokenName :token='renamerDoc' class='text-h5'></RenamerTokenName>
                                <br>
                                <div class='text-caption q-mt-sm q-mb-md'>{{renamerDoc.kind.toUpperCase()}}</div>
                                <div style='font-size: 120%;'>
                                    <div v-html='renamerDoc.doc'></div>
                                </div>
                            </div>
                        </div>
                    </div>


                </q-card-section>
            </div>

            <!-- Loudness -->
            <div v-if='route == "loudness"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com Loudness' : 'Getting started with Loudness' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>

                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Measure integrated loudness (<q-badge outline color='primary'><span class='text-uppercase text-grey-3'>EBU R128 / ITU-R BS.1770</span></q-badge>), true peak and dynamic range, write <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ReplayGain</span></q-badge> tags, or normalize audio volume directly.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Target Loudness</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Choose a standard target or enter any custom LUFS value:<br>
                                <q-badge color='grey-9'><span class='text-grey-2'>-18 LUFS</span></q-badge> ReplayGain 2.0 &nbsp;·&nbsp;
                                <q-badge color='grey-9'><span class='text-grey-2'>-23 LUFS</span></q-badge> EBU R128 &nbsp;·&nbsp;
                                <q-badge color='grey-9'><span class='text-grey-2'>-14 LUFS</span></q-badge> Streaming
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Gain Modes</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track</span></q-badge> calculates gain individually per track.<br>
                                <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Album (folder)</span></q-badge> treats each folder as one album, preserving relative volume differences between tracks.<br>
                                <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Track + Album</span></q-badge> calculates and writes both sets of tags.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Options</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <b>Prevent clipping (true peak):</b> caps positive gain so peaks never exceed 0 dBTP.<br>
                                <b>Skip already tagged:</b> skips files that already have ReplayGain tags.<br>
                                <b>Analyze only (dry run):</b> measures loudness and shows results without writing tags or modifying audio.
                            </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>
                            Writes <span class='monospace text-grey-3'>REPLAYGAIN_TRACK/ALBUM_GAIN/PEAK</span> tags (and <span class='monospace text-grey-3'>R128_*</span> header/tags for Opus).
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Meça o loudness integrado (<q-badge outline color='primary'><span class='text-uppercase text-grey-3'>EBU R128 / ITU-R BS.1770</span></q-badge>), true peak e faixa dinâmica, grave tags <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>ReplayGain</span></q-badge> ou normalize o volume do áudio diretamente.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Loudness Alvo</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Escolha um padrão ou informe qualquer valor em LUFS:<br>
                                <q-badge color='grey-9'><span class='text-grey-2'>-18 LUFS</span></q-badge> ReplayGain 2.0 &nbsp;·&nbsp;
                                <q-badge color='grey-9'><span class='text-grey-2'>-23 LUFS</span></q-badge> EBU R128 &nbsp;·&nbsp;
                                <q-badge color='grey-9'><span class='text-grey-2'>-14 LUFS</span></q-badge> Streaming
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Modos de Ganho</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Faixa</span></q-badge> calcula o ganho individualmente para cada música.<br>
                                <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Álbum (pasta)</span></q-badge> trata cada pasta como um álbum, preservando as diferenças relativas de volume entre as faixas.<br>
                                <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Faixa + Álbum</span></q-badge> calcula e grava ambos os conjuntos de tags.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Opções</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <b>Evitar clipping (true peak):</b> limita o ganho positivo para que os picos não ultrapassem 0 dBTP.<br>
                                <b>Pular já tagueadas:</b> ignora arquivos que já possuem tags ReplayGain.<br>
                                <b>Apenas analisar:</b> mede o loudness e exibe os resultados sem gravar tags nem alterar o áudio.
                            </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>
                            Grava tags <span class='monospace text-grey-3'>REPLAYGAIN_TRACK/ALBUM_GAIN/PEAK</span> (e <span class='monospace text-grey-3'>R128_*</span> para Opus).
                        </div>
                        </template>
                    </div>

                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Change Volume</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Besides writing ReplayGain tags, you can apply the gain directly to the audio files so every player and DJ app plays them at the target loudness.<br>
                                <b>Formats:</b> MP3 is adjusted losslessly in 1.5 dB steps; WAV / AIFF / FLAC precisely; Opus via header gain; M4A and OGG Vorbis receive tags only.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Backup</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Keep <b>Backup originals first</b> enabled to copy original files into <span class='monospace text-grey-3'>_onetagger_backup</span> inside the selected folder before modifying audio. Without backup, audio changes cannot be undone.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Results Table</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <b>Loudness (LUFS):</b> integrated loudness &nbsp;·&nbsp;
                                <b>Range (LU):</b> loudness range &nbsp;·&nbsp;
                                <b>True peak (dBTP):</b> highlighted in red if above 0 dBTP &nbsp;·&nbsp;
                                <b>Track / Album gain (dB):</b> teal for cut, amber for boost.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Alterar Volume</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Além de gravar tags ReplayGain, você pode aplicar o ganho diretamente aos arquivos de áudio para que qualquer player ou software de DJ reproduza no volume alvo.<br>
                                <b>Formatos:</b> MP3 é ajustado sem perdas em passos de 1,5 dB; WAV / AIFF / FLAC com precisão; Opus pelo ganho de cabeçalho; M4A e OGG Vorbis recebem apenas tags.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Backup</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Mantenha <b>Fazer backup dos originais antes</b> ativado para copiar os arquivos originais para <span class='monospace text-grey-3'>_onetagger_backup</span> dentro da pasta selecionada antes de alterar o áudio. Sem backup, a alteração não pode ser desfeita.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tabela de Resultados</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <b>Loudness (LUFS):</b> loudness integrado &nbsp;·&nbsp;
                                <b>Faixa (LU):</b> faixa dinâmica &nbsp;·&nbsp;
                                <b>True peak (dBTP):</b> destacado em vermelho se acima de 0 dBTP &nbsp;·&nbsp;
                                <b>Ganho faixa / álbum (dB):</b> verde para redução, âmbar para aumento.
                            </div>
                        </div>
                        </template>
                    </div>
                </q-card-section>
            </div>

            <!-- Edit -->
            <div v-if='route == "edit"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Edit' : 'Getting started with Edit' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>

                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Non-destructive audio editor for DJs and producers: inspect waveforms, trim/cut/fade, loop, adjust gain/normalize, and export with metadata preserved.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Loading & Playback</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Open an audio file directly or right-click any track in <b>Quick Tag</b> &rarr; <b>Open in Edit</b>.<br>
                                Use <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Space</span></q-badge> to play/pause, zoom in/out on the waveform, drag to select a region, and toggle loop playback on the active selection.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Editing Tools</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Select any region on the waveform to <b>Cut</b>, <b>Copy</b>, <b>Paste</b>, <b>Trim</b>, <b>Silence</b>, <b>Fade In / Out</b>, <b>Normalize</b>, or adjust <b>Gain / Volume</b>.<br>
                                Full <b>Undo / Redo</b> history lets you experiment safely before saving or exporting.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tempo & Pitch</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Audition playback speed/pitch changes, inspect BPM/beatgrid markers, and fine-tune intro/outro edit points for DJ sets.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Editor de áudio para DJs e produtores: visualize a forma de onda, corte, faça fade, loop, normalize o volume e exporte preservando os metadados.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Abrir e Reproduzir</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Abra um arquivo diretamente ou clique com o botão direito em uma faixa no <b>Quick Tag</b> &rarr; <b>Abrir no Edit</b>.<br>
                                Use <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Espaço</span></q-badge> para tocar/pausar, dê zoom na forma de onda, arraste para selecionar um trecho e ative o loop na seleção.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Ferramentas de Edição</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Selecione qualquer trecho da onda para <b>Cortar</b>, <b>Copiar</b>, <b>Colar</b>, <b>Aparar (Trim)</b>, <b>Silenciar</b>, aplicar <b>Fade In / Out</b>, <b>Normalizar</b> ou ajustar <b>Ganho / Volume</b>.<br>
                                O histórico completo de <b>Desfazer / Refazer</b> permite testar alterações com segurança antes de salvar.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tempo e Pitch</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Teste alterações de velocidade/pitch na reprodução, visualize marcações de BPM/grid e ajuste pontos de entrada e saída para seus sets de DJ.
                            </div>
                        </div>
                        </template>
                    </div>

                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Stems & FX</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Use the <b>Stems</b> panel to isolate or rebalance <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Vocals</span></q-badge>, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Drums</span></q-badge>, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Bass</span></q-badge> and <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Other</span></q-badge>, or apply EQ and mastering effects to shape your edit.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Export & Save</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Save over the original file or export to a new file in formats such as <b>MP3</b>, <b>WAV</b>, <b>FLAC</b>, <b>AIFF</b>, <b>M4A</b>, or <b>Opus</b>. Existing tags and album art are preserved automatically on export.
                            </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-my-lg q-py-md text-center' style='line-height: 24px'>
                            Tip: Use <b>View Spectrogram</b> from Quick Tag or the waveform view to check audio quality and frequency cutoff before exporting.
                        </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Stems e Efeitos</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Use o painel de <b>Stems</b> para isolar ou reequilibrar <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Vocais</span></q-badge>, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Bateria</span></q-badge>, <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Baixo</span></q-badge> e <q-badge outline color='primary'><span class='text-uppercase text-grey-3'>Outros</span></q-badge>, ou aplique EQ e efeitos de masterização ao seu edit.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Exportar e Salvar</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Salve por cima do arquivo original ou exporte para um novo arquivo em formatos como <b>MP3</b>, <b>WAV</b>, <b>FLAC</b>, <b>AIFF</b>, <b>M4A</b> ou <b>Opus</b>. As tags e a capa do álbum são preservadas automaticamente.
                            </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-my-lg q-py-md text-center' style='line-height: 24px'>
                            Dica: Use <b>Ver Espectrograma</b> no Quick Tag para conferir a qualidade real e o corte de frequência antes de exportar.
                        </div>
                        </template>
                    </div>

                    <!-- Page 3: Shortcuts -->
                    <div v-if='page == 2'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Transport & View</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 26px'>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Space</span></q-badge> Play / Pause &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>0 / Home</span></q-badge> Stop / Return to start &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + L</span></q-badge> Loop<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>+ / -</span></q-badge> Zoom In / Out &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>W</span></q-badge> Fit Arrangement &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>K</span></q-badge> Metronome
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Editing</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 26px'>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + A</span></q-badge> Select All &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + E</span></q-badge> Split &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + D</span></q-badge> Duplicate<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + C / X / V</span></q-badge> Copy / Cut / Paste &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + Z / Shift+Z</span></q-badge> Undo / Redo &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Del / Esc</span></q-badge> Delete / Clear
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tracks & Grid</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 26px'>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + T</span></q-badge> New Track &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>M / S</span></q-badge> Mute / Solo active track<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + 1 / 2</span></q-badge> Narrow / Widen Grid &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + 4</span></q-badge> Snap to Grid<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + S</span></q-badge> Save Project &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + Shift + R</span></q-badge> Export
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Transporte e Zoom</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 26px'>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Espaço</span></q-badge> Tocar / Pausar &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>0 / Home</span></q-badge> Parar / Voltar ao início &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + L</span></q-badge> Loop<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>+ / -</span></q-badge> Aumentar / Diminuir Zoom &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>W</span></q-badge> Ajustar à tela &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>K</span></q-badge> Metrônomo
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Edição</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 26px'>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + A</span></q-badge> Selecionar Tudo &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + E</span></q-badge> Dividir &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + D</span></q-badge> Duplicar<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + C / X / V</span></q-badge> Copiar / Recortar / Colar &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + Z / Shift+Z</span></q-badge> Desfazer / Refazer &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Del / Esc</span></q-badge> Excluir / Limpar seleção
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Faixas e Grid</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 26px'>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + T</span></q-badge> Nova Faixa &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>M / S</span></q-badge> Mudo / Solo da faixa ativa<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + 1 / 2</span></q-badge> Diminuir / Aumentar Grid &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + 4</span></q-badge> Alinhar ao Grid (Snap)<br>
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + S</span></q-badge> Salvar Projeto &nbsp;&nbsp;
                                <q-badge outline color='grey-8'><span class='text-grey-3'>Cmd/Ctrl + Shift + R</span></q-badge> Exportar
                            </div>
                        </div>
                        </template>
                    </div>
                </q-card-section>
            </div>

            <!-- Stream -->
            <div v-if='route == "stream"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Stream' : 'Getting started with Stream' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>

                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Browse your streaming libraries, search tracks or paste URLs across <b>Spotify</b>, <b>TIDAL</b>, <b>SoundCloud</b>, <b>Bandcamp</b> and <b>YouTube</b>, and cross-check tracks between platforms.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Connections</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <b>Spotify & TIDAL:</b> follow the on-screen step-by-step guide to connect your account.<br>
                                <b>SoundCloud & Bandcamp:</b> work immediately with no login or credentials required.<br>
                                <b>YouTube:</b> works out of the box, or optionally add a YouTube Data API v3 key for official API search.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Search & URLs</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Type a track, artist, or album in the left search bar, or paste a direct platform URL (track, album, playlist, artist, or private SoundCloud share link) and press <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Enter</span></q-badge>.
                            </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-my-lg q-py-md text-center' style='line-height: 24px'>
                            All credentials and tokens are stored locally on your computer in <span class='monospace text-grey-3'>stream.json</span>.
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Navegue pelas suas bibliotecas de streaming, pesquise faixas ou cole links do <b>Spotify</b>, <b>TIDAL</b>, <b>SoundCloud</b>, <b>Bandcamp</b> e <b>YouTube</b>, e compare faixas entre plataformas.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Conexões</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <b>Spotify e TIDAL:</b> siga o guia passo a passo exibido na tela para conectar sua conta.<br>
                                <b>SoundCloud e Bandcamp:</b> funcionam imediatamente sem necessidade de login ou credenciais.<br>
                                <b>YouTube:</b> já funciona sem chave, ou opcionalmente informe uma chave da YouTube Data API v3.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Busca e Links</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Digite uma música, artista ou álbum na barra lateral esquerda, ou cole uma URL direta da plataforma (faixa, álbum, playlist, artista ou link privado do SoundCloud) e pressione <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Enter</span></q-badge>.
                            </div>
                        </div>
                        <div class='bg-darker text-subtitle2 text-grey-5 q-my-lg q-py-md text-center' style='line-height: 24px'>
                            Todas as credenciais e tokens ficam salvos apenas localmente no seu computador em <span class='monospace text-grey-3'>stream.json</span>.
                        </div>
                        </template>
                    </div>

                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Cross-Matching</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Click <q-icon name='mdi-magnify-scan' class='text-primary'></q-icon> on any track — or select target platforms at the top right and click <b>Check all</b> — to find matching tracks across other connected platforms.<br>
                                <q-badge color='primary' text-color='black'>ISRC</q-badge> matches are exact recording matches; <q-badge color='amber-4' text-color='black'>Name · %</q-badge> matches compare title, artist and duration.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Playback & Quality</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Double-click a track or click its cover art to play it in the built-in player dock. For <b>TIDAL</b>, switch between <b>LOSSLESS (FLAC)</b> and <b>HIGH (320 kbps AAC)</b> in the gear menu <q-icon name='mdi-cog-outline'></q-icon>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Downloads</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Click the download <q-icon name='mdi-download'></q-icon> icon on a track to save the audio into your configured WaxLab DJ Downloads folder (accessible under the <b>WaxLab DJ</b> section in Quick Tag's file browser).
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>Comparação Cruzada</div>
                            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Clique em <q-icon name='mdi-magnify-scan' class='text-primary'></q-icon> em qualquer faixa — ou selecione as plataformas no topo direito e clique em <b>Verificar tudo</b> — para localizar a faixa nas outras plataformas conectadas.<br>
                                Correspondências por <q-badge color='primary' text-color='black'>ISRC</q-badge> são exatas; <q-badge color='amber-4' text-color='black'>Nome · %</q-badge> compara título, artista e duração.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Reprodução e Qualidade</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Dê duplo clique em uma faixa ou clique na capa para reproduzir no player integrado. No <b>TIDAL</b>, alterne entre <b>LOSSLESS (FLAC)</b> e <b>HIGH (320 kbps AAC)</b> no menu de engrenagem <q-icon name='mdi-cog-outline'></q-icon>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Downloads</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Clique no ícone de download <q-icon name='mdi-download'></q-icon> em uma faixa para salvar o áudio na pasta de Downloads do WaxLab DJ (acessível na seção <b>WaxLab DJ</b> do explorador de arquivos do Quick Tag).
                            </div>
                        </div>
                        </template>
                    </div>
                </q-card-section>
            </div>

            <!-- Converter -->
            <div v-if='route == "converter"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Conversor' : 'Getting started with Converter' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>1 / 1</span>
                        </q-badge>
                    </div>

                    <template v-if='locale !== "pt-BR"'>
                    <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                        Batch convert audio files between formats using <b>FFmpeg</b> while preserving tags and album artwork.
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Formats</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Supports <q-badge outline color='primary'><span class='text-grey-3'>MP3 (320 / 256 / 192 / V0)</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>FLAC</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>WAV / AIFF (16 & 24-bit)</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>M4A AAC</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>OGG</span></q-badge> and
                            <q-badge outline color='primary'><span class='text-grey-3'>Opus</span></q-badge>.
                        </div>
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Profiles & Options</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Configure <b>Sample Rate</b> (44.1 / 48 / 96 kHz), <b>Channels</b> (Stereo / Mono), optional <b>Output Folder</b>, <b>Skip same format</b>, and what to do with <b>Original files</b> (Keep, Trash, or Delete).<br>
                            Use saved profiles directly in <b>Quick Tag</b> batch actions.
                        </div>
                    </div>
                    </template>
                    <template v-else>
                    <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                        Converta arquivos de áudio em lote entre formatos usando <b>FFmpeg</b>, preservando todas as tags e a capa do álbum.
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Formatos</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Suporta <q-badge outline color='primary'><span class='text-grey-3'>MP3 (320 / 256 / 192 / V0)</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>FLAC</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>WAV / AIFF (16 & 24-bit)</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>M4A AAC</span></q-badge>,
                            <q-badge outline color='primary'><span class='text-grey-3'>OGG</span></q-badge> e
                            <q-badge outline color='primary'><span class='text-grey-3'>Opus</span></q-badge>.
                        </div>
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Perfis e Opções</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Configure <b>Taxa de amostragem</b> (44.1 / 48 / 96 kHz), <b>Canais</b> (Estéreo / Mono), <b>Pasta de saída</b> opcional, <b>Ignorar mesmo formato</b> e o destino dos <b>Arquivos originais</b> (Manter, Lixeira ou Excluir).<br>
                            Use os perfis salvos diretamente nas ações em massa do <b>Quick Tag</b>.
                        </div>
                    </div>
                    </template>
                </q-card-section>
            </div>

            <!-- Analyzer -->
            <div v-if='route == "analyzer"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Analisar (BPM & Key)' : 'Getting started with Analyzer (BPM & Key)' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>1 / 1</span>
                        </q-badge>
                    </div>

                    <template v-if='locale !== "pt-BR"'>
                    <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                        Detect <b>BPM</b> and musical <b>Key</b> 100% offline using embedded <b>S-KEY AI (ONNX)</b> and multi-band onset analysis.
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Key Detection</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Samples harmonic sections across the track (skipping drum-only intros) and outputs in <b>Camelot</b> (<q-badge color='grey-9'><span class='text-grey-2'>8A / 8B</span></q-badge>), <b>Open Key</b> (<q-badge color='grey-9'><span class='text-grey-2'>1m / 1d</span></q-badge>), or <b>Standard</b> (<q-badge color='grey-9'><span class='text-grey-2'>Am / C</span></q-badge>) notation.
                        </div>
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Options</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Toggle <b>Analyze BPM</b>, <b>Analyze Key</b>, <b>Round BPM</b>, <b>Overwrite existing tags</b>, or <b>Analyze only (dry run)</b>.<br>
                            Also integrated into <b>Quick Tag</b> (batch) and <b>Edit</b> (automatic clip Key &amp; pitch transpose).
                        </div>
                    </div>
                    </template>
                    <template v-else>
                    <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                        Detecte <b>BPM</b> e <b>Tonalidade (Key)</b> 100% offline usando a rede neural embutida <b>S-KEY AI (ONNX)</b> e análise multi-banda.
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Detecção de Tom</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Analisa múltiplos trechos harmônicos da faixa (pulando intros só de bateria) e grava em notação <b>Camelot</b> (<q-badge color='grey-9'><span class='text-grey-2'>8A / 8B</span></q-badge>), <b>Open Key</b> (<q-badge color='grey-9'><span class='text-grey-2'>1m / 1d</span></q-badge>) ou <b>Padrão</b> (<q-badge color='grey-9'><span class='text-grey-2'>Am / C</span></q-badge>).
                        </div>
                    </div>
                    <div class='row' style='width: 92%; margin-left: 6%'>
                        <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Opções</div>
                        <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                            Escolha entre <b>Analisar BPM</b>, <b>Analisar Tom</b>, <b>Arredondar BPM</b>, <b>Sobrescrever tags existentes</b> ou <b>Apenas analisar</b>.<br>
                            Também integrado ao <b>Quick Tag</b> (em massa) e ao <b>Edit</b> (detecção automática de Key e transposição de pitch).
                        </div>
                    </div>
                    </template>
                </q-card-section>
            </div>

            <!-- Explorer -->
            <div v-if='route == "explorer"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-center text-primary text-bold text-uppercase'>
                        {{ locale === 'pt-BR' ? 'Gerenciador de Arquivos (Explorer)' : 'File Manager (Explorer)' }}
                    </div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>

                    <!-- Page 1: Features & SQLite Sync -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                                Manage your music library across internal folders and external drives without leaving WaxLab DJ.<br>
                                Every file operation automatically stays in sync with the SQLite database.
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Tabs &amp; Dual Pane</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Open multiple folder tabs per pane, drag tabs sideways to reorder, and enable <b>Dual Pane</b> in the sidebar to transfer tracks side-by-side between your Mac and external drives.
                                </div>
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Drag &amp; Drop</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Hold and drag files or folders onto any folder, tab, or opposite pane to <b>Move</b>.<br>
                                    Hold <q-badge outline color='primary'>Alt / Option</q-badge> while dropping to <b>Copy</b> instead, or press <q-badge outline color='primary'>Esc</q-badge> to cancel.
                                </div>
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>SQLite Sync</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Moving, renaming, copying, duplicating, or deleting tracks automatically updates <b>library.db</b>, <b>Quick Tag cache</b>, <b>Saved Tracks</b>, and <b>Similarity embeddings</b> without needing to re-analyze.
                                </div>
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>External Drives</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Shows filesystem format (<q-badge color='grey-8'>APFS</q-badge> / <q-badge color='grey-8'>EXFAT</q-badge> / <q-badge color='amber-9'>NTFS · RO</q-badge>) and free/total space. Read-only volumes are clearly flagged.
                                </div>
                            </div>
                        </template>
                        <template v-else>
                            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                                Gerencie suas músicas entre pastas locais e HDs externos sem sair do WaxLab DJ.<br>
                                Todas as alterações de arquivos são sincronizadas automaticamente com o banco SQLite.
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Abas e Painel Duplo</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Abra várias guias por painel, arraste as abas para os lados para reordenar e ative o <b>Painel Duplo</b> na barra lateral para transferir faixas lado a lado entre o Mac e HDs externos.
                                </div>
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Drag &amp; Drop</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Segure e arraste arquivos ou pastas para qualquer pasta, guia ou painel oposto para <b>Mover</b>.<br>
                                    Segure <q-badge outline color='primary'>Alt / Option</q-badge> ao soltar para <b>Copiar</b>, ou pressione <q-badge outline color='primary'>Esc</q-badge> para cancelar.
                                </div>
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>Sync com SQLite</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Mover, renomear, copiar, duplicar ou apagar faixas atualiza automaticamente o <b>library.db</b>, o <b>cache do Quick Tag</b>, as <b>Músicas Salvas</b> e os <b>embeddings de similaridade</b> sem precisar reanalisar.
                                </div>
                            </div>
                            <div class='row' style='width: 92%; margin-left: 6%'>
                                <div class='col-3 text-subtitle2 text-primary text-bold q-mt-lg'>HDs Externos</div>
                                <div class='col-9 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                    Exibe formato (<q-badge color='grey-8'>APFS</q-badge> / <q-badge color='grey-8'>EXFAT</q-badge> / <q-badge color='amber-9'>NTFS · RO</q-badge>) e espaço livre/total. Volumes somente leitura são sinalizados automaticamente.
                                </div>
                            </div>
                        </template>
                    </div>

                    <!-- Page 2: All Keyboard & Mouse Shortcuts -->
                    <div v-if='page == 1'>
                        <div class='text-subtitle2 text-primary text-bold text-center q-mt-md q-mb-sm'>
                            {{ locale === 'pt-BR' ? 'Atalhos de Teclado e Mouse' : 'Keyboard & Mouse Shortcuts' }}
                        </div>
                        <div class='row q-col-gutter-md q-mt-xs' style='width: 94%; margin-left: 3%'>
                            <div class='col-6 text-subtitle2 text-grey-4' style='line-height: 28px'>
                                <div><q-badge outline color='primary'>Ctrl / Cmd + A</q-badge> — {{ locale === 'pt-BR' ? 'Selecionar todos os itens' : 'Select all items' }}</div>
                                <div><q-badge outline color='primary'>Ctrl / Cmd + C</q-badge> — {{ locale === 'pt-BR' ? 'Copiar selecionados' : 'Copy selected' }}</div>
                                <div><q-badge outline color='primary'>Ctrl / Cmd + X</q-badge> — {{ locale === 'pt-BR' ? 'Recortar selecionados' : 'Cut selected' }}</div>
                                <div><q-badge outline color='primary'>Ctrl / Cmd + V</q-badge> — {{ locale === 'pt-BR' ? 'Colar na pasta atual' : 'Paste into current folder' }}</div>
                                <div><q-badge outline color='primary'>Ctrl / Cmd + D</q-badge> — {{ locale === 'pt-BR' ? 'Duplicar selecionados' : 'Duplicate selected' }}</div>
                                <div><q-badge outline color='primary'>F2</q-badge> — {{ locale === 'pt-BR' ? 'Renomear item selecionado' : 'Rename selected item' }}</div>
                                <div><q-badge outline color='primary'>Delete</q-badge> / <q-badge outline color='primary'>Cmd + Backspace</q-badge> — {{ locale === 'pt-BR' ? 'Mover para a Lixeira' : 'Move to Trash' }}</div>
                                <div><q-badge outline color='primary'>Shift + Delete</q-badge> — {{ locale === 'pt-BR' ? 'Apagar permanentemente' : 'Delete permanently' }}</div>
                            </div>
                            <div class='col-6 text-subtitle2 text-grey-4' style='line-height: 28px'>
                                <div><q-badge outline color='primary'>Enter</q-badge> — {{ locale === 'pt-BR' ? 'Abrir pasta / reproduzir música' : 'Open folder / play track' }}</div>
                                <div><q-badge outline color='primary'>Backspace</q-badge> — {{ locale === 'pt-BR' ? 'Voltar no histórico' : 'Go back in history' }}</div>
                                <div><q-badge outline color='primary'>Ctrl / Cmd + T</q-badge> — {{ locale === 'pt-BR' ? 'Abrir nova guia' : 'Open new tab' }}</div>
                                <div><q-badge outline color='primary'>Ctrl / Cmd + W</q-badge> — {{ locale === 'pt-BR' ? 'Fechar guia atual' : 'Close current tab' }}</div>
                                <div><q-badge outline color='primary'>Esc</q-badge> — {{ locale === 'pt-BR' ? 'Cancelar cópia/recorte, arraste ou seleção' : 'Cancel copy/cut, drag, or selection' }}</div>
                                <div><q-badge outline color='primary'>Shift + Click</q-badge> / <q-badge outline color='primary'>Ctrl/Cmd + Click</q-badge> — {{ locale === 'pt-BR' ? 'Seleção múltipla' : 'Multi-select' }}</div>
                                <div><q-badge outline color='primary'>Middle Click</q-badge> — {{ locale === 'pt-BR' ? 'Abrir pasta em nova guia / fechar guia' : 'Open folder in new tab / close tab' }}</div>
                                <div><q-badge outline color='primary'>M</q-badge> — {{ locale === 'pt-BR' ? 'Salvar/remover faixa do player' : 'Save/remove playing track' }}</div>
                            </div>
                        </div>
                    </div>
                </q-card-section>
            </div>

        </q-card>
    </q-dialog>

</div>
</template>

<script lang='ts' setup>
import DJAppIcons from './DJAppIcons.vue';
import RenamerTokenName from './RenamerTokenName.vue';
import HelpRenamerExamples from './HelpRenamerExamples.vue';
import { computed, ref, watch } from 'vue';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { useRoute } from 'vue-router';

const $1t = get1t();
const { locale } = useI18n();
const $route = useRoute();
const show = ref(false);
const page = ref(0);
const renamerDoc = ref<any | undefined>(undefined);
const moodOverview = 'https://docs.google.com/spreadsheets/d/1wYokScjoS5Xb1IvqFMXbSbknrXJ7bySLLihTucOS4qY/edit?usp=sharing';
const isrcWiki = 'https://en.wikipedia.org/wiki/International_Standard_Recording_Code';

// Hide help
function hide() {
    page.value = 0;
    $1t.helpDialog.value.open = false;
    $1t.helpDialog.value.route = undefined;
}

// Global override for homescreen
const route = computed(() => {
    if ($1t.helpDialog.value.route) return $1t.helpDialog.value.route;
    return $route.path?.substring(1)?.split("/")[0];
});

// Get page count
const pages = computed(() => {
    if (route.value == 'renamer' || route.value == 'converter' || route.value == 'analyzer') return 1;
    if (route.value == 'edit') return 3;
    return 2;
});

// Show/Hide help button

const showButton = computed(() => {
    if ($1t.helpDialog.value.open || !route.value || 
            $route.path.includes('/status') || !$1t.settings.value.helpButton) return false;
    return true;
});

let lastWheelAt = 0;
function onHelpWheel(e: WheelEvent) {
    if (pages.value <= 1) return;
    const now = Date.now();
    if (now - lastWheelAt < 220) return;
    const delta = Math.abs(e.deltaX) > Math.abs(e.deltaY) ? e.deltaX : e.deltaY;
    if (Math.abs(delta) < 8) return;
    if (delta > 0 && page.value < pages.value - 1) {
        page.value += 1;
        lastWheelAt = now;
        e.preventDefault();
    } else if (delta < 0 && page.value > 0) {
        page.value -= 1;
        lastWheelAt = now;
        e.preventDefault();
    }
}

// Open/close globally
watch(() => $1t.helpDialog.value.open, () => {
    if ($1t.helpDialog.value.open) {
        show.value = true;
    }
});
</script>

<style>
.help-button-container {
    position: fixed;
    right: -18px;
    top: 50%;
    /* Drawers */
    z-index: 1002;
    transform: rotate(270deg);
}

.help-button {
    opacity: 0.5;
}
.help-button:hover {
    opacity: 0.9;
}

@media screen and (max-width: 1200px) {
    .help-card {
        min-height: 550px;
        width: 80%;
        min-width: 80%;
    }
}
@media screen and (min-width: 1200px) {
    .help-card {
        min-height: 550px;
        min-width: 1000px;
    }
}

.help-page-icon {
    position: absolute !important;
    top: calc(50% - 23px);
    z-index: 1000;
}

.help-page-icon-forward {
    left: calc(100% - 50px);
}

.help-page-icon-back {
    right: calc(100% - 50px);
}

.doc-link {
    color: var(--q-color-primary);    
}

.doc-link:hover {
    color: #f0f0f0;    
}

.renamer-doc-token {
    cursor: pointer
}

.renamer-doc-token:hover {
    font-weight: bold;
}
.keybind-icon {
    padding: 4px;
    border-radius: 2px;
    background: #262828;
    margin-bottom: 4px;
    margin-left: 4px;
}
</style>