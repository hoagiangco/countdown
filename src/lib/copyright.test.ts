import { describe, expect, it } from "vitest";
import {
  buildCopyrightInfo,
  COPYRIGHT_INFO,
  formatCopyrightSummary,
} from "./copyright";

describe("copyright config", () => {
  it("loads copyright metadata from root copyright.json", () => {
    expect(COPYRIGHT_INFO.appName.length).toBeGreaterThan(0);
    expect(COPYRIGHT_INFO.version.length).toBeGreaterThan(0);
    expect(COPYRIGHT_INFO.fields.length).toBeGreaterThan(0);
  });

  it("includes arbitrary custom keys added to copyright.json", () => {
    const info = buildCopyrightInfo({
      appName: "Countdown Presenter",
      version: "0.2.0",
      copyrightOwner: "Lê Khiêm",
      copyrightYear: "2026",
      "phone/zalo/momo": "0886939879",
      "VCB-bank": "0091000659934 - Le Hoang Khiem",
      emptyField: "",
    });

    expect(info.fields).toEqual([
      { key: "appName", label: "Phần mềm", value: "Countdown Presenter (v0.2.0)" },
      { key: "copyrightOwner", label: "Chủ sở hữu", value: "Lê Khiêm" },
      { key: "copyrightYear", label: "Năm bản quyền", value: "2026" },
      { key: "phone/zalo/momo", label: "phone/zalo/momo", value: "0886939879" },
      {
        key: "VCB-bank",
        label: "VCB-bank",
        value: "0091000659934 - Le Hoang Khiem",
      },
    ]);
  });

  it("formats a compact single-line summary", () => {
    expect(
      formatCopyrightSummary({
        copyrightOwner: "ABC Studio",
        copyrightYear: "2026",
        version: "0.2.0",
      }),
    ).toBe("© 2026 ABC Studio · v0.2.0");
  });
});
