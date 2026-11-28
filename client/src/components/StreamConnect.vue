<template>
<div class='stream-connect q-mx-auto q-py-md'>
    <div class='row items-center q-mb-md'>
        <q-icon :name='info.icon' size='md' :style='`color: ${info.color}`' class='q-mr-sm'></q-icon>
        <div class='text-h6 text-weight-bold'>{{ t('stream.connectTitle', { name: info.name }) }}</div>
    </div>
    <div class='text-subtitle2 text-grey-5 q-mb-md'>{{guide.intro}}</div>

    <!-- Disconnected by expired / revoked session -->
    <q-banner v-if='status?.lastError && !p.loginPending' dense rounded class='bg-amber-10 text-white q-mb-md'>
        <template v-slot:avatar><q-icon name='mdi-link-off'></q-icon></template>
        {{ t('stream.disconnected', { error: status.lastError }) }}
    </q-banner>

    <!-- Steps -->
    <q-list dense class='q-mb-md'>
        <q-item v-for='(step, i) in guide.steps' :key='i' class='q-px-none'>
            <q-item-section side top class='q-pr-sm'>
                <div class='stream-step-number text-weight-bold'>{{i + 1}}</div>
            </q-item-section>
            <q-item-section>
                <div class='text-body2 text-grey-4'>
                    <template v-for='(part, j) in step' :key='j'>
                        <span v-if='typeof part == "string"'>{{part}}</span>
                        <span v-else-if='part.link' class='doc-link clickable' @click='$1t.url(part.link)'>{{part.text}}<q-icon name='mdi-open-in-new' size='xs' class='q-ml-xs'></q-icon></span>
                        <span v-else-if='part.code' class='monospace text-white stream-code'>{{part.code}}</span>
                        <span v-else-if='part.redirect' class='monospace text-white stream-code selectable'>
                            {{status?.redirectUri}}
                            <q-btn flat dense round size='xs' icon='mdi-content-copy' @click='copy(status?.redirectUri)'><q-tooltip>{{ t('stream.copy') }}</q-tooltip></q-btn>
                        </span>
                        <b v-else-if='part.bold' class='text-white'>{{part.bold}}</b>
                    </template>
                </div>
            </q-item-section>
        </q-item>
    </q-list>

    <div v-for='(note, i) in guide.notes' :key='"n"+i' class='text-caption text-amber-5 q-mb-xs'>
        <q-icon name='mdi-information-outline' class='q-mr-xs'></q-icon>{{note}}
    </div>

    <!-- No credentials required (SoundCloud, Bandcamp) -->
    <template v-if='platform == "soundcloud" || platform == "bandcamp"'>
        <div class='text-body2 text-grey-4 q-mt-md'>
            {{ t('stream.noAuth', { name: info.name }) }}
        </div>
    </template>

    <!-- API key only (YouTube) -->
    <template v-else-if='apiKeyOnly'>
        <div class='q-mt-lg'>
            <q-input v-model='apiKey' outlined dense type='password' :disable='p.saving' @keyup.enter='saveApiKey'
                :label='status?.hasApiKey ? t("stream.apiKeySaved") : t("stream.apiKey")'></q-input>
        </div>
        <div class='row items-center q-mt-md q-gutter-sm'>
            <q-btn push color='primary' class='text-black text-weight-bold' icon='mdi-key' :label='t("stream.saveKey")' :loading='p.saving' :disable='!apiKey.trim()' @click='saveApiKey'></q-btn>
            <q-btn v-if='status?.hasApiKey' flat color='grey-4' icon='mdi-delete-outline' :label='t("stream.removeKey")' :disable='p.saving' @click='removeApiKey'></q-btn>
        </div>
    </template>

    <!-- OAuth login -->
    <template v-else>
        <div class='q-mt-lg q-gutter-sm'>
            <q-input v-model='clientId' outlined dense label='Client ID' :disable='p.loginPending'></q-input>
            <q-input
                v-if='platform == "tidal"'
                v-model='clientSecret'
                outlined
                dense
                :type='showSecret ? "text" : "password"'
                :label='status?.hasSecret ? t("stream.clientSecretSaved") : "Client Secret"'
                :disable='p.loginPending'
            >
                <template v-slot:append>
                    <q-btn flat dense round size='sm' :icon='showSecret ? "mdi-eye-off" : "mdi-eye"' @click='showSecret = !showSecret'></q-btn>
                </template>
            </q-input>
            <q-select
                v-if='platform == "tidal"'
                v-model='$1t.settings.value.streamTidalQuality'
                :options='[
                    { label: "LOSSLESS (FLAC)", value: "LOSSLESS" },
                    { label: "HIGH (320 kbps AAC)", value: "HIGH" }
                ]'
                emit-value
                map-options
                outlined
                dense
                :label='t("stream.tidalQualityLabel")'
                @update:model-value='$1t.saveSettings(false)'
            ></q-select>
        </div>
        <div class='row items-center q-mt-md q-gutter-sm'>
            <q-btn push color='primary' class='text-black text-weight-bold' icon='mdi-login' :label='t("stream.saveAndConnect")' :loading='p.loginPending' :disable='!clientId.trim()' @click='connect'></q-btn>
            <q-btn v-if='p.loginPending' flat color='grey-4' icon='mdi-close' :label='t("common.cancel")' @click='cancelLogin(platform)'></q-btn>
        </div>
    </template>

    <!-- Waiting for the browser -->
    <div v-if='p.loginPending' class='stream-login-wait q-mt-md q-pa-sm'>
        <div class='text-body2 text-grey-4'>
            <q-spinner size='14px' color='primary' class='q-mr-xs'></q-spinner>
            {{ t('stream.waitingLogin') }}
            <span v-if='p.loginUrl' class='doc-link clickable q-ml-sm' @click='$1t.url(p.loginUrl!)'>{{ t('stream.openLoginAgain') }}</span>
        </div>
        <div v-if='platform == "tidal" && (p.userCode || status?.userCode)' class='text-body2 text-grey-3 q-mt-xs'>
            {{ t('stream.deviceCode') }} <span class='monospace text-primary text-weight-bold stream-code selectable'>{{p.userCode || status?.userCode}}</span>
        </div>
        <div v-if='platform != "tidal"' class='text-caption text-grey-6 q-mt-xs'>
            {{ t('stream.oauthErrorHint', { name: info.name }) }}
        </div>
        <div v-else class='text-caption text-grey-6 q-mt-xs'>
            {{ t('stream.tidalAuthHint') }}
        </div>
    </div>

    <!-- Last login attempt failed -->
    <q-banner v-if='!p.loginPending && status?.loginError' dense rounded class='bg-red-10 text-white q-mt-md'>
        <template v-slot:avatar><q-icon name='mdi-alert-circle'></q-icon></template>
        {{status.loginError}}
    </q-banner>
    <q-banner v-if='!p.loginPending && !p.saving && p.error && !status?.loginError' dense rounded class='bg-red-10 text-white q-mt-md'>
        <template v-slot:avatar><q-icon name='mdi-alert-circle'></q-icon></template>
        {{p.error}}
        <template v-slot:action><q-btn flat dense icon='mdi-close' @click='p.error = undefined'></q-btn></template>
    </q-banner>
    <div class='text-caption text-grey-7 q-mt-md'>
        {{ t('stream.localCredsNote') }}
    </div>
