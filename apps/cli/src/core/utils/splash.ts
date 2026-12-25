import { getThemeTokens } from "../theme/index.js";

/**
 * Hand-drawn ASCII "ravel" wordmark for boot splash, shutdown splash,
 * and landing surfaces.
 */
export const BIG_WORDMARK = [
  "██████╗   █████╗  ██╗   ██╗ ███████╗ ██╗     ",
  "██╔══██╗ ██╔══██╗ ██║   ██║ ██╔════╝ ██║     ",
  "██████╔╝ ███████║ ██║   ██║ █████╗   ██║     ",
  "██╔══██╗ ██╔══██║ ╚██╗ ██╔╝ ██╔══╝   ██║     ",
  "██║  ██║ ██║  ██║  ╚████╔╝  ███████╗ ███████╗",
  "╚═╝  ╚═╝ ╚═╝  ╚═╝   ╚═══╝   ╚══════╝ ╚══════╝",
];

/** Compact fallback for narrow terminals. */
export const SMALL_WORDMARK = [
  "█▀▀▄ ▄▀▀▄ █  █ █▀▀▀ █   ",
  "█▄▄▀ █▄▄█ ▀▄▄▀ █▀▀  █   ",
  "█  █ █  █  ▀▀  ▀▀▀▀ ▀▀▀▀",
];

/** Minimal 3-row box-drawing wordmark. */
export const WORDMARK = ["╔═╗╔═╗╦  ╦╔═╗╦  ", "╠╦╝╠═╣╚╗╔╝║╣ ║  ", "╩╚═╩ ╩ ╚╝ ╚═╝╩═╝"];

/** Pick the best wordmark for a given terminal width. */
export function pickWordmark(cols: number): string[] {
  const bigW = BIG_WORDMARK[0]?.length ?? 0;
  const smallW = SMALL_WORDMARK[0]?.length ?? 0;
  if (cols >= bigW + 4) return BIG_WORDMARK;
  if (cols >= smallW + 4) return SMALL_WORDMARK;
  return WORDMARK;
}

const GLITCH_POOL = "░▒▓█▄▀▐▌┤├┼─│┌┐└┘╔╗╚╝";

export const WISP_FRAMES = ["~∿~", "∿~∿", "·∿·", "∿·∿"];

export function garble(text: string): string {
  return [...text]
    .map((ch) =>
      ch === " " ? " " : (GLITCH_POOL[Math.floor(Math.random() * GLITCH_POOL.length)] ?? "█"),
    )
    .join("");
}

export interface BrandSegment {
  text: string;
  color: string;
}

/** Theme-aware brand segments — reads active theme at call time */
export function getBrandSegments(): BrandSegment[] {
  const t = getThemeTokens();
  return [
    { text: "by ", color: t.textSecondary },
    { text: "codewith", color: t.brand },
    { text: "evilxd", color: t.brandSecondary },
  ];
}
