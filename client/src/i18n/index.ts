/// Interface texts, one file per feature and language (phase 6.4).
///
/// `en/` defines the keys. Each `pt-BR/` file must have exactly the same keys (checked by the
/// compiler through `satisfies` and by `i18n.spec.ts`, which also checks the `{placeholders}`).
import en_app from './en/app';
import en_errors from './en/errors';
import en_library from './en/library';
import en_explorer from './en/explorer';
import en_playlists from './en/playlists';
import en_discovery from './en/discovery';
import en_tag from './en/tag';
import en_autotagger from './en/autotagger';
import en_tools from './en/tools';
import en_edit from './en/edit';
import en_stream from './en/stream';
import en_player from './en/player';
import en_settings from './en/settings';
import en_jobs from './en/jobs';
import en_standardize from './en/standardize';
import en_export from './en/export';
import en_backup from './en/backup';
import pt_app from './pt-BR/app';
import pt_errors from './pt-BR/errors';
import pt_library from './pt-BR/library';
import pt_explorer from './pt-BR/explorer';
import pt_playlists from './pt-BR/playlists';
import pt_discovery from './pt-BR/discovery';
import pt_tag from './pt-BR/tag';
import pt_autotagger from './pt-BR/autotagger';
import pt_tools from './pt-BR/tools';
import pt_edit from './pt-BR/edit';
import pt_stream from './pt-BR/stream';
import pt_player from './pt-BR/player';
import pt_settings from './pt-BR/settings';
import pt_jobs from './pt-BR/jobs';
import pt_standardize from './pt-BR/standardize';
import pt_export from './pt-BR/export';
import pt_backup from './pt-BR/backup';

export type AppLocale = 'en' | 'pt-BR';

export const FEATURES = ['app', 'errors', 'library', 'explorer', 'playlists', 'discovery', 'tag', 'autotagger', 'tools', 'edit', 'stream', 'player', 'settings', 'jobs', 'standardize', 'export', 'backup'] as const;
export type Feature = typeof FEATURES[number];

/// Texts of each feature, by language
export const byFeature: Record<AppLocale, Record<Feature, Record<string, string>>> = {
    'en': { app: en_app, errors: en_errors, library: en_library, explorer: en_explorer, playlists: en_playlists, discovery: en_discovery, tag: en_tag, autotagger: en_autotagger, tools: en_tools, edit: en_edit, stream: en_stream, player: en_player, settings: en_settings, jobs: en_jobs, standardize: en_standardize, export: en_export, backup: en_backup },
    'pt-BR': { app: pt_app, errors: pt_errors, library: pt_library, explorer: pt_explorer, playlists: pt_playlists, discovery: pt_discovery, tag: pt_tag, autotagger: pt_autotagger, tools: pt_tools, edit: pt_edit, stream: pt_stream, player: pt_player, settings: pt_settings, jobs: pt_jobs, standardize: pt_standardize, export: pt_export, backup: pt_backup },
};

/// All texts of each language in one flat dictionary
export const messages: Record<AppLocale, Record<string, string>> = {
    'en': Object.assign({}, ...Object.values(byFeature.en)),
    'pt-BR': Object.assign({}, ...Object.values(byFeature['pt-BR'])),
};
