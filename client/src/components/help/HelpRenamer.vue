<!-- Help dialog content for the renamer screen -->
<template>
<div>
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
</template>

<script lang='ts' setup>
import { ref } from 'vue';
import HelpRenamerExamples from '../HelpRenamerExamples.vue';
import RenamerTokenName from '../RenamerTokenName.vue';
import { get1t } from '../../scripts/onetagger';
import { useI18n } from '../../scripts/i18n';

defineProps<{ page: number; pages: number }>();

const $1t = get1t();
const { locale } = useI18n();
const renamerDoc = ref<any | undefined>(undefined);
</script>
