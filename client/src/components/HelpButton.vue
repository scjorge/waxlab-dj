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

            <!-- Library -->
            <div v-if='route == "library"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com a Biblioteca' : 'Getting started with Library' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>
                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Define the folders that make up your official music library. <b>Discovery</b>, <b>Smart Playlists</b> and the similarity tools only see tracks inside these folders.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Folders</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Add Folder</span></q-badge> adds a library folder (internal or external drive). <q-badge outline color='primary'><span class='text-grey-3'>Ignore Folder</span></q-badge> excludes subfolders you don't want in the library, such as samples or downloads.<br>Each folder shows its track and analyzed counts, with shortcuts to <b>Analyze folder</b>, <b>Open folder in Tag</b> and <b>Open in Explorer</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Sync / Scan</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Sync / Scan Library</span></q-badge> reads the tags of new and changed files into the library database. Run it again after adding music outside the app; moves and renames done in <b>Explorer</b> are synced automatically.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Analysis</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Tracks are marked <q-badge outline color='primary'><span class='text-grey-3'>Analyzed</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Pending</span></q-badge>. The audio analysis (sound similarity, BPM, key and energy) powers <b>Discovery</b> and the <b>Harmony</b> / <b>Similarity</b> highlights in Playlists.<br>Use <b>Unanalyzed only</b> to find what is missing and <b>Analyze folder</b> to process it.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Search &amp; Filters</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Search by title, artist, genre and more, combine conditions in the <b>Advanced Filter</b>, choose visible columns and check the library overview dashboard (genres, analysis progress, totals).
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Defina as pastas que formam a sua biblioteca oficial de músicas. O <b>Discovery</b>, as <b>Playlists Inteligentes</b> e as ferramentas de similaridade só enxergam faixas dentro dessas pastas.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Pastas</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Adicionar Pasta</span></q-badge> inclui uma pasta na biblioteca (disco interno ou externo). <q-badge outline color='primary'><span class='text-grey-3'>Ignorar Pasta</span></q-badge> exclui subpastas que você não quer na biblioteca, como samples ou downloads.<br>Cada pasta mostra o total de faixas e de analisadas, com atalhos para <b>Analisar pasta</b>, <b>Abrir pasta no Tag</b> e <b>Abrir no Explorer</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Sincronizar</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Sincronizar / Escanear</span></q-badge> lê as tags dos arquivos novos e alterados para o banco da biblioteca. Rode de novo ao adicionar músicas por fora do app; mover e renomear pelo <b>Explorer</b> é sincronizado automaticamente.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Análise</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                As faixas aparecem como <q-badge outline color='primary'><span class='text-grey-3'>Analisada</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Pendente</span></q-badge>. A análise de áudio (similaridade sonora, BPM, tom e energia) alimenta o <b>Discovery</b> e os destaques de <b>Harmonia</b> / <b>Similaridade</b> nas Playlists.<br>Use <b>Apenas não analisadas</b> para achar o que falta e <b>Analisar pasta</b> para processar.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Busca e Filtros</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Busque por título, artista, gênero e mais, combine condições no <b>Filtro Avançado</b>, escolha as colunas visíveis e acompanhe o painel geral da biblioteca (gêneros, progresso da análise, totais).
                            </div>
                        </div>
                        </template>
                    </div>
                </q-card-section>
            </div>