</div>
</template>

<script lang='ts' setup>
import { computed, ref, watch } from 'vue';
import { useQuasar } from 'quasar';
import { get1t } from '../scripts/onetagger';
import { useI18n } from '../scripts/i18n';
import { PLATFORMS, Platform, streamState, streamSend, login, cancelLogin } from '../scripts/stream';

/// Text, link, inline code, redirect URI or bold text
type Part = string | { link?: string, text?: string, code?: string, redirect?: boolean, bold?: string };
interface Guide { intro: string, steps: Part[][], notes: string[] }

const GUIDES_EN: Record<Platform, Guide> = {
    spotify: {
        intro: 'Browse your Spotify playlists and liked songs, search the catalog and find the tracks on other platforms.',
        steps: [
            ['Open the ', { link: 'https://developer.spotify.com/dashboard', text: 'Spotify Developer Dashboard' }, ', log in and click ', { bold: 'Create app' }, '.'],
            ['Fill in name and description, select ', { bold: 'Web API' }, ' and add this Redirect URI (exactly, ', { code: 'localhost' }, ' is not allowed): ', { redirect: true }],
            ['In the app go to ', { bold: 'Settings → User Management' }, ' and add the name and e-mail of every Spotify account that will log in (up to 5).'],
            ['Copy the ', { bold: 'Client ID' }, ' from the app settings, paste it below and click Save & Connect. The Client Secret is not needed.'],
        ],
        notes: [
            'Since February 2026 Spotify requires the app owner to have Spotify Premium for apps in Development Mode.',
            'Only playlists you own or collaborate on show their tracks, Spotify hides the items of other playlists.',
        ],
    },
    tidal: {
        intro: 'Browse your TIDAL collection and playlists, search the catalog, look tracks up by ISRC, and play full tracks.',
        steps: [
            ['Default TIDAL credentials are already filled in. Click ', { bold: 'Save & Connect' }, ' below to start device authorization.'],
            ['Log in with your TIDAL account on the page that opens in your browser and confirm access.'],
        ],
        notes: [],
    },
    soundcloud: {
        intro: 'Search SoundCloud tracks, sets and artists or paste public and private share links, with no credentials or login required. SoundCloud has no ISRC search, so tracks are matched by name.',
        steps: [
            ['Connection uses SoundCloud public v2 API with automatic ', { code: 'client_id' }, ' discovery, no app or credentials needed.'],
            ['Search directly in the sidebar or paste a SoundCloud URL (track, set/album, artist or private link with ', { code: 'secret_token' }, ').'],
        ],
        notes: [
            'Preview-only (Go+) tracks play 30 s, and tracks blocked in your country will not play.',
        ],
    },
    bandcamp: {
        intro: 'Search Bandcamp tracks, albums and artists or paste links for tracks, albums, discographies or Bandcamp Weekly, with no credentials required.',
        steps: [
            ['Extraction reads embedded public data (', { code: 'data-tralbum' }, ', ', { code: 'data-embed' }, ', ', { code: 'data-blob' }, ') and the public Bandcamp Weekly API.'],
            ['Search in the sidebar or paste a Bandcamp URL (track, album, artist/label or ', { code: 'bandcamp.com/radio?show=...' }, ' episode).'],
        ],
        notes: [
            'Streaming and free download availability depend on permissions set by the artist/label on Bandcamp.',
        ],
    },
    youtube: {
        intro: 'YouTube search works without a key. An API key is optional: with it, search uses the official API and shows only videos playable inside the app. YouTube has no ISRC, so tracks are matched by name.',
        steps: [
            ['Open the Google Cloud console: ', { link: 'https://console.cloud.google.com/', text: 'console.cloud.google.com' }],
            ['Create or select a project.'],
            ['In the left menu, go to ', { bold: 'APIs & Services' }, ' > ', { link: 'https://console.cloud.google.com/apis/library', text: 'Library' }, '.'],
            ['Search for ', { link: 'https://console.cloud.google.com/apis/library/youtube.googleapis.com', text: 'YouTube Data API v3' }, ' and click ', { bold: 'Enable' }, '.'],
            ['Then in ', { bold: 'APIs & Services' }, ' > ', { link: 'https://console.cloud.google.com/apis/credentials', text: 'Credentials' }, ', click ', { bold: 'Create credentials' }, ' > ', { bold: 'API key' }, '.'],
            ['Copy the generated key and paste it below.'],
            ['Optional: under ', { bold: 'API restrictions' }, ', restrict the key to ', { bold: 'YouTube Data API v3' }, '. Under "Application restrictions" keep ', { bold: 'None' }, ': the app calls the API from your computer, and website/domain restrictions block calls.'],
        ],
        notes: [
            'Free quota is 10,000 units per day and each search costs 100 (about 100 searches/day; checking a track on YouTube counts as one search).',
            'With an API key you can search, but cannot view your YouTube playlists.',
            'Without a key, the app uses the same search as youtube.com: no quota, but it is not an official API and may break if YouTube changes.',
        ],
    },
};

