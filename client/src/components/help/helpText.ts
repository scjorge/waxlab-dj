import { useI18n } from '../../scripts/i18n';

/** Help pages keep their text in English and Portuguese side by side: `tr('English', 'Português')`. */
export function useHelpText() {
    const { locale } = useI18n();
    return (en: string, pt: string) => (locale.value === 'pt-BR' ? pt : en);
}
