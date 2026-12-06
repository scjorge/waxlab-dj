<!-- Help dialog content for the autotagger screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Auto Tag', 'Primeiros passos com o Auto Tag')" :page='page' :pages='pages' />

        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Automatically tag your local audio files, from several online platforms, based on', ' Preencha automaticamente as tags dos seus arquivos de áudio locais a partir de várias plataformas online, com base nas tags') }} <HelpOpt>{{ tr('Artist', 'Artista') }}</HelpOpt> & <HelpOpt>{{ tr('Title', 'Título') }}</HelpOpt>{{ tr(' tag, filename or playlist.', ', nome do arquivo ou playlist.') }} <br> {{ tr('Or identify tracks with', 'Ou identifique faixas com o') }} <b>Shazam</b>.<br>
            </div>
            <div class='row' style='width: 94%; margin-left:5%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>{{ tr('How does it work?', 'Como funciona?') }}</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>{{ tr(' It reads the', ' Ele lê as tags') }} <HelpOpt>{{ tr('Artist', 'Artista') }}</HelpOpt> & <HelpOpt>{{ tr('Title', 'Título') }}</HelpOpt> {{ tr('tag from your local MP3, AIFF, FLAC & M4A files (or filename or playlist),', 'dos seus arquivos MP3, AIFF, FLAC e M4A locais (ou nome do arquivo ou playlist),') }} <br>{{ tr('feeds it into the search engine of the selected platforms, fetches the tags & writes it to your files.', 'busca nas plataformas selecionadas, obtém os metadados e grava nos arquivos.') }}<p></p>
                {{ tr('When no tags or proper filename is present, you can enable', 'Quando não houver tags nem nome adequado, você pode ativar o') }} <span @click='$1t.url("https://shazam.com")' class='clickable doc-link'>Shazam</span> {{ tr('to identify the track & still fetch tags.', 'para identificar a faixa e buscar as tags.') }}<br>
                                
                <span @click='$1t.url("https://beatport.com")' class='clickable doc-link'>Beatport</span>{{ tr(' ,', ',') }} <span @click='$1t.url("https://junodownload.com")' class='clickable doc-link'>Juno Download</span> {{ tr('&', 'e') }} <span @click='$1t.url("https://traxsource.com")' class='clickable doc-link'>Traxsource</span> {{ tr('are based on a method called scraping.', 'usam extração direta (scraping).') }} <br>
                <span @click='$1t.url("https://beatsource.com")' class='clickable doc-link'>Beatsource</span>{{ tr(' ,', ',') }} <span @click='$1t.url("https://developer.apple.com/library/archive/documentation/AudioVideo/Conceptual/iTuneSearchAPI/index.html")' class='clickable doc-link'>iTunes</span> {{ tr('&', 'e') }} <span @click='$1t.url("https://musicbrainz.org")' class='clickable doc-link'>MusicBrainz</span> {{ tr('are based on their API.', 'usam suas APIs.') }}
                <span @click='$1t.url("https://discogs.com")' class='clickable doc-link'>Discogs</span> {{ tr('&', 'e') }} <span @click='$1t.url("https://spotify.com")' class='clickable doc-link'>Spotify</span> {{ tr('too, but need a free account. ', 'também, mas exigem uma conta gratuita. ') }}</div>
            </div>
            <div class='row' style='width: 94%; margin-left:5%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>{{ tr('What does it do?', 'O que ele faz?') }}</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>{{ tr(' Fetches metadata automatically & writes tags to your audio files. Fully configurable. Set to overwrite or add/fill in when empty. ', ' Busca metadados automaticamente e grava tags nos seus arquivos de áudio. Totalmente configurável: sobrescreva ou preencha apenas quando vazio. ') }}</div>
            <div class='row text-subtitle2 text-grey-4 q-pt-sm' style='width: 100%; margin-left: 16.8%; line-height: 24px'>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Album Art / Cover', 'Capa do Álbum') }}</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Resolution is platform dependent', 'A resolução depende da plataforma') }}</q-tooltip>
                    </q-icon>                            
                </div>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Title', 'Título') }}</HelpOpt> , <HelpOpt>{{ tr('Version', 'Versão') }}</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Available from: \u2008• Beatport \u2008• Beatsource \u2008• Traxsource', 'Disponível em: \u2008• Beatport \u2008• Beatsource \u2008• Traxsource') }}</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><HelpOpt>ISRC</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Available from: \u2008• Beatport \u2008• Beatsource \u2008• MusicBrainz \u2008• Spotify', 'Disponível em: \u2008• Beatport \u2008• Beatsource \u2008• MusicBrainz \u2008• Spotify') }}</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Catalog No.', 'Nº de Catálogo') }}</HelpOpt></div>
                
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Album', 'Álbum') }}</HelpOpt></div>
                <div class='col-3 q-mt-xs'><HelpOpt>BPM</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Available from: \u2008• Beatport \u2008• Beatsource \u2008• Juno Download \u2008• Traxsource', 'Disponível em: \u2008• Beatport \u2008• Beatsource \u2008• Juno Download \u2008• Traxsource') }}</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Genre', 'Gênero') }}</HelpOpt> , <HelpOpt>{{ tr('Style / Subgenre', 'Estilo / Subgênero') }}</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Style is available from: \u2008• Discogs \u2008• Bandcamp \u2008/ \u2008Subgenre from: \u2008• Beatport', 'Estilo disponível em: \u2008• Discogs \u2008• Bandcamp \u2008/ \u2008Subgênero em: \u2008• Beatport') }}</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Track No.', 'Nº da Faixa') }}</HelpOpt></div>

                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Album Artist', 'Artista do Álbum') }}</HelpOpt> , <HelpOpt>{{ tr('Artist', 'Artista') }}</HelpOpt></div>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Key', 'Tom') }}</HelpOpt>
                <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Available from: \u2008• Beatport \u2008• Beatsource \u2008• Traxsource', 'Disponível em: \u2008• Beatport \u2008• Beatsource \u2008• Traxsource') }}</q-tooltip>
                    </q-icon>
                </div>
                    
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Label', 'Gravadora') }}</HelpOpt></div>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Duration', 'Duração') }}</HelpOpt></div>
                
                <div class='col-3 q-mt-xs'><HelpOpt>Remixers</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Available from: \u2008• Beatport \u2008• Beatsource', 'Disponível em: \u2008• Beatport \u2008• Beatsource') }}</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Publish Date', 'Data de Publicação') }}</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Available from: \u2008• Beatport', 'Disponível em: \u2008• Beatport') }}</q-tooltip>
                    </q-icon><HelpOpt>{{ tr('Release Date', 'Data de Lançamento') }}</HelpOpt></div>
                
                <div class='col-3 q-mt-xs'><HelpOpt>{{ tr('Release ID', 'ID Lançamento') }}</HelpOpt> , <HelpOpt>{{ tr('Track ID', 'ID Faixa') }}</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='other-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Available from: \u2008• Beatport \u2008• Beatsource \u2008• Traxsource', 'Disponível em: \u2008• Beatport \u2008• Beatsource \u2008• Traxsource') }}</q-tooltip>
                    </q-icon>
                </div>
                <div class='col-3 q-mt-xs'><HelpOpt>URL</HelpOpt> , <HelpOpt>{{ tr('Other', 'Outras') }}</HelpOpt>
                    <q-icon name='mdi-help-circle-outline text-grey-6' class='onetagger-tooltip q-mx-xs'>
                        <q-tooltip>{{ tr('Specific tags only for some platforms: \u2008• Beatport \u2008• Discogs', 'Tags específicas apenas para algumas plataformas: \u2008• Beatport \u2008• Discogs') }}</q-tooltip>
                    </q-icon>
                </div>
                </div>
            </div>
            
            <div class='bg-darker text-subtitle2 text-grey-5 q-my-md q-py-md text-center' style='line-height: 24px'>
                <span class='q-pl-md'>{{ tr('Not all platforms have the same tags available. Hover over the help', 'Nem todas as plataformas possuem as mesmas tags disponíveis. Passe o mouse sobre os ícones') }} <q-icon name='mdi-help-circle-outline' style='margin-bottom: calc(-1 * var(--space-1));' class='q-pb-xs text-grey-6'></q-icon> {{ tr('icons for more info', 'para mais informações') }}</span> <br>
            </div>
            
        </div>

        <!-- Page 2 -->
        <div v-if='page == 1'>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md'>{{ tr('Step-by-step guide', 'Passo a passo') }}</div>
            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>1.<span class='text-number text-bold text-grey-10'>_</span> </span><span class='q-pl-sm'>{{ tr('Check the box to fetch from particular platform', 'Marque a caixa para buscar na plataforma desejada') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>{{ tr('Drag & drop the cards to reorder fallback.', 'Arraste os cards para reordenar a prioridade.') }}<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> <q-badge color='primary' class='text-uppercase text-black'>{{ tr('Next', 'Próximo') }}</q-badge></span> <br>
                <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>{{ tr('Paste the path directly or', 'Cole o caminho ou') }}<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> {{ tr('the browse', 'no ícone de procurar') }} <q-icon name='mdi-open-in-app' class='q-mb-xs'></q-icon>{{ tr(' icon', ' ') }}</span> <br>
                                            <span class='text-number text-bold text-grey-6'>4. </span><span class='q-pl-sm'>{{ tr('Check the box to fetch stated tag.', 'Marque as tags que deseja buscar.') }}<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> <q-badge color='primary' class='text-uppercase text-black'>{{ tr('Next', 'Próximo') }}</q-badge></span> <br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Beatport</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>5. </span><span class='q-pl-sm'>{{ tr('Select', 'Selecione a resolução da') }} <HelpOpt>{{ tr('Album Art', 'Capa do Álbum') }}</HelpOpt>{{ tr(' resolution. 500x500 is native, above will upscale', '. 500x500 é nativo; acima disso faz upscale') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>6. </span><span class='q-pl-sm'>{{ tr('Drag slider to set amount of search page results to scan for the most corresponding track', 'Ajuste o controle deslizante para definir quantos resultados de busca verificar') }}</span> <br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>Discogs</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>7. </span><span class='q-pl-sm'>{{ tr('Enter token - To obtain token, create a free account on', 'Informe o token - Para obter um token, crie uma conta gratuita no') }} <span @click='$1t.url("https://discogs.com")' class='clickable doc-link'>{{ tr('Discogs ', 'Discogs') }}</span></span> <br>
                <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>{{ tr('Go to', 'Acesse') }} <span @click='$1t.url("https://www.discogs.com/settings/developers")' class='clickable doc-link'>Discogs.com/settings/developers</span> {{ tr('&', 'e') }}<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> {{ tr('\'Generate token\'', 'em \'Generate token\'') }}</span> <br>
                <span class='text-number text-bold text-grey-10'>_</span><span class='q-pl-md'>{{ tr('Select it & copy/paste the current token', 'Copie e cole o token gerado') }}</span><p></p>
                <span class='text-number text-bold text-grey-6'>8. </span><span class='q-pl-sm'>{{ tr('Select', 'Escolha como tratar') }} <HelpOpt>{{ tr('Genre', 'Gênero') }}</HelpOpt> {{ tr(',', 'e') }} <HelpOpt>{{ tr('Style/Subgenre', 'Estilo/Subgênero') }}</HelpOpt>{{ tr(' tag to fetch both, if it should merge them, or write elsewhere', ' ') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>9. </span><span class='q-pl-sm'>{{ tr('Drag slider to set amount of album search results to check.', 'Defina a quantidade de resultados de álbuns a verificar.') }}<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> <q-badge color='primary' class='text-uppercase text-black'>{{ tr('Next', 'Próximo') }}</q-badge></span><br>
            </div>
            </div>
            <div class='row' style='width: 86%; margin-left:15%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>{{ tr('Advanced', 'Avançado') }}</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>
                <span class='text-number text-bold text-grey-6'>10.</span><span class='q-pl-sm'>{{ tr('Enable toggle', 'Ative os botões') }} <q-icon name='mdi-toggle-switch' class='text-grey-4'></q-icon> {{ tr('to activate stated options', 'para habilitar as opções desejadas') }}</span><br>
                <span class='text-number text-bold text-grey-10'>_&nbsp;</span><span class='q-pl-md'>{{ tr('Hover over the help', 'Passe o mouse nos ícones') }} <q-icon name='mdi-help-circle-outline' class='q-pb-xs text-grey-6'></q-icon> {{ tr('icons for more info', 'para ver mais detalhes') }}</span> <br>
                <span class='text-number text-bold text-grey-10'>_&nbsp;</span><span class='q-pl-sm'><span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> {{ tr('the start', 'no ícone iniciar') }} <q-icon name='mdi-play-circle' class='q-mb-xs text-primary' ></q-icon> {{ tr('icon to process', 'para processar') }}</span> <p><br></p>
            </div>
            </div>
            
        </div>

    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import HelpHeader from './HelpHeader.vue';
import HelpOpt from './HelpOpt.vue';
import { get1t } from '../../scripts/onetagger';
import { useHelpText } from './helpText';

defineProps<{ page: number; pages: number }>();

const $1t = get1t();
const tr = useHelpText();
</script>