<!-- Tag (manual tagging) -->
            <div v-if='route == "tag"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Tag' : 'Getting started with Tag' }}</div>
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
                            Pick a folder in the side explorer, or open a playlist, with the tracks you want to tag.<br>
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
                            <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>Pick the folder (or playlist) to tag in the side explorer</span> <br>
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
                            Escolha no explorer lateral a pasta, ou abra uma playlist, com as faixas para taguear.<br>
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
                            <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>Escolha no explorer lateral a pasta (ou playlist) a taguear</span> <br>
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
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tools</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                The <q-badge outline color='primary'><span class='text-grey-3'>Tools</span></q-badge> menu runs <b>Auto Tag</b>, <b>Auto Rename</b>, <b>Loudness</b>, <b>Converter</b>, <b>Analyzer</b> and <b>Repair</b> on the filtered or selected tracks. Right-click a track to play it, edit tags, view the spectrogram, open it in Edit, add it to a playlist or show similar tracks.
                            </div>
                        </div>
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
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Ferramentas</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                O menu <q-badge outline color='primary'><span class='text-grey-3'>Ferramentas</span></q-badge> roda <b>Auto Tag</b>, <b>Auto Rename</b>, <b>Loudness</b>, <b>Conversor</b>, <b>Analisar</b> e <b>Reparar</b> nas faixas filtradas ou selecionadas. Clique com o botão direito numa faixa para tocar, editar tags, ver o espectrograma, abrir no Edit, adicionar a uma playlist ou ver faixas parecidas.
                            </div>
                        </div>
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
                            Multitrack editor for DJ edits, mashups and mixes: arrange clips from your library on a timeline and export a mixdown.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Projects</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Edit opens on the project list: create, rename, delete and organize projects into folders (grid or list view). Optionally <b>copy imported audio into the project folder</b> so it keeps working if the originals move. Projects save automatically; the <b>Projects</b> button returns to the list and frees the memory used by the project.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tracks &amp; Clips</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Add Track</span></q-badge> creates a track, <q-badge outline color='primary'><span class='text-grey-3'>Add Clip</span></q-badge> opens the file picker, or drag tracks from the Library panel onto the timeline (double-click adds to the active track). <b>Open in Edit</b> from Tag and <b>Send to Edit</b> from Playlists also work.<br>Each track has volume, pan, <b>Mute</b> and <b>Solo</b>. Move clips, trim their edges, drag the fade handles, split, duplicate, copy and paste.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Timeline</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Set the project <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> (type it or tap <q-badge outline color='primary'><span class='text-grey-3'>TAP</span></q-badge>), the grid division and <q-badge outline color='primary'><span class='text-grey-3'>Snap</span></q-badge>. Toggle the metronome, select a range on the ruler and loop it. Zoom with <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>-</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> (fit) and scroll the tracks vertically with <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + scroll.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Editor multipista para edits, mashups e mixes de DJ: organize clips da sua biblioteca numa linha do tempo e exporte um mixdown.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Projetos</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                O Edit abre na lista de projetos: crie, renomeie, exclua e organize projetos em pastas (grade ou lista). Opcionalmente <b>copie o áudio importado para a pasta do projeto</b>, assim ele continua funcionando se os originais mudarem de lugar. Os projetos salvam sozinhos; o botão <b>Projetos</b> volta para a lista e libera a memória usada pelo projeto.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Faixas e Clips</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Nova Faixa</span></q-badge> cria uma faixa, <q-badge outline color='primary'><span class='text-grey-3'>Adicionar Clip</span></q-badge> abre o seletor de arquivos, ou arraste faixas do painel da Biblioteca para a linha do tempo (duplo clique adiciona na faixa ativa). <b>Abrir no Edit</b> pelo Tag e <b>Enviar para Edit</b> pelas Playlists também funcionam.<br>Cada faixa tem volume, pan, <b>Mudo</b> e <b>Solo</b>. Mova clips, corte as bordas, arraste as alças de fade, divida, duplique, copie e cole.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Linha do tempo</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Defina o <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> do projeto (digitando ou batendo em <q-badge outline color='primary'><span class='text-grey-3'>TAP</span></q-badge>), a divisão do grid e o <q-badge outline color='primary'><span class='text-grey-3'>Snap</span></q-badge>. Ligue o metrônomo, selecione um trecho na régua e faça loop. Zoom com <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>-</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> (ajustar) e role as faixas na vertical com <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> / <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + rolagem.
                            </div>
                        </div>
                        </template>
                    </div>
                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tempo &amp; Pitch</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Change a clip's <q-badge outline color='primary'><span class='text-grey-3'>Clip BPM</span></q-badge> to time-stretch it to the project tempo (or let the app detect the BPM). <q-badge outline color='primary'><span class='text-grey-3'>Keep Pitch</span></q-badge> preserves the original pitch. Click the clip's key to transpose it in semitones.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Clip FX</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Per clip: <q-badge outline color='primary'><span class='text-grey-3'>Gain</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Loudness (-14 LUFS)</span></q-badge>, 3-band EQ, high-pass / low-pass filters, <q-badge outline color='primary'><span class='text-grey-3'>Comp</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Delay</span></q-badge> and <q-badge outline color='primary'><span class='text-grey-3'>Reverb</span></q-badge>. Double-click a slider to reset it.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Stems</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Separate a clip into <q-badge outline color='primary'><span class='text-grey-3'>Vocals</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Drums</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Bass</span></q-badge> and <q-badge outline color='primary'><span class='text-grey-3'>Other</span></q-badge>: each stem lands on its own track and the original track is muted.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Export</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Export Mixdown</span></q-badge> (<q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Shift</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>R</span></q-badge>) renders every audible track (respecting Mute / Solo) to the chosen format, file name and folder, with optional <b>Normalize Master (-14 LUFS)</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Memory</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Audio is loaded on demand around the playhead and waveforms come from lightweight peaks, so big projects stay light. The first jump to a region that was not loaded yet may take a moment.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Tempo e Pitch</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Altere o <q-badge outline color='primary'><span class='text-grey-3'>BPM Clip</span></q-badge> para esticar o clip até o andamento do projeto (ou deixe o app detectar o BPM). <q-badge outline color='primary'><span class='text-grey-3'>Manter Tom</span></q-badge> preserva o tom original. Clique no tom do clip para transpor em semitons.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>FX do Clip</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Por clip: <q-badge outline color='primary'><span class='text-grey-3'>Ganho</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Loudness (-14 LUFS)</span></q-badge>, EQ de 3 bandas, filtros passa-altas / passa-baixas, <q-badge outline color='primary'><span class='text-grey-3'>Comp</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Delay</span></q-badge> e <q-badge outline color='primary'><span class='text-grey-3'>Reverb</span></q-badge>. Duplo clique num controle volta ao padrão.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Stems</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Separe um clip em <q-badge outline color='primary'><span class='text-grey-3'>Vocais</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Bateria</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Baixo</span></q-badge> e <q-badge outline color='primary'><span class='text-grey-3'>Outros</span></q-badge>: cada stem vai para uma faixa própria e a faixa original fica muda.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Exportar</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Exportar Mixdown</span></q-badge> (<q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Shift</span></q-badge> + <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>R</span></q-badge>) renderiza todas as faixas audíveis (respeitando Mudo / Solo) no formato, nome e pasta escolhidos, com <b>Normalizar Master (-14 LUFS)</b> opcional.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Memória</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                O áudio é carregado sob demanda perto do cursor de reprodução e as waveforms usam picos leves, então projetos grandes continuam leves. O primeiro salto para um trecho ainda não carregado pode levar um instante.
                            </div>
                        </div>
                        </template>
                    </div>
                    <!-- Page 3 -->
                    <div v-if='page == 2'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row q-mt-lg text-subtitle2 text-grey-4' style='width: 94%; margin-left: 4%; line-height: 26px'>
                            <div class='col-4 q-px-sm'>
                                <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Transport &amp; View</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Space</span></q-badge> — Play / Pause</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>0 / Home</span></q-badge> — Stop &amp; go to start</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>L</span></q-badge> — Loop</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge> — Metronome</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+ / -</span></q-badge> — Zoom in / out</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> — Fit project</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt/Cmd + scroll</span></q-badge> — Scroll tracks</div>
                            </div>
                            <div class='col-4 q-px-sm'>
                                <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Editing</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + A</span></q-badge> — Select all</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + C / X / V</span></q-badge> — Copy / Cut / Paste</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + E</span></q-badge> — Split</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + D</span></q-badge> — Duplicate</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Del</span></q-badge> — Delete selection</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> — Clear selection</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Z</span></q-badge> — Undo</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + Z</span></q-badge> — Redo</div>
                            </div>
                            <div class='col-4 q-px-sm'>
                                <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Tracks &amp; Project</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + T</span></q-badge> — Add track</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>M / S</span></q-badge> — Mute / Solo active track</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 1 / 2</span></q-badge> — Finer / coarser grid</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 4</span></q-badge> — Snap to grid</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + S</span></q-badge> — Save project</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + R</span></q-badge> — Export mixdown</div>
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='row q-mt-lg text-subtitle2 text-grey-4' style='width: 94%; margin-left: 4%; line-height: 26px'>
                            <div class='col-4 q-px-sm'>
                                <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Transporte e Zoom</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Espaço</span></q-badge> — Tocar / Pausar</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>0 / Home</span></q-badge> — Parar e voltar ao início</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>L</span></q-badge> — Loop</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge> — Metrônomo</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>+ / -</span></q-badge> — Zoom +/-</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>W</span></q-badge> — Ajustar projeto</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt/Cmd + rolagem</span></q-badge> — Rolar faixas</div>
                            </div>
                            <div class='col-4 q-px-sm'>
                                <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Edição</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + A</span></q-badge> — Selecionar tudo</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + C / X / V</span></q-badge> — Copiar / Recortar / Colar</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + E</span></q-badge> — Dividir</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + D</span></q-badge> — Duplicar</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Del</span></q-badge> — Apagar seleção</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> — Limpar seleção</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Z</span></q-badge> — Desfazer</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + Z</span></q-badge> — Refazer</div>
                            </div>
                            <div class='col-4 q-px-sm'>
                                <div class='text-subtitle2 text-primary text-bold q-mb-sm'>Faixas e Projeto</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + T</span></q-badge> — Nova faixa</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>M / S</span></q-badge> — Mudo / Solo da faixa ativa</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 1 / 2</span></q-badge> — Grid mais fino / mais largo</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + 4</span></q-badge> — Alinhar ao grid</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + S</span></q-badge> — Salvar projeto</div>
                                <div class='q-mb-xs'><q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Cmd/Ctrl + Shift + R</span></q-badge> — Exportar mixdown</div>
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
                                Click the download <q-icon name='mdi-download'></q-icon> icon on a track to save the audio into your configured WaxLab DJ Downloads folder (accessible under the <b>WaxLab DJ</b> section in Library's file browser).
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
                                Clique no ícone de download <q-icon name='mdi-download'></q-icon> em uma faixa para salvar o áudio na pasta de Downloads do WaxLab DJ (acessível na seção <b>WaxLab DJ</b> do explorador de arquivos da Biblioteca).
                            </div>
                        </div>
                        </template>
                    </div>
                </q-card-section>
            </div>

            <!-- Playlists -->
            <div v-if='route == "playlists"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com Playlists' : 'Getting started with Playlists' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>
                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Organize your tracks in folders, playlists and smart playlists that update themselves.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Create</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>New Folder</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>New Playlist</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>New Smart Playlist</span></q-badge>. Use <b>Rename / Move</b> to reorganize, <b>Duplicate playlist</b> to copy, and <q-badge outline color='primary'><span class='text-grey-3'>Import M3U8</span></q-badge> / <q-badge outline color='primary'><span class='text-grey-3'>Export M3U8</span></q-badge> to exchange playlists with other DJ software.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Add Tracks</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Right-click tracks in <b>Library</b>, <b>Tag</b> or <b>Explorer</b> &rarr; <b>Add to Playlist</b>, or open the <b>Explorer</b> panel inside Playlists and drag tracks into the active playlist.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Order</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Sort by any column and click <b>Save order</b> to keep it. Reorder mode: <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↑</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↓</span></q-badge> (or <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>J</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge>) to move, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>C</span></q-badge> to confirm, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> to cancel.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Smart Playlists</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Build rules (genre, BPM, key, energy, mood...) with <q-badge outline color='primary'><span class='text-grey-3'>Match ALL (AND)</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Match ANY (OR)</span></q-badge>, plus sorting and an optional limit. The list refreshes automatically; <b>Save as static playlist</b> freezes the current result.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Organize suas faixas em pastas, playlists e playlists inteligentes que se atualizam sozinhas.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Criar</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <q-badge outline color='primary'><span class='text-grey-3'>Nova Pasta</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Nova Playlist</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Nova Playlist Inteligente</span></q-badge>. Use <b>Renomear / Mover</b> para reorganizar, <b>Duplicar playlist</b> para copiar e <q-badge outline color='primary'><span class='text-grey-3'>Importar M3U8</span></q-badge> / <q-badge outline color='primary'><span class='text-grey-3'>Exportar M3U8</span></q-badge> para trocar playlists com outros softwares de DJ.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Adicionar</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Clique com o botão direito nas faixas da <b>Biblioteca</b>, do <b>Tag</b> ou do <b>Explorer</b> &rarr; <b>Adicionar à Playlist</b>, ou abra o painel <b>Explorer</b> dentro de Playlists e arraste as faixas para a playlist ativa.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Ordem</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Ordene por qualquer coluna e clique em <b>Aplicar ordem</b> para manter. Modo de reordenar: <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↑</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>↓</span></q-badge> (ou <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>J</span></q-badge> <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>K</span></q-badge>) para mover, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>C</span></q-badge> para confirmar, <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Esc</span></q-badge> para cancelar.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Inteligentes</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Monte regras (gênero, BPM, tom, energia, mood...) com <q-badge outline color='primary'><span class='text-grey-3'>Todas as regras (E)</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Qualquer regra (OU)</span></q-badge>, além de ordenação e limite opcional. A lista se atualiza sozinha; <b>Salvar como playlist fixa</b> congela o resultado atual.
                            </div>
                        </div>
                        </template>
                    </div>
                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Auto-play</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Plays the next track of the playlist automatically when the current one ends.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Harmony</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Highlights tracks that mix well with the playing track: <q-badge outline color='primary'><span class='text-grey-3'>Compatible Key + BPM</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Compatible Key</span></q-badge> (Camelot wheel).
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Similarity</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Highlights tracks that sound like the playing track. Mode <q-badge outline color='primary'><span class='text-grey-3'>Sound</span></q-badge> uses pure audio similarity (great together with Harmony); <q-badge outline color='primary'><span class='text-grey-3'>DJ</span></q-badge> combines sound, BPM, key and energy. Set a minimum similarity or sort the playlist by it. Requires tracks analyzed in <b>Library</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Cleanup</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Badges warn about <b>duplicates</b> and <b>missing files</b> on disk; click them to remove those entries in one go.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Actions</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Right-click a track to <b>Send to Edit</b> (open a project first), <b>Open in Library</b>, <b>Reveal in Explorer</b>, move or duplicate it, or remove it from the playlist.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Auto-play</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Toca automaticamente a próxima faixa da playlist quando a atual termina.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Harmonia</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Destaca as faixas que mixam bem com a que está tocando: <q-badge outline color='primary'><span class='text-grey-3'>Tom + BPM compatíveis</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Tom compatível</span></q-badge> (roda Camelot).
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Similaridade</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Destaca as faixas com som parecido com a que está tocando. O modo <q-badge outline color='primary'><span class='text-grey-3'>Som</span></q-badge> usa só a similaridade de áudio (ótimo junto com Harmonia); <q-badge outline color='primary'><span class='text-grey-3'>DJ</span></q-badge> combina som, BPM, tom e energia. Defina a similaridade mínima ou ordene a playlist por ela. Exige faixas analisadas na <b>Biblioteca</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Limpeza</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Selos avisam sobre <b>duplicadas</b> e <b>arquivos ausentes</b> no disco; clique neles para remover essas entradas de uma vez.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Ações</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Clique com o botão direito numa faixa para <b>Enviar para Edit</b> (abra um projeto antes), <b>Abrir na Biblioteca</b>, <b>Revelar no Explorer</b>, mover ou duplicar, ou remover da playlist.
                            </div>
                        </div>
                        </template>
                    </div>
                </q-card-section>
            </div>

            <!-- Discovery -->
            <div v-if='route == "discovery"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Discovery' : 'Getting started with Discovery' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>
                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Find the right tracks inside your own library using audio analysis. Only tracks analyzed in <b>Library</b> appear here.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Seed &amp; Grow</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Add tracks you want more of (<q-badge outline color='primary'><span class='text-grey-3'>Add (+)</span></q-badge>) and tracks to avoid (<q-badge outline color='primary'><span class='text-grey-3'>Avoid (-)</span></q-badge>) from search, the playing track or a playlist. Tune the <b>Match Weights</b> (Similarity, BPM, Camelot Key, Energy) or pick a preset (<q-badge outline color='primary'><span class='text-grey-3'>Similarity</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>DJ Mix</span></q-badge>).<br>Filter by BPM range (optionally ½× / 2×), genre, Camelot keys or <b>Forgotten gems</b> (tracks in no playlist), then click <b>Discover Tracks</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Set Journey</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Pick a <b>Start Track (A)</b> and an optional <b>Destination (B)</b>, the number of tracks, the max BPM step and an <b>Energy Arc</b> (<q-badge outline color='primary'><span class='text-grey-3'>Build Up</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Steady</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Cooldown</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Wave</span></q-badge>). <b>Build Journey</b> creates the path; lock the slots you like and open <b>Alternatives</b> for the others. <b>Test Mix</b> previews the transitions.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Results</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Select tracks (or <b>Top 20</b>) and <b>Save as Playlist</b>, or use <b>Find Online (Stream)</b> to look for similar tracks on streaming platforms.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Encontre as faixas certas dentro da sua própria biblioteca usando análise de áudio. Só aparecem aqui as faixas analisadas na <b>Biblioteca</b>.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Sementes &amp; Vibe</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Adicione faixas das quais você quer mais (<q-badge outline color='primary'><span class='text-grey-3'>Semente (+)</span></q-badge>) e faixas a evitar (<q-badge outline color='primary'><span class='text-grey-3'>Evitar (-)</span></q-badge>) pela busca, pela faixa tocando ou por uma playlist. Ajuste os <b>Pesos do Match</b> (Similaridade, BPM, Camelot Key, Energia) ou escolha um preset (<q-badge outline color='primary'><span class='text-grey-3'>Similaridade</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Modo DJ</span></q-badge>).<br>Filtre por faixa de BPM (opcionalmente ½× / 2×), gênero, tons Camelot ou <b>Joias esquecidas</b> (faixas fora de playlists) e clique em <b>Descobrir Músicas</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Jornada do Set</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Escolha a <b>Faixa Inicial (A)</b> e uma <b>Faixa Destino (B)</b> opcional, a quantidade de faixas, o salto máximo de BPM e uma <b>Curva de Energia</b> (<q-badge outline color='primary'><span class='text-grey-3'>Subida (Build)</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Constante</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Descida</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>Onda</span></q-badge>). <b>Gerar Jornada</b> cria o caminho; trave os slots que gostou e abra <b>Alternativas</b> para os outros. <b>Testar Mix</b> pré-escuta as transições.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Resultados</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Selecione faixas (ou <b>Top 20</b>) e use <b>Salvar como Playlist</b>, ou <b>Garimpar Online (Stream)</b> para procurar faixas parecidas nas plataformas de streaming.
                            </div>
                        </div>
                        </template>
                    </div>
                    <!-- Page 2 -->
                    <div v-if='page == 1'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>2D Galaxy</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                A map of your library where similar tracks sit close together. Color by <q-badge outline color='primary'><span class='text-grey-3'>Genre</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>Camelot Key</span></q-badge>. Drag to draw a lasso around a cluster and <b>Create Playlist from Selection</b>; <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> + scroll / drag zooms and pans. Right-click a dot to use it as the similarity reference.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Clusters</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                <b>Sound Islands</b> automatically groups the analyzed library into cohesive vibes, no seeds needed. Leave the count at <q-badge outline color='primary'><span class='text-grey-3'>0 = Auto</span></q-badge> or choose how many, then <b>Save Cluster as Playlist</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>From other screens</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Right-click any track in Library, Tag or Playlists &rarr; <b>Send to Discovery (+)</b>, <b>Journey Start (A)</b> or <b>Journey End (B)</b>. In the result lists, right-click &rarr; <b>More like this</b> / <b>Less like this</b> to refine the seeds.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Galáxia 2D</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Um mapa da biblioteca em que faixas parecidas ficam próximas. Colora por <q-badge outline color='primary'><span class='text-grey-3'>Gênero</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>BPM</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>Camelot Key</span></q-badge>. Arraste para desenhar um laço em volta de um grupo e <b>Criar Playlist da Seleção</b>; <q-badge outline color='grey-8'><span class='text-uppercase text-grey-3'>Alt</span></q-badge> + rolagem / arrastar faz zoom e move o mapa. Clique com o botão direito num ponto para usá-lo como referência de similaridade.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Clusters</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                As <b>Ilhas Sonoras</b> agrupam automaticamente a biblioteca analisada em vibes coerentes, sem precisar de seeds. Deixe a quantidade em <q-badge outline color='primary'><span class='text-grey-3'>0 = Auto</span></q-badge> ou escolha quantas, depois use <b>Salvar Cluster como Playlist</b>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>De outras telas</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Clique com o botão direito numa faixa da Biblioteca, do Tag ou de Playlists &rarr; <b>Enviar para Discovery (+)</b>, <b>Início da Jornada (A)</b> ou <b>Destino da Jornada (B)</b>. Nas listas de resultado, botão direito &rarr; <b>Mais parecido</b> / <b>Menos parecido</b> para refinar as seeds.
                            </div>
                        </div>
                        </template>
                    </div>
                </q-card-section>
            </div>

            <!-- Repair -->
            <div v-if='route == "repair"'>
                <q-card-section class='q-pa-lg'>
                    <div class='q-mt-md text-subtitle2 text-primary text-bold text-uppercase text-center'>{{ locale === 'pt-BR' ? 'Primeiros passos com o Reparo de Metadados' : 'Getting started with Metadata Repair' }}</div>
                    <div class='q-mt-xs text-center'>
                        <q-badge color='primary'>
                            <span class='text-number text-bold text-black'>{{page+1}} / {{pages}}</span>
                        </q-badge>
                    </div>
                    <!-- Page 1 -->
                    <div v-if='page == 0'>
                        <template v-if='locale !== "pt-BR"'>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Scan audio files for malformed metadata and fix them in bulk, <b>without re-encoding the audio</b>.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>What it finds</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Malformed ID3 timestamps, null bytes inside tag fields and broken tag headers: the kind of damage that makes DJ software, players or the app itself fail to read a track's tags or duration.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>How to use</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Choose a folder with the built-in explorer, then <q-badge outline color='primary'><span class='text-grey-3'>Scan Metadata</span></q-badge> to only list the problems, or <q-badge outline color='primary'><span class='text-grey-3'>Scan &amp; Fix All</span></q-badge> to scan and repair in one step. After a scan, fix everything with <q-badge outline color='primary'><span class='text-grey-3'>Fix N Files</span></q-badge> or one file at a time with <q-badge outline color='primary'><span class='text-grey-3'>Fix</span></q-badge>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Results</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Switch between <q-badge outline color='primary'><span class='text-grey-3'>Issues</span></q-badge> and <q-badge outline color='primary'><span class='text-grey-3'>All</span></q-badge>. Each file shows its details and status: <q-badge outline color='primary'><span class='text-grey-3'>ISSUE</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>FIXED</span></q-badge> or <q-badge outline color='primary'><span class='text-grey-3'>FAILED</span></q-badge>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>From Tag</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                The <b>Tools</b> menu in <b>Tag</b> runs the same repair on the filtered or selected tracks.
                            </div>
                        </div>
                        </template>
                        <template v-else>
                        <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>
                            Escaneie arquivos de áudio em busca de metadados corrompidos e corrija em massa, <b>sem recodificar o áudio</b>.
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>O que encontra</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Datas ID3 malformadas, bytes nulos dentro das tags e cabeçalhos de tag quebrados: o tipo de defeito que faz softwares de DJ, players ou o próprio app não conseguirem ler as tags ou a duração da faixa.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Como usar</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Escolha uma pasta pelo explorer do app e use <q-badge outline color='primary'><span class='text-grey-3'>Analisar Metadados</span></q-badge> para só listar os problemas, ou <q-badge outline color='primary'><span class='text-grey-3'>Analisar e Corrigir Tudo</span></q-badge> para escanear e reparar de uma vez. Depois do scan, corrija tudo com <q-badge outline color='primary'><span class='text-grey-3'>Corrigir N Arquivos</span></q-badge> ou um por um com <q-badge outline color='primary'><span class='text-grey-3'>Corrigir</span></q-badge>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Resultados</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                Alterne entre <q-badge outline color='primary'><span class='text-grey-3'>Problemas</span></q-badge> e <q-badge outline color='primary'><span class='text-grey-3'>Todas</span></q-badge>. Cada arquivo mostra os detalhes e o status: <q-badge outline color='primary'><span class='text-grey-3'>PROBLEMA</span></q-badge>, <q-badge outline color='primary'><span class='text-grey-3'>CORRIGIDO</span></q-badge> ou <q-badge outline color='primary'><span class='text-grey-3'>FALHOU</span></q-badge>.
                            </div>
                        </div>
                        <div class='row' style='width: 92%; margin-left: 6%'>
                            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Pelo Tag</div>
                            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                                O menu <b>Ferramentas</b> no <b>Tag</b> roda o mesmo reparo nas faixas filtradas ou selecionadas.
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
                            Use saved profiles directly from the <b>Tools</b> menu in <b>Tag</b>.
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
                            Use os perfis salvos diretamente pelo menu <b>Ferramentas</b> do <b>Tag</b>.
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
                            Also integrated into <b>Tag</b> (Tools menu) and <b>Edit</b> (automatic clip Key &amp; pitch transpose).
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
                            Também integrado ao <b>Tag</b> (menu Ferramentas) e ao <b>Edit</b> (detecção automática de Key e transposição de pitch).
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
                                    Moving, renaming, copying, duplicating, or deleting tracks automatically updates <b>library.db</b>, <b>Library cache</b>, <b>Saved Tracks</b>, and <b>Similarity embeddings</b> without needing to re-analyze.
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
                                    Mover, renomear, copiar, duplicar ou apagar faixas atualiza automaticamente o <b>library.db</b>, o <b>cache da Biblioteca</b>, as <b>Músicas Salvas</b> e os <b>embeddings de similaridade</b> sem precisar reanalisar.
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
    if (['renamer', 'converter', 'analyzer', 'repair', 'library'].includes(route.value)) return 1;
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
    border-radius: var(--radius-sm);
    background: #262828;
    margin-bottom: 4px;
    margin-left: 4px;
}
</style>