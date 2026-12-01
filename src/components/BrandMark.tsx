import { useId } from "react";
import {
  BRAND_PRESETS,
  DEFAULT_BRAND_COLOR,
  resolveBrandPalette,
} from "../lib/brandPalette";

export const ROSETTE_PATH_D =
  "M -4 -14 L -7 -44 C -7 -47 -3 -49 0 -49 C 3 -49 6 -47 6 -44 L 4 -15 L 18 -40 C 20 -43 24 -43 27 -41 C 30 -39 31 -36 29 -33 L 14 -10 L 39 -25 C 42 -27 46 -26 48 -23 C 50 -20 49 -16 46 -14 L 19 -3 L 46 -3 C 49 -3 51 0 51 3 C 51 6 49 9 46 9 L 18 7 L 42 19 C 45 21 46 25 44 28 C 42 31 38 32 35 30 L 12 14 L 29 36 C 31 39 30 43 27 45 C 24 47 20 46 18 43 L 4 17 L 5 44 C 5 47 2 49 -1 49 C -4 49 -7 47 -7 44 L -4 16 L -21 40 C -23 43 -27 43 -30 41 C -33 39 -34 35 -32 32 L -13 10 L -38 22 C -41 24 -45 22 -47 19 C -49 16 -48 12 -45 10 L -18 2 L -45 -2 C -48 -2 -50 -5 -50 -8 C -50 -11 -48 -14 -45 -14 L -18 -9 L -40 -26 C -43 -28 -43 -32 -41 -35 C -39 -38 -35 -39 -32 -37 L -11 -17 L -24 -40 C -26 -43 -24 -47 -21 -49 C -18 -51 -14 -50 -12 -47 Z";

/**
 * Rainbow stops for the app emblem, from bottom-left to top-right, built from
 * the vivid profile presets so the app logo carries every profile color.
 */
export const RAINBOW_STOPS: readonly string[] = [
  "emeraude",
  "bleu",
  "violet",
  "terracotta",
  "ambre",
].map((id) => BRAND_PRESETS.find((p) => p.id === id)?.bg ?? DEFAULT_BRAND_COLOR);

/** Rosette fills used on the rainbow background (white tones read on every hue). */
const RAINBOW_FILLS = {
  back: "rgba(255, 255, 255, 0.5)",
  mid: "rgba(255, 255, 255, 0.78)",
  front: "#FFFFFF",
};

export interface BrandMarkProps {
  color?: string;
  size?: number;
  className?: string;
  label?: string;
  showBackground?: boolean;
  compact?: boolean;
  /** App emblem: diagonal multicolor gradient background instead of a flat color. */
  rainbow?: boolean;
}

/**
 * Official Claude Multi-Account Launcher emblem: a diagonal stack of three
 * organic 12-branch rosettes separated by background-colored gaps.
 */
export function BrandMark({
  color = DEFAULT_BRAND_COLOR,
  size = 96,
  className = "",
  label = "Claude Multi-Account Launcher",
  showBackground = true,
  compact = false,
  rainbow = false,
}: BrandMarkProps) {
  const rawId = useId();
  const uid = rawId.replace(/:/g, "");
  const rosetteId = `rosace-${uid}`;
  const gradientId = `arc-${uid}`;
  const palette = resolveBrandPalette(color);
  const strokeWidth = compact ? 12 : 11;

  const fills = rainbow
    ? RAINBOW_FILLS
    : { back: palette.back, mid: palette.mid, front: palette.front };

  const layers = compact
    ? [
        { transform: "translate(85, 39) scale(0.58) rotate(14)", fill: fills.back },
        { transform: "translate(72, 52) scale(0.73) rotate(-8)", fill: fills.mid },
        { transform: "translate(55, 70) scale(0.84)", fill: fills.front },
      ]
    : [
        { transform: "translate(83, 41) scale(0.54) rotate(14)", fill: fills.back },
        { transform: "translate(71, 53) scale(0.68) rotate(-8)", fill: fills.mid },
        { transform: "translate(56, 69) scale(0.78)", fill: fills.front },
      ];

  const inset = compact ? 2 : 6;
  const side = compact ? 124 : 116;

  return (
    <svg
      xmlns="http://www.w3.org/2000/svg"
      viewBox="0 0 128 128"
      width={size}
      height={size}
      role="img"
      aria-label={label}
      className={className}
    >
      <defs>
        <g id={rosetteId}>
          <path d={ROSETTE_PATH_D} />
        </g>
        {rainbow && (
          <>
            <linearGradient
              id={gradientId}
              gradientUnits="userSpaceOnUse"
              x1={inset}
              y1={inset + side}
              x2={inset + side}
              y2={inset}
            >
              {RAINBOW_STOPS.map((stop, i) => (
                <stop
                  key={stop}
                  offset={i / (RAINBOW_STOPS.length - 1)}
                  stopColor={stop}
                />
              ))}
            </linearGradient>
            {/* Each layer is cut by the outlines of the layers drawn above it,
                so the gaps show the gradient instead of a flat color. */}
            {layers.map((_, index) => (
              <mask
                key={index}
                id={`${gradientId}-m${index}`}
                maskUnits="userSpaceOnUse"
                x="0"
                y="0"
                width="128"
                height="128"
              >
                <rect width="128" height="128" fill="white" />
                {layers.slice(index + 1).map((above, j) => (
                  <g key={j} transform={above.transform}>
                    <use
                      href={`#${rosetteId}`}
                      fill="black"
                      stroke="black"
                      strokeWidth={strokeWidth}
                      strokeLinejoin="round"
                    />
                  </g>
                ))}
              </mask>
            ))}
          </>
        )}
      </defs>

      {showBackground && (
        <rect
          x={inset}
          y={inset}
          width={side}
          height={side}
          rx={28}
          fill={rainbow ? `url(#${gradientId})` : palette.bg}
        />
      )}

      {rainbow
        ? layers.map((layer, index) => (
            <g key={index} mask={`url(#${gradientId}-m${index})`}>
              <g transform={layer.transform}>
                <use href={`#${rosetteId}`} fill={layer.fill} />
              </g>
            </g>
          ))
        : layers.map((layer, index) => (
            <g key={index} transform={layer.transform}>
              <use
                href={`#${rosetteId}`}
                fill="none"
                stroke={palette.bg}
                strokeWidth={strokeWidth}
                strokeLinejoin="round"
              />
              <use href={`#${rosetteId}`} fill={layer.fill} />
            </g>
          ))}
    </svg>
  );
}

export default BrandMark;
