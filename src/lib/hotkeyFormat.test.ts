import { describe, expect, it } from "vitest";
import { keyboardEventToAccelerator } from "./hotkeyFormat";

describe("keyboardEventToAccelerator", () => {
  it("ignores bare modifier key presses", () => {
    expect(
      keyboardEventToAccelerator({
        ctrlKey: true,
        altKey: false,
        shiftKey: false,
        metaKey: false,
        code: "ControlLeft",
        key: "Control",
      }),
    ).toEqual({ accelerator: null, error: null });
  });

  it("uses e.code so Ctrl+Alt+Shift+1 records 1 instead of !", () => {
    expect(
      keyboardEventToAccelerator({
        ctrlKey: true,
        altKey: true,
        shiftKey: true,
        metaKey: false,
        code: "Digit1",
        key: "!",
      }),
    ).toEqual({ accelerator: "Ctrl+Alt+Shift+1", error: null });
  });

  it("formats letter and function keys cleanly", () => {
    expect(
      keyboardEventToAccelerator({
        ctrlKey: true,
        altKey: false,
        shiftKey: true,
        metaKey: false,
        code: "F9",
        key: "F9",
      }),
    ).toEqual({ accelerator: "Ctrl+Shift+F9", error: null });

    expect(
      keyboardEventToAccelerator({
        ctrlKey: true,
        altKey: true,
        shiftKey: false,
        metaKey: false,
        code: "KeyP",
        key: "p",
      }),
    ).toEqual({ accelerator: "Ctrl+Alt+P", error: null });
  });

  it("rejects unmodified PowerPoint keys like Space or ArrowRight", () => {
    const res = keyboardEventToAccelerator({
      ctrlKey: false,
      altKey: false,
      shiftKey: false,
      metaKey: false,
      code: "Space",
      key: " ",
    });
    expect(res.accelerator).toBeNull();
    expect(res.error).toContain("Ctrl hoặc Alt");
  });
});
