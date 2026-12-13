export interface KeyEventLike {
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
  code: string;
  key: string;
}

export interface AcceleratorParseResult {
  accelerator: string | null;
  error: string | null;
}

const MODIFIER_CODES = new Set([
  "ControlLeft",
  "ControlRight",
  "AltLeft",
  "AltRight",
  "ShiftLeft",
  "ShiftRight",
  "MetaLeft",
  "MetaRight",
]);

function mapCodeToKeyToken(code: string): string | null {
  if (/^Digit[0-9]$/.test(code)) {
    return code.slice("Digit".length);
  }
  if (/^Key[A-Z]$/.test(code)) {
    return code.slice("Key".length);
  }
  if (/^F([1-9]|1[0-2])$/.test(code)) {
    return code;
  }
  switch (code) {
    case "Home":
    case "End":
    case "Insert":
    case "Delete":
      return code;
    default:
      return null;
  }
}

export function keyboardEventToAccelerator(
  e: KeyEventLike,
): AcceleratorParseResult {
  if (MODIFIER_CODES.has(e.code)) {
    return { accelerator: null, error: null };
  }

  if (!e.ctrlKey && !e.altKey) {
    return {
      accelerator: null,
      error:
        "Phím tắt phải kèm Ctrl hoặc Alt để không trùng với phím điều khiển PowerPoint.",
    };
  }

  const keyToken = mapCodeToKeyToken(e.code);
  if (!keyToken) {
    return {
      accelerator: null,
      error:
        "Hãy chọn chữ cái (A–Z), số (0–9) hoặc phím chức năng (F1–F12) kèm Ctrl/Alt.",
    };
  }

  const parts: string[] = [];
  if (e.ctrlKey) {
    parts.push("Ctrl");
  }
  if (e.altKey) {
    parts.push("Alt");
  }
  if (e.shiftKey) {
    parts.push("Shift");
  }
  parts.push(keyToken);

  return {
    accelerator: parts.join("+"),
    error: null,
  };
}
