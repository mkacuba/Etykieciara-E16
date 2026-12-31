import lang_en from "$/locale/dicts/en.json";
import lang_pl from "$/locale/dicts/pl.json";

export type TranslationKey = keyof typeof lang_en;
export type TranslationDict = Record<TranslationKey, string>;

export const langPack = {
  en: lang_en,
  pl: lang_pl as TranslationDict,
} as const;

export type SupportedLanguage = keyof typeof langPack;

export const languageNames = Object.assign(
  {},
  ...Object.entries(langPack).map(([k, v]) => ({
    [k]: v["lang.name"] ?? k,
  })),
) as Record<SupportedLanguage, string>;
