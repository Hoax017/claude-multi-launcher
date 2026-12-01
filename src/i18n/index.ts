import { useSyncExternalStore } from "react";
import { en, type Messages, type MessageKey } from "./en";
import { zhCN } from "./zh-CN";
import { hi } from "./hi";
import { es } from "./es";
import { fr } from "./fr";
import { ar } from "./ar";
import { bn } from "./bn";
import { ptBR } from "./pt-BR";
import { ru } from "./ru";
import { ur } from "./ur";

export type { MessageKey };

export const LANGUAGES = [
  { code: "en", name: "English" },
  { code: "zh-CN", name: "中文（简体）" },
  { code: "hi", name: "हिन्दी" },
  { code: "es", name: "Español" },
  { code: "fr", name: "Français" },
  { code: "ar", name: "العربية" },
  { code: "bn", name: "বাংলা" },
  { code: "pt-BR", name: "Português (Brasil)" },
  { code: "ru", name: "Русский" },
  { code: "ur", name: "اردو" },
] as const;

export type Language = (typeof LANGUAGES)[number]["code"];

export const DEFAULT_LANGUAGE: Language = "en";

const DICTS: Record<Language, Messages> = {
  en,
  "zh-CN": zhCN,
  hi,
  es,
  fr,
  ar,
  bn,
  "pt-BR": ptBR,
  ru,
  ur,
};

const RTL = new Set<Language>(["ar", "ur"]);
const STORAGE_KEY = "launcher.language";

export function normalizeLanguage(code: string | null | undefined): Language {
  const found = LANGUAGES.find((l) => l.code.toLowerCase() === (code ?? "").toLowerCase());
  return found ? found.code : DEFAULT_LANGUAGE;
}

function initialLanguage(): Language {
  try {
    return normalizeLanguage(localStorage.getItem(STORAGE_KEY));
  } catch {
    return DEFAULT_LANGUAGE;
  }
}

let current: Language = initialLanguage();
const listeners = new Set<() => void>();

function applyToDocument(lang: Language) {
  document.documentElement.lang = lang;
  document.documentElement.dir = RTL.has(lang) ? "rtl" : "ltr";
}
applyToDocument(current);

export function getLanguage(): Language {
  return current;
}

/** Switches the UI language (both windows share the localStorage cache). */
export function setLanguage(code: string | null | undefined) {
  const next = normalizeLanguage(code);
  try {
    localStorage.setItem(STORAGE_KEY, next);
  } catch {
    /* storage unavailable */
  }
  if (next === current) return;
  current = next;
  applyToDocument(next);
  listeners.forEach((fn) => fn());
}

function subscribe(fn: () => void) {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

export type Vars = Record<string, string | number>;

function interpolate(text: string, vars?: Vars): string {
  if (!vars) return text;
  return text.replace(/\{(\w+)\}/g, (m, k: string) => (k in vars ? String(vars[k]) : m));
}

/**
 * Translates `key`. With a numeric `count` var, looks up `key_<plural category>`
 * first (Intl.PluralRules: zero/one/two/few/many/other), then `key_other`.
 */
export function t(key: MessageKey, vars?: Vars): string {
  const dict = DICTS[current] as Record<string, string>;
  const base = en as Record<string, string>;
  let text: string | undefined;
  if (vars && typeof vars.count === "number") {
    const cat = new Intl.PluralRules(current).select(vars.count);
    text = dict[`${key}_${cat}`] ?? dict[`${key}_other`] ?? base[`${key}_${cat}`] ?? base[`${key}_other`];
  }
  text ??= dict[key] ?? base[key] ?? key;
  return interpolate(text, vars);
}

/** Re-renders the calling component when the language changes. */
export function useT() {
  useSyncExternalStore(subscribe, getLanguage, getLanguage);
  return t;
}

export function useLanguage(): Language {
  return useSyncExternalStore(subscribe, getLanguage, getLanguage);
}

/** Short date + time in the current UI language. */
export function formatDateTime(ms: number): string {
  return new Date(ms).toLocaleString(current, { dateStyle: "short", timeStyle: "short" });
}

/** "5 min ago" style relative age in the current UI language. */
export function formatAge(ms: number): string {
  const min = Math.max(0, Math.round((Date.now() - ms) / 60000));
  const rtf = new Intl.RelativeTimeFormat(current, { numeric: "auto" });
  if (min < 1) return rtf.format(0, "minute");
  if (min < 60) return rtf.format(-min, "minute");
  const h = Math.round(min / 60);
  if (h < 48) return rtf.format(-h, "hour");
  return rtf.format(-Math.round(h / 24), "day");
}
