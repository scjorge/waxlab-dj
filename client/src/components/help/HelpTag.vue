<!-- Help dialog content for the tag screen -->
<template>
<div>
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
</template>

<script lang='ts' setup>
import DJAppIcons from '../DJAppIcons.vue';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const $1t = get1t();
const { locale } = useI18n();
const moodOverview = 'https://docs.google.com/spreadsheets/d/1wYokScjoS5Xb1IvqFMXbSbknrXJ7bySLLihTucOS4qY/edit?usp=sharing';
</script>
