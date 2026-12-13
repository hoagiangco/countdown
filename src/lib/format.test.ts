import { describe, expect, it } from "vitest";
import { formatClockMs } from "./format";

describe("formatClockMs", () => {
  it("formats zero and negative values as 00:00", () => {
    expect(formatClockMs(0)).toBe("00:00");
    expect(formatClockMs(-1500)).toBe("00:00");
  });

  it("formats minutes and seconds below one hour", () => {
    expect(formatClockMs(65_000)).toBe("01:05");
    expect(formatClockMs(1_500_000)).toBe("25:00");
    expect(formatClockMs(3_599_000)).toBe("59:59");
  });

  it("formats hours when >= 1 hour", () => {
    expect(formatClockMs(3_600_000)).toBe("1:00:00");
    expect(formatClockMs(3_661_000)).toBe("1:01:01");
  });

  it("supports optional prefix for overtime", () => {
    expect(formatClockMs(12_000, "+")).toBe("+00:12");
  });
});
