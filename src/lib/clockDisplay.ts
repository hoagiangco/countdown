import { formatClockMs } from "@/lib/format";
import type { ClockConfig, ClockTick, WarningLevel } from "@/types/clock";

export const WARNING_COLORS: Record<WarningLevel, string> = {
  normal: "#FFFFFF",
  warning: "#FACC15",
  ended: "#EF4444",
  overtime: "#F87171",
};

export interface ClockDisplayModel {
  timeText: string;
  colorHex: string;
  badgeText: string | null;
  progress: number;
  level: WarningLevel;
}

export function getClockDisplayModel(
  config: ClockConfig | null,
  tick: ClockTick | null,
): ClockDisplayModel {
  const mode = config?.mode ?? "countdown";

  if (mode === "countup") {
    const elapsedMs = tick?.elapsedMs ?? 0;
    const badgeText =
      tick?.status === "PAUSED"
        ? "TẠM DỪNG"
        : tick?.status === "FINISHED"
          ? "ĐÃ DỪNG"
          : null;

    return {
      timeText: formatClockMs(elapsedMs),
      colorHex: WARNING_COLORS.normal,
      badgeText,
      progress: (elapsedMs % 60_000) / 60_000,
      level: "normal",
    };
  }

  const level: WarningLevel = tick?.level ?? "normal";
  const colorHex = WARNING_COLORS[level];

  if (
    tick &&
    (tick.status === "OVERTIME" ||
      (tick.status === "PAUSED" && tick.overtimeMs > 0))
  ) {
    return {
      timeText: formatClockMs(tick.overtimeMs, "+"),
      colorHex,
      badgeText: tick.status === "PAUSED" ? "TẠM DỪNG • QUÁ GIỜ" : "QUÁ GIỜ",
      progress: 1,
      level,
    };
  }

  if (tick?.status === "FINISHED") {
    return {
      timeText: formatClockMs(tick.remainingMs),
      colorHex,
      badgeText: "HẾT GIỜ",
      progress: 0,
      level,
    };
  }

  const durationMs = config?.durationMs ?? 0;
  const remainingMs = tick ? tick.remainingMs : durationMs;
  const progress =
    durationMs > 0 ? Math.min(1, Math.max(0, remainingMs / durationMs)) : 0;

  return {
    timeText: formatClockMs(remainingMs),
    colorHex,
    badgeText: tick?.status === "PAUSED" ? "TẠM DỪNG" : null,
    progress,
    level,
  };
}

export interface FontSizeParams {
  width: number;
  height: number;
  textLength: number;
  isAnalog: boolean;
  hasSubRow: boolean;
  customFontSize: number;
}

export function resolveClockFontSize({
  width,
  height,
  textLength,
  isAnalog,
  hasSubRow,
  customFontSize,
}: FontSizeParams): number {
  if (customFontSize > 0) {
    return Math.min(300, Math.max(16, Math.round(customFontSize)));
  }

  const safeChars = Math.max(5, textLength);
  if (isAnalog) {
    const diameter = Math.max(64, Math.min(width, height));
    const innerAvail = diameter * (hasSubRow ? 0.54 : 0.62);
    const byWidth = innerAvail / (safeChars * 0.62);
    const byHeight = diameter * (hasSubRow ? 0.25 : 0.3);
    return Math.max(14, Math.round(Math.min(byWidth, byHeight)));
  }

  const availW = Math.max(80, width * 0.86);
  const availH = Math.max(36, height * (hasSubRow ? 0.56 : 0.74));
  const byWidth = availW / (safeChars * 0.62);
  return Math.max(18, Math.round(Math.min(byWidth, availH)));
}
