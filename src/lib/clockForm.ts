import type { ClockStatus, DisplayInfo } from "@/types/clock";

export interface HmsParts {
  hours: number;
  minutes: number;
  seconds: number;
}

export function hmsToMs(
  hours: number,
  minutes: number,
  seconds: number,
): number {
  const safeH = Math.max(0, Math.floor(Number.isFinite(hours) ? hours : 0));
  const safeM = Math.max(0, Math.floor(Number.isFinite(minutes) ? minutes : 0));
  const safeS = Math.max(0, Math.floor(Number.isFinite(seconds) ? seconds : 0));
  return (safeH * 3600 + safeM * 60 + safeS) * 1000;
}

export function msToHms(ms: number): HmsParts {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000));
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  return { hours, minutes, seconds };
}

/**
 * Formats a monitor into a friendly Vietnamese label without exposing native device IDs.
 */
export function formatDisplayLabel(
  display: DisplayInfo,
  allDisplays: DisplayInfo[],
): string {
  const sizeLabel = `${display.width}×${display.height}`;
  if (display.isPrimary) {
    return `Màn hình chính (${sizeLabel})`;
  }
  const secondaries = allDisplays.filter((d) => !d.isPrimary);
  const secIndex = secondaries.findIndex((d) => d.id === display.id);
  const displayNumber = secIndex >= 0 ? secIndex + 1 : 1;
  return `Màn hình phụ ${displayNumber} (${sizeLabel})`;
}

export function formatShortDisplayLabel(
  display: DisplayInfo,
  allDisplays: DisplayInfo[],
): string {
  if (display.isPrimary) {
    return "Chính";
  }
  const secondaries = allDisplays.filter((d) => !d.isPrimary);
  const secIndex = secondaries.findIndex((d) => d.id === display.id);
  const displayNumber = secIndex >= 0 ? secIndex + 1 : 1;
  return `Phụ ${displayNumber}`;
}

const SLOT_POSITIONS: ReadonlyArray<{ x: number; y: number }> = [
  { x: 40, y: 40 },
  { x: 390, y: 40 },
  { x: 40, y: 210 },
  { x: 390, y: 210 },
];

export function getDefaultSlotPosition(slot: number): { x: number; y: number } {
  const index = Math.max(0, Math.min(SLOT_POSITIONS.length - 1, slot - 1));
  return SLOT_POSITIONS[index] ?? { x: 40, y: 40 };
}

export function isClockActiveStatus(status: ClockStatus | undefined): boolean {
  return status === "RUNNING" || status === "PAUSED" || status === "OVERTIME";
}

export function formatClockStatusLabel(status: ClockStatus | undefined): string {
  switch (status) {
    case "RUNNING":
      return "Đang chạy";
    case "PAUSED":
      return "Đã tạm dừng";
    case "OVERTIME":
      return "Đang quá giờ";
    case "FINISHED":
      return "Đã kết thúc";
    case "IDLE":
    default:
      return "Sẵn sàng";
  }
}
