import { describe, expect, it } from "vitest";
import {
  getClockDisplayModel,
  resolveClockFontSize,
  WARNING_COLORS,
} from "./clockDisplay";
import type { ClockConfig, ClockTick } from "@/types/clock";

const baseCountdown: ClockConfig = {
  id: "clock-1",
  slot: 1,
  name: "Phiên chính",
  mode: "countdown",
  durationMs: 120_000,
  allowOvertime: true,
  warningMs: 60_000,
  style: "digital",
  monitorId: "\\\\.\\DISPLAY2",
  x: 40,
  y: 40,
  width: 320,
  height: 140,
  visible: true,
  bgOpacity: 75,
  fontSize: 0,
};

describe("getClockDisplayModel", () => {
  it("computes normal and warning countdown models", () => {
    const idleModel = getClockDisplayModel(baseCountdown, null);
    expect(idleModel.timeText).toBe("02:00");
    expect(idleModel.colorHex).toBe(WARNING_COLORS.normal);
    expect(idleModel.progress).toBe(1);
    expect(idleModel.badgeText).toBeNull();

    const warnTick: ClockTick = {
      id: "clock-1",
      status: "RUNNING",
      elapsedMs: 90_000,
      remainingMs: 30_000,
      overtimeMs: 0,
      level: "warning",
      sequence: 5,
    };
    const warnModel = getClockDisplayModel(baseCountdown, warnTick);
    expect(warnModel.timeText).toBe("00:30");
    expect(warnModel.colorHex).toBe(WARNING_COLORS.warning);
    expect(warnModel.progress).toBeCloseTo(0.25);
  });

  it("shows QUÁ GIỜ and +mm:ss for overtime and paused-in-overtime", () => {
    const otTick: ClockTick = {
      id: "clock-1",
      status: "OVERTIME",
      elapsedMs: 135_000,
      remainingMs: 0,
      overtimeMs: 15_000,
      level: "overtime",
      sequence: 10,
    };
    const otModel = getClockDisplayModel(baseCountdown, otTick);
    expect(otModel.timeText).toBe("+00:15");
    expect(otModel.colorHex).toBe(WARNING_COLORS.overtime);
    expect(otModel.badgeText).toBe("QUÁ GIỜ");
    expect(otModel.progress).toBe(1);

    const pausedOt = getClockDisplayModel(baseCountdown, {
      ...otTick,
      status: "PAUSED",
    });
    expect(pausedOt.timeText).toBe("+00:15");
    expect(pausedOt.badgeText).toBe("TẠM DỪNG • QUÁ GIỜ");
  });

  it("shows HẾT GIỜ when countdown finished", () => {
    const finTick: ClockTick = {
      id: "clock-1",
      status: "FINISHED",
      elapsedMs: 120_000,
      remainingMs: 0,
      overtimeMs: 0,
      level: "ended",
      sequence: 12,
    };
    const finModel = getClockDisplayModel(baseCountdown, finTick);
    expect(finModel.timeText).toBe("00:00");
    expect(finModel.colorHex).toBe(WARNING_COLORS.ended);
    expect(finModel.badgeText).toBe("HẾT GIỜ");
    expect(finModel.progress).toBe(0);
  });

  it("keeps countup always white and wraps progress every 60s", () => {
    const upConfig: ClockConfig = { ...baseCountdown, mode: "countup" };
    const upTick: ClockTick = {
      id: "clock-1",
      status: "RUNNING",
      elapsedMs: 75_000,
      remainingMs: 0,
      overtimeMs: 0,
      level: "overtime", // even if malformed, countup enforces normal white
      sequence: 3,
    };
    const upModel = getClockDisplayModel(upConfig, upTick);
    expect(upModel.timeText).toBe("01:15");
    expect(upModel.colorHex).toBe(WARNING_COLORS.normal);
    expect(upModel.progress).toBeCloseTo(0.25);
    expect(upModel.badgeText).toBeNull();
  });

  it("scales clock font size automatically or honors custom px", () => {
    const small = resolveClockFontSize({
      width: 320,
      height: 140,
      textLength: 5,
      isAnalog: false,
      hasSubRow: false,
      customFontSize: 0,
    });
    const large = resolveClockFontSize({
      width: 640,
      height: 280,
      textLength: 5,
      isAnalog: false,
      hasSubRow: false,
      customFontSize: 0,
    });
    expect(large).toBeGreaterThan(small);

    const custom = resolveClockFontSize({
      width: 320,
      height: 140,
      textLength: 5,
      isAnalog: true,
      hasSubRow: true,
      customFontSize: 96,
    });
    expect(custom).toBe(96);
  });
});
