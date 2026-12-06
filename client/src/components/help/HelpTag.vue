<!-- Help dialog content for the tag screen -->
<template>
<div>
    <q-card-section class='q-pa-lg'>
        <HelpHeader :title="tr('Getting started with Tag', 'Primeiros passos com o Tag')" :page='page' :pages='pages' />

        <!-- Page 1 -->
        <div v-if='page == 0'>
            <div class='text-subtitle2 text-grey-4 q-mt-md text-center' style='line-height: 24px'>{{ tr(' Manually tag your local audio files quickly, based on', ' Tagueie manualmente suas faixas locais rapidamente com base em') }} <HelpOpt>{{ tr('Energy', 'Energia') }}</HelpOpt>{{ tr(' ,', ',') }} 
                <HelpOpt>Mood</HelpOpt>{{ tr(' ,', ',') }} <HelpOpt>{{ tr('Genre', 'Gênero') }}</HelpOpt>
                    {{ tr('& other characteristics you defined.', 'e outras características definidas por você.') }} <br> {{ tr('Key bind compatible for quick access.', 'Compatível com atalhos de teclado.') }}<br>
            </div>
            <div class='row' style='width: 93%; margin-left:7%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>{{ tr('How does it work?', 'Como funciona?') }}</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>{{ tr(' Pick a folder in the side explorer, or open a playlist, with the tracks you want to tag.', ' Escolha no explorer lateral a pasta, ou abra uma playlist, com as faixas para taguear.') }}<br>
                {{ tr('Predefine', 'Pré-defina') }} <HelpOpt>{{ tr('Energy', 'Energia') }}</HelpOpt>{{ tr(' ,', ',') }} <HelpOpt>Mood</HelpOpt>{{ tr(' ,', ',') }} <HelpOpt>{{ tr('Genre', 'Gênero') }}</HelpOpt> {{ tr('& other characteristics.', 'e outras características.') }} <br>
                {{ tr('Decide in which tag you want them to write, so you are able to read them out in your favorite DJ software.', 'Escolha em qual tag gravar cada item para lê-los no seu software de DJ favorito.') }} <br>
                {{ tr('Key bind them for quick access. Skip through a track to determine the mentioned elements.', 'Configure atalhos de teclado para acesso rápido e avance pela faixa para classificar.') }} <br>
                {{ tr('Hit the', 'Pressione as') }} <HelpKey>{{ tr('keys', 'teclas') }}</HelpKey> {{ tr('on your keyboard. Or', 'no teclado ou') }} <q-icon name='mdi-cursor-default-outline'></q-icon> &<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span><br>   
            </div>                        
            </div>
            <div class='row ht-row'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg'>{{ tr('Step-by-step guide', 'Passo a passo') }}</div>
            <div class='col-10 q-mt-lg q-mb-xs text-subtitle2 text-grey-4' style='line-height: 24px'>  
                <span class='text-number text-bold text-grey-6'>1. <span class='text-number text-bold text-grey-10'>.</span></span><span><span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> {{ tr('the settings', 'no ícone de configurações') }} <q-icon name='mdi-cog'></q-icon>{{ tr(' icon', ' ') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>2. </span><span class='q-pl-sm'>{{ tr('Pick the folder (or playlist) to tag in the side explorer', 'Escolha no explorer lateral a pasta (ou playlist) a taguear') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>3. </span><span class='q-pl-sm'>{{ tr('Predefine energy level to write to either', 'Configure o nível de energia para gravar em') }} <HelpOpt>Rating</HelpOpt> {{ tr('or a different tag frame as symbol, like *\'s', 'ou outro campo como símbolo (ex: *)') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>4. </span><span class='q-pl-sm'>{{ tr('Predefine', 'Defina') }} <HelpOpt>Mood</HelpOpt> {{ tr('& assign a color,', '(e cor),') }} <HelpOpt>{{ tr('Genre', 'Gênero') }}</HelpOpt> {{ tr('& other characteristics', 'e tags personalizadas') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>5. </span><span class='q-pl-sm'>{{ tr('Key bind them all to a character on your keyboard for quick access', 'Vincule atalhos de teclado para acesso rápido') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>6. </span><span class='q-pl-sm'>{{ tr('Decide where you want all the above data written to', 'Escolha onde cada informação será gravada') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>7. </span><span class='q-pl-sm'>{{ tr('Hit', 'Pressione') }} <HelpKey>{{ tr('spacebar', 'espaço') }}</HelpKey> {{ tr('to play/pause a track - skip through it using the arrow keys', 'para tocar/pausar e use as setas') }} <q-icon name='mdi-arrow-left'></q-icon> <q-icon name='mdi-arrow-right'></q-icon> {{ tr('on your keyboard', 'para avançar') }}</span> <br>
                <span class='text-number text-bold text-grey-6'>8. </span><span class='q-pl-sm'>{{ tr('Tag ‘em quickly using the keyboard', 'Tagueie rapidamente usando os') }} <HelpKey>{{ tr('key', 'atalhos') }}</HelpKey> {{ tr('binds. Or', 'ou') }} <q-icon name='mdi-cursor-default-outline'></q-icon> &<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span></span><br>
            </div>
            </div>
            
            
        </div>

        <!-- Page 2 -->
        <div v-if='page == 1'>
            <HelpRow :title="tr('Tools', 'Ferramentas')">{{ tr(' The', ' O menu') }} <q-badge outline color='primary'><span class='text-grey-3'>{{ tr('Tools', 'Ferramentas') }}</span></q-badge> {{ tr('menu runs', 'roda') }} <b>Auto Tag</b>, <b>Auto Rename</b>, <b>Loudness</b>, <b>{{ tr('Converter', 'Conversor') }}</b>, <b>{{ tr('Analyzer', 'Analisar') }}</b> {{ tr('and', 'e') }} <b>{{ tr('Repair', 'Reparar') }}</b> {{ tr('on the filtered or selected tracks. Right-click a track to play it, edit tags, view the spectrogram, open it in Edit, add it to a playlist or show similar tracks. ', 'nas faixas filtradas ou selecionadas. Clique com o botão direito numa faixa para tocar, editar tags, ver o espectrograma, abrir no Edit, adicionar a uma playlist ou ver faixas parecidas. ') }}</HelpRow>
            <div class='row' style='width: 93%; margin-left:7%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-md' style='line-height: 24px'>{{ tr('Energy', 'Energia') }}</div>
            <div class='col-10 q-mt-md text-subtitle2 text-grey-4' style='line-height: 24px'>{{ tr(' Tag energy level using stars', ' Tagueie o nível de energia usando estrelas') }} <q-icon name='mdi-star'></q-icon>.<br>
                <template v-if='locale !== "pt-BR"'>
                    Some DJ software can’t read out the <HelpOpt>Rating</HelpOpt> tag, or simply don’t have the ability to show it. <br>
                    Then you can alternatively set the output to ‘symbol’ instead. Predefine the symbol (a * for example)<br>
                    Also predefine where to write the energy rating by selecting a proper tag frame. <br>
                </template>
                <template v-else>
                    Alguns softwares de DJ não leem a tag <HelpOpt>Rating</HelpOpt> ou não conseguem exibi-la.<br>
                    Nesse caso, você pode definir a saída como "símbolo" (ex: *) e escolher o campo de tag desejado.
                </template>
            </div>
            </div>
            <div class='row' style='width: 93%; margin-left:7%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px'>Mood</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>{{ tr(' Predefine your moods & additionally color code them. Use key bindings for quick access. ', ' Pré-defina seus moods e associe cores e atalhos para acesso rápido.') }}<br>
                {{ tr('For inspiration what moods you could use, see this', 'Para inspiração, veja esta') }} <span class='clickable doc-link' @click='$1t.url(moodOverview)'>{{ tr('Moods & other characteristics overview ', 'visão geral de Moods e características') }}</span>{{ tr(' ', '.') }}<br>
                {{ tr('Since the native', 'Como a tag nativa') }} <HelpOpt>Mood</HelpOpt> {{ tr('tag isn’t read by any DJ software, we need to write it elsewhere. ', 'não é lida pela maioria dos apps de DJ, grave-a em outro campo.') }}<br>                            
            </div>
            </div>
            <div class='row' style='width: 93%; margin-left:7%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px'>{{ tr('Genre', 'Gênero') }}</div>
            <div class='col-10 q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px'>{{ tr(' If the genre stated in the original', ' Se o gênero original na tag') }} <HelpOpt>Genre</HelpOpt> {{ tr('tag of your tracks, or the ones fetched with', 'ou o obtido pelo') }} <span class='text-subtitle3 text-bold'>AUTO TAG</span> {{ tr('are still not to your liking, ', 'não estiver do seu agrado,') }}<br>
                {{ tr('predefine them in settings', 'pré-defina seus gêneros em configurações') }} <q-icon name='mdi-cog' class='q-mb-xs'></q-icon> > <span class='text-subtitle3 text-bold'>QUICK TAG</span>.<br>
                                            
                <span class='text-subtitle2 text-grey-4'>{{ tr(' Tip: When keybinding, use', ' Dica: use') }} <HelpKey>SHIFT</HelpKey> + <HelpKey>{{ tr('CHARACTER', 'TECLA') }}</HelpKey> {{ tr('for a genre. This way you can keep a', 'para gêneros e deixe a') }} <HelpKey>{{ tr('CHARACTER', 'TECLA') }}</HelpKey> {{ tr('for moods', 'simples para moods') }}</span>
            </div>
            </div>
            <div class='row' style='width: 93%; margin-left:7%'>
            <div class='col-2 text-subtitle2 text-primary text-bold q-mt-lg' style='line-height: 24px;'>{{ tr('Custom', 'Personalizado') }}</div>
            <div class='col-10 q-mb-md q-mt-lg text-subtitle2 text-grey-4' style='line-height: 24px;'>{{ tr(' Whatever you want! Focus on different elements like vibe, instruments, vocals, time to play or situation, etc. ', ' O que você quiser! Foque em clima, instrumentos, vocais, momento do set, situação, etc. ') }}</div>
            </div>
            <div class='bg-darker text-subtitle2 text-grey-6 q-px-md q-py-md q-my-md text-center'>
                <DJAppIcons></DJAppIcons>                                                                           
            </div>
            <div class='text-subtitle3 text-grey-5 text-center text-caption' style='line-height: 24px'>{{ tr(' Which tag frames can be read by your DJ app?', ' Quais campos de tag seu app de DJ consegue ler?') }}<span class='text-grey-6 keybind-icon text-caption text-bold'>{{ tr('CLICK', 'CLIQUE') }}</span> {{ tr('on the icon of the app above', 'no ícone do app acima') }}<br>
                {{ tr('Also shows you recommended tags to use ', 'Também mostra as tags recomendadas para usar ') }}</div>
            
                                    
        </div>

    </q-card-section>
</div>
</template>

<script lang='ts' setup>
import HelpHeader from './HelpHeader.vue';
import HelpKey from './HelpKey.vue';
import HelpOpt from './HelpOpt.vue';
import HelpRow from './HelpRow.vue';
import DJAppIcons from '../DJAppIcons.vue';
import { get1t } from '../../scripts/onetagger';
import { useHelpText } from './helpText';
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const $1t = get1t();
const tr = useHelpText();
const { locale } = useI18n();
const moodOverview = 'https://docs.google.com/spreadsheets/d/1wYokScjoS5Xb1IvqFMXbSbknrXJ7bySLLihTucOS4qY/edit?usp=sharing';
</script>

<style scoped>
/* The rows of the table start under the second column */
.ht-row { width: 93%; margin-left: 7%; margin-top: -1px; }
</style>
