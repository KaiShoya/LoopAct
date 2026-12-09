import { createContext, useContext } from "react";
import type { Locale } from "../api/types";
import { english } from "./translations";
export const LocaleContext = createContext<Locale>("ja");
export function translator(locale: Locale) {
  return (
    text: string,
    values: Record<string, string | number> = {},
  ): string => {
    const translated = locale === "ja" ? text : (english[text] ?? text);
    return translated.replace(/\{(\w+)\}/g, (token, key: string) =>
      String(values[key] ?? token),
    );
  };
}
export function useTranslation() {
  return translator(useContext(LocaleContext));
}
export function errorText(locale: Locale, message: string): string {
  if (locale === "ja") return message;
  return (
    english[message] ??
    english["もう一度お試しください。続く場合はアプリを再起動してください。"]
  );
}
