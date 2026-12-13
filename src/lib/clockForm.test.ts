import { describe, expect, it } from "vitest";
import {
  formatClockStatusLabel,
  formatDisplayLabel,
  formatShortDisplayLabel,
  getDefaultSlotPosition,
  hmsToMs,
  isClockActiveStatus,
  msToHms,
} from "./clockForm";
import type { DisplayInfo } from "@/types/clock";

describe("clockForm helpers", () => {
  it("converts between HMS and milliseconds", () => {
    expect(hmsToMs(0, 15, 0)).toBe(900_000);
    expect(hmsToMs(1, 2, 3)).toBe(3_723_000);
    expect(hmsToMs(-2, 0, 5)).toBe(5_000);

    expect(msToHms(3_723_000)).toEqual({ hours: 1, minutes: 2, seconds: 3 });
    expect(msToHms(900_000)).toEqual({ hours: 0, minutes: 15, seconds: 0 });
  });

  it("formats friendly Vietnamese monitor labels without native IDs", () => {
    const displays: DisplayInfo[] = [
      {
        id: "\\\\.\\DISPLAY1",
        name: "\\\\.\\DISPLAY1",
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
        scaleFactor: 1,
        isPrimary: true,
      },
      {
        id: "\\\\.\\DISPLAY2",
        name: "\\\\.\\DISPLAY2",
        x: 1920,
        y: 0,
        width: 1366,
        height: 768,
        scaleFactor: 1,
        isPrimary: false,
      },
      {
        id: "\\\\.\\DISPLAY3",
        name: "\\\\.\\DISPLAY3",
        x: 3286,
        y: 0,
        width: 1920,
        height: 1080,
        scaleFactor: 1,
        isPrimary: false,
      },
    ];

    expect(formatDisplayLabel(displays[0]!, displays)).toBe(
      "Màn hình chính (1920×1080)",
    );
    expect(formatDisplayLabel(displays[1]!, displays)).toBe(
      "Màn hình phụ 1 (1366×768)",
    );
    expect(formatDisplayLabel(displays[2]!, displays)).toBe(
      "Màn hình phụ 2 (1920×1080)",
    );
    expect(formatShortDisplayLabel(displays[0]!, displays)).toBe("Chính");
    expect(formatShortDisplayLabel(displays[1]!, displays)).toBe("Phụ 1");
    expect(formatShortDisplayLabel(displays[2]!, displays)).toBe("Phụ 2");
  });

  it("returns staggered slot positions and active status flags", () => {
    expect(getDefaultSlotPosition(1)).toEqual({ x: 40, y: 40 });
    expect(getDefaultSlotPosition(2)).toEqual({ x: 390, y: 40 });
    expect(getDefaultSlotPosition(3)).toEqual({ x: 40, y: 210 });
    expect(getDefaultSlotPosition(4)).toEqual({ x: 390, y: 210 });

    expect(isClockActiveStatus("IDLE")).toBe(false);
    expect(isClockActiveStatus("FINISHED")).toBe(false);
    expect(isClockActiveStatus("RUNNING")).toBe(true);
    expect(isClockActiveStatus("PAUSED")).toBe(true);
    expect(isClockActiveStatus("OVERTIME")).toBe(true);

    expect(formatClockStatusLabel("OVERTIME")).toBe("Đang quá giờ");
  });
});