const GUIDES_PT: Record<Platform, Guide> = {
    spotify: {
        intro: 'Navegue pelas suas playlists e músicas curtidas do Spotify, pesquise no catálogo e encontre as faixas em outras plataformas.',
        steps: [
            ['Abra o ', { link: 'https://developer.spotify.com/dashboard', text: 'Spotify Developer Dashboard' }, ', faça login e clique em ', { bold: 'Create app' }, '.'],
            ['Preencha nome e descrição, selecione ', { bold: 'Web API' }, ' e adicione esta Redirect URI (exatamente, ', { code: 'localhost' }, ' não é permitido): ', { redirect: true }],
            ['No app, vá em ', { bold: 'Settings → User Management' }, ' e adicione o nome e e-mail de cada conta Spotify que fará login (até 5).'],
            ['Copie o ', { bold: 'Client ID' }, ' nas configurações do app, cole abaixo e clique em Salvar e Conectar. O Client Secret não é necessário.'],
        ],
        notes: [
            'Desde fevereiro de 2026 o Spotify exige que o dono do app tenha Spotify Premium para apps em Modo de Desenvolvimento.',
            'Apenas playlists próprias ou colaborativas exibem suas faixas; o Spotify oculta itens de outras playlists.',
        ],
    },
    tidal: {
        intro: 'Navegue pela sua coleção e playlists do TIDAL, pesquise no catálogo, busque faixas por ISRC e reproduza faixas completas.',
        steps: [
            ['As credenciais padrão do TIDAL já estão preenchidas. Clique em ', { bold: 'Salvar e Conectar' }, ' abaixo para iniciar a autorização do dispositivo.'],
            ['Faça login com sua conta TIDAL na página que abrir no navegador e confirme o acesso.'],
        ],
        notes: [],
    },
    soundcloud: {
        intro: 'Pesquise faixas, sets e artistas no SoundCloud ou cole links públicos e privados compartilhados, sem precisar de credenciais ou login. O SoundCloud não tem busca por ISRC, então as faixas são comparadas pelo nome.',
        steps: [
            ['A conexão usa a API pública v2 do SoundCloud com descoberta automática de ', { code: 'client_id' }, ', sem necessidade de criar app ou informar credenciais.'],
            ['Pesquise diretamente na barra lateral ou cole uma URL do SoundCloud (faixa, set/álbum, artista ou link privado com ', { code: 'secret_token' }, ').'],
        ],
        notes: [
            'Faixas só de prévia (Go+) tocam 30 s, e faixas bloqueadas no seu país não tocam.',
        ],
    },
    bandcamp: {
        intro: 'Pesquise faixas, álbuns e artistas no Bandcamp ou cole links de faixas, álbuns, discografias ou Bandcamp Weekly, sem precisar de credenciais.',
        steps: [
            ['A extração lê os dados públicos embutidos (', { code: 'data-tralbum' }, ', ', { code: 'data-embed' }, ', ', { code: 'data-blob' }, ') e a API pública do Bandcamp Weekly.'],
            ['Pesquise na barra lateral ou cole uma URL do Bandcamp (faixa, álbum, artista/selo ou episódio ', { code: 'bandcamp.com/radio?show=...' }, ').'],
        ],
        notes: [
            'A disponibilidade de streaming e downloads gratuitos depende das permissões configuradas pelo artista/selo no Bandcamp.',
        ],
    },
    youtube: {
        intro: 'A busca do YouTube já funciona sem chave. A chave de API é opcional: com ela a busca usa a API oficial e mostra só vídeos que tocam dentro do app. O YouTube não tem ISRC, então as faixas são comparadas pelo nome.',
        steps: [
            ['Acesse o console do Google Cloud: ', { link: 'https://console.cloud.google.com/', text: 'console.cloud.google.com' }],
            ['Crie ou selecione um projeto.'],
            ['No menu lateral, vá em ', { bold: 'APIs e serviços' }, ' > ', { link: 'https://console.cloud.google.com/apis/library', text: 'Biblioteca' }, '.'],
            ['Procure por ', { link: 'https://console.cloud.google.com/apis/library/youtube.googleapis.com', text: 'YouTube Data API v3' }, ' e clique em ', { bold: 'Ativar' }, '.'],
            ['Depois, em ', { bold: 'APIs e serviços' }, ' > ', { link: 'https://console.cloud.google.com/apis/credentials', text: 'Credenciais' }, ', clique em ', { bold: 'Criar credenciais' }, ' > ', { bold: 'Chave de API' }, '.'],
            ['Copie a chave gerada e cole no campo abaixo.'],
            ['Opcional: em ', { bold: 'Restrições de API' }, ', limite a chave à ', { bold: 'YouTube Data API v3' }, '. Em "Restrições de aplicativo" deixe ', { bold: 'Nenhuma' }, ': o app chama a API pelo computador, e a restrição por site/domínio bloqueia as chamadas.'],
        ],
        notes: [
            'A cota gratuita é de 10.000 unidades por dia e cada busca custa 100 (cerca de 100 buscas por dia; verificar uma faixa no YouTube é uma busca).',
            'Com a chave de API dá para pesquisar, mas não ver suas playlists do YouTube.',
            'Sem chave, o app usa a mesma busca do site youtube.com: sem cota, mas não é uma API oficial e pode parar de funcionar se o YouTube mudar.',
        ],
    },
};

