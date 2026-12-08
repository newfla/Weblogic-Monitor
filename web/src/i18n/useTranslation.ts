import { useTranslation as useI18nTranslation } from 'react-i18next';
import en from './locales/en.json';

export type TranslationKeys = keyof typeof en;

export function useTranslation() {
  const { t, i18n } = useI18nTranslation();
  return {
    t: (key: TranslationKeys, options?: any) => t(key, options),
    i18n,
    changeLanguage: i18n.changeLanguage.bind(i18n),
    language: i18n.language,
  };
}