export interface BrandPalette {
  bg: string;
  back: string;
  mid: string;
  front: string;
}

export interface BrandPreset extends BrandPalette {
  id: string;
  label: string;
}

export const DEFAULT_BRAND_COLOR = "#D97757";

export const BRAND_PRESETS: readonly BrandPreset[] = [
  {
    id: "terracotta",
    label: "Terracotta",
    bg: "#D97757",
    back: "#A44B2E",
    mid: "#F4C7B8",
    front: "#FAF3EE",
  },
  {
    id: "bleu",
    label: "Bleu",
    bg: "#2563EB",
    back: "#1D4ED8",
    mid: "#93C5FD",
    front: "#EFF6FF",
  },
  {
    id: "emeraude",
    label: "Émeraude",
    bg: "#059669",
    back: "#047857",
    mid: "#6EE7B7",
    front: "#ECFDF5",
  },
  {
    id: "violet",
    label: "Violet",
    bg: "#7C3AED",
    back: "#5B21B6",
    mid: "#C4B5FD",
    front: "#F5F3FF",
  },
  {
    id: "ambre",
    label: "Ambre",
    bg: "#D97706",
    back: "#B45309",
    mid: "#FCD34D",
    front: "#FFFBEB",
  },
  {
    id: "ardoise",
    label: "Ardoise",
    bg: "#18181B",
    back: "#3F3F46",
    mid: "#A1A1AA",
    front: "#FAFAFA",
  },
];

interface Rgb {
  r: number;
  g: number;
  b: number;
}

function normalizeHex(raw?: string): string | null {
  if (!raw) return null;
  const trimmed = raw.trim().replace(/^#/, "");
  if (/^[0-9a-fA-F]{6}$/.test(trimmed)) {
    return `#${trimmed.toUpperCase()}`;
  }
  if (/^[0-9a-fA-F]{3}$/.test(trimmed)) {
    const expanded = trimmed
      .split("")
      .map((ch) => `${ch}${ch}`)
      .join("");
    return `#${expanded.toUpperCase()}`;
  }
  return null;
}

function hexToRgb(hex: string): Rgb {
  const clean = hex.slice(1);
  return {
    r: parseInt(clean.slice(0, 2), 16),
    g: parseInt(clean.slice(2, 4), 16),
    b: parseInt(clean.slice(4, 6), 16),
  };
}

function rgbToHex({ r, g, b }: Rgb): string {
  const toByte = (v: number) =>
    Math.max(0, Math.min(255, Math.round(v)))
      .toString(16)
      .padStart(2, "0")
      .toUpperCase();
  return `#${toByte(r)}${toByte(g)}${toByte(b)}`;
}

function mixHex(hexA: string, hexB: string, ratioB: number): string {
  const a = hexToRgb(hexA);
  const b = hexToRgb(hexB);
  const ratioA = 1 - ratioB;
  return rgbToHex({
    r: a.r * ratioA + b.r * ratioB,
    g: a.g * ratioA + b.g * ratioB,
    b: a.b * ratioA + b.b * ratioB,
  });
}

function relativeLuminance(hex: string): number {
  const { r, g, b } = hexToRgb(hex);
  const toLinear = (c: number) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * toLinear(r) + 0.7152 * toLinear(g) + 0.0722 * toLinear(b);
}

/**
 * Resolves the 4-tone rosette badge palette for any profile hex color.
 * Returns curated presets when matched and derives balanced tones otherwise.
 */
export function resolveBrandPalette(hexColor?: string): BrandPalette {
  const normalized = normalizeHex(hexColor) ?? DEFAULT_BRAND_COLOR;
  const preset = BRAND_PRESETS.find((item) => item.bg === normalized);
  if (preset) {
    return {
      bg: preset.bg,
      back: preset.back,
      mid: preset.mid,
      front: preset.front,
    };
  }

  const lum = relativeLuminance(normalized);
  if (lum < 0.08) {
    return {
      bg: normalized,
      back: mixHex(normalized, "#FFFFFF", 0.18),
      mid: mixHex(normalized, "#FFFFFF", 0.58),
      front: mixHex(normalized, "#FFFFFF", 0.94),
    };
  }

  return {
    bg: normalized,
    back: mixHex(normalized, "#000000", 0.28),
    mid: mixHex(normalized, "#FFFFFF", 0.58),
    front: mixHex(normalized, "#FFFFFF", 0.9),
  };
}