const props = defineProps<{ platform: Platform }>();
const $1t = get1t();
const { t, locale } = useI18n();
const $q = useQuasar();

const info = computed(() => PLATFORMS.find(p => p.id == props.platform)!);
/// YouTube is connected with an API key only
const apiKeyOnly = computed(() => props.platform == 'youtube');
const guide = computed(() => (locale.value === 'pt-BR' ? GUIDES_PT : GUIDES_EN)[props.platform]);
const p = computed(() => streamState.value.platforms[props.platform]);
const status = computed(() => p.value.status);

const clientId = ref(status.value?.clientId ?? '');
const clientSecret = ref('');
const showSecret = ref(false);
// Status can arrive after mount
watch(status, (s) => {
    if (s && !clientId.value) clientId.value = s.clientId;
});
const apiKey = ref('');

function configure() {
    streamSend('streamConfigure', {
        platform: props.platform,
        clientId: clientId.value.trim(),
        clientSecret: clientSecret.value.trim() || null,
        apiKey: apiKey.value.trim() || null,
    });
    clientSecret.value = '';
    apiKey.value = '';
}

function connect() {
    configure();
    p.value.error = undefined;
    login(props.platform);
}

function saveApiKey() {
    if (!apiKey.value.trim()) return;
    p.value.error = undefined;
    p.value.saving = true;
    streamSend('streamConfigure', { platform: props.platform, clientId: status.value?.clientId ?? '', clientSecret: null, apiKey: apiKey.value.trim() });
    apiKey.value = '';
}

function removeApiKey() {
    p.value.error = undefined;
    p.value.saving = true;
    streamSend('streamConfigure', { platform: props.platform, clientId: status.value?.clientId ?? '', clientSecret: null, apiKey: '' });
}

function copy(text?: string) {
    if (!text) return;
    navigator.clipboard.writeText(text).then(() => $q.notify({ message: t('stream.copied'), timeout: 1000, position: 'top-right' }));
}
</script>

<style lang='scss'>
.stream-connect {
    max-width: 720px;
}

.stream-step-number {
    width: 24px;
    height: 24px;
    border-radius: 12px;
    background: #262828;
    color: var(--q-primary);
    text-align: center;
    line-height: 24px;
}

.stream-login-wait {
    background: #262828;
    border-radius: 4px;
}

.stream-code {
    background: #262828;
    padding: 1px 6px;
    border-radius: 3px;
}
</style>
