"use client";

import { useEffect, useState } from "react";
import { keyboardEventToAccelerator } from "@/lib/hotkeyFormat";
import { extractAppError } from "@/services/tauri";
import type {
  ClockConfig,
  HotkeyAction,
  HotkeyConfig,
  HotkeyConflict,
} from "@/types/clock";

interface HotkeySettingsModalProps {
  open: boolean;
  clocks: ClockConfig[];
  hotkeys: HotkeyConfig[];
  conflicts: HotkeyConflict[];
  focusLocked?: boolean;
  onUnlockFocus?: () => void;
  busy?: boolean;
  onClose: () => void;
  onUpdateHotkey: (
    slot: number,
    action: HotkeyAction,
    accelerator: string,
  ) => Promise<void>;
  onResetDefaults: () => Promise<void>;
}

const SLOTS = [1, 2, 3, 4] as const;

export function HotkeySettingsModal({
  open,
  clocks,
  hotkeys,
  conflicts,
  focusLocked = false,
  onUnlockFocus,
  busy = false,
  onClose,
  onUpdateHotkey,
  onResetDefaults,
}: HotkeySettingsModalProps) {
  const [recording, setRecording] = useState<{
    slot: number;
    action: HotkeyAction;
  } | null>(null);
  const [localError, setLocalError] = useState<string | null>(null);

  useEffect(() => {
    if (!open || !recording) {
      return;
    }

    const handleKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();

      if (
        e.code === "Escape" &&
        !e.ctrlKey &&
        !e.altKey &&
        !e.shiftKey &&
        !e.metaKey
      ) {
        setRecording(null);
        setLocalError(null);
        return;
      }

      const parsed = keyboardEventToAccelerator({
        ctrlKey: e.ctrlKey,
        altKey: e.altKey,
        shiftKey: e.shiftKey,
        metaKey: e.metaKey,
        code: e.code,
        key: e.key,
      });

      if (parsed.error) {
        setLocalError(parsed.error);
        return;
      }
      if (!parsed.accelerator) {
        return;
      }

      const target = recording;
      setRecording(null);
      setLocalError(null);
      void onUpdateHotkey(
        target.slot,
        target.action,
        parsed.accelerator,
      ).catch((err) => {
        setLocalError(extractAppError(err).message);
      });
    };

    window.addEventListener("keydown", handleKeyDown, true);
    return () => {
      window.removeEventListener("keydown", handleKeyDown, true);
    };
  }, [open, recording, onUpdateHotkey]);

  useEffect(() => {
    if (!open || recording) {
      return;
    }
    const handleEsc = (e: KeyboardEvent) => {
      if (e.key === "Escape" && !busy) {
        setLocalError(null);
        onClose();
      }
    };
    window.addEventListener("keydown", handleEsc);
    return () => window.removeEventListener("keydown", handleEsc);
  }, [open, recording, busy, onClose]);

  if (!open) {
    return null;
  }

  const getAccel = (slot: number, action: HotkeyAction): string => {
    return (
      hotkeys.find((h) => h.slot === slot && h.action === action)
        ?.accelerator ??
      (action === "toggle"
        ? `Ctrl+Alt+${slot}`
        : `Ctrl+Alt+Shift+${slot}`)
    );
  };

  const getConflict = (
    slot: number,
    action: HotkeyAction,
  ): HotkeyConflict | undefined => {
    return conflicts.find((c) => c.slot === slot && c.action === action);
  };

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="hotkey-settings-title"
      onClick={(e) => {
        if (e.target === e.currentTarget && !busy && !recording) {
          setLocalError(null);
          onClose();
        }
      }}
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-xs"
    >
      <div className="max-h-[92vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-slate-700 bg-slate-900 p-5 shadow-2xl">
        <div className="flex items-center justify-between border-b border-slate-800 pb-3">
          <div>
            <h2
              id="hotkey-settings-title"
              className="text-xl font-bold text-white"
            >
              Cài đặt phím tắt toàn cục
            </h2>
            <p className="mt-1 text-xs text-slate-400">
              Hoạt động ngay cả khi PowerPoint đang trình chiếu và không làm
              mất điều khiển slide.
            </p>
          </div>
          <button
            type="button"
            onClick={() => {
              setRecording(null);
              setLocalError(null);
              onClose();
            }}
            disabled={busy}
            className="rounded-lg px-2.5 py-1 text-sm text-slate-400 hover:bg-slate-800 hover:text-white"
          >
            Đóng
          </button>
        </div>

        {focusLocked && (
          <div className="mt-4 flex flex-wrap items-center justify-between gap-2 rounded-xl border border-emerald-500/30 bg-emerald-500/10 p-3 text-xs text-emerald-200">
            <span>
              Switch Keyboard đang tắt. Cần bật lại trước khi bấm tổ hợp phím
              mới.
            </span>
            {onUnlockFocus && (
              <button
                type="button"
                onClick={onUnlockFocus}
                className="rounded-lg bg-slate-800 px-3 py-1.5 font-semibold text-white hover:bg-slate-700"
              >
                Bật Keyboard để ghi phím
              </button>
            )}
          </div>
        )}

        {(localError || conflicts.length > 0) && (
          <div
            role="alert"
            className="mt-4 rounded-xl border border-amber-500/40 bg-amber-500/10 p-3.5 text-sm text-amber-100"
          >
            <p className="font-semibold">
              {localError ??
                "Một số phím tắt đang bị ứng dụng khác trên Windows sử dụng."}
            </p>
            <p className="mt-1 text-xs text-amber-200/90">
              Các phím tắt khác vẫn hoạt động bình thường. Hãy nhấn vào ô bị
              trùng rồi bấm tổ hợp phím mới (kèm Ctrl hoặc Alt).
            </p>
          </div>
        )}

        <div className="mt-4 overflow-hidden rounded-xl border border-slate-800">
          <table className="w-full border-collapse text-left text-sm">
            <thead>
              <tr className="border-b border-slate-800 bg-slate-950/70 text-xs uppercase tracking-wider text-slate-400">
                <th className="px-4 py-3">Đồng hồ</th>
                <th className="px-4 py-3">Chạy / Tạm dừng / Tiếp tục</th>
                <th className="px-4 py-3">Đặt lại (không hỏi)</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-800">
              {SLOTS.map((slot) => {
                const clock = clocks.find((c) => c.slot === slot);
                const toggleConflict = getConflict(slot, "toggle");
                const resetConflict = getConflict(slot, "reset");
                const isRecordingToggle =
                  recording?.slot === slot && recording.action === "toggle";
                const isRecordingReset =
                  recording?.slot === slot && recording.action === "reset";

                return (
                  <tr key={slot} className="bg-slate-900/50">
                    <td className="px-4 py-3">
                      <div className="font-semibold text-white">
                        #{slot} {clock ? clock.name : "(Chưa tạo)"}
                      </div>
                    </td>

                    <td className="px-4 py-3">
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => {
                          setLocalError(null);
                          setRecording({ slot, action: "toggle" });
                        }}
                        className={`w-full rounded-lg border px-3 py-2 text-left text-xs font-semibold transition ${
                          isRecordingToggle
                            ? "border-sky-400 bg-sky-500/20 text-sky-200"
                            : toggleConflict
                              ? "border-amber-500/60 bg-amber-500/10 text-amber-200 hover:bg-amber-500/20"
                              : "border-slate-700 bg-slate-950 text-slate-200 hover:border-slate-500"
                        }`}
                      >
                        {isRecordingToggle
                          ? "Bấm tổ hợp phím... (Esc để hủy)"
                          : getAccel(slot, "toggle")}
                      </button>
                      {toggleConflict && (
                        <p className="mt-1 text-[11px] text-amber-300">
                          {toggleConflict.reason}
                        </p>
                      )}
                    </td>

                    <td className="px-4 py-3">
                      <button
                        type="button"
                        disabled={busy}
                        onClick={() => {
                          setLocalError(null);
                          setRecording({ slot, action: "reset" });
                        }}
                        className={`w-full rounded-lg border px-3 py-2 text-left text-xs font-semibold transition ${
                          isRecordingReset
                            ? "border-sky-400 bg-sky-500/20 text-sky-200"
                            : resetConflict
                              ? "border-amber-500/60 bg-amber-500/10 text-amber-200 hover:bg-amber-500/20"
                              : "border-slate-700 bg-slate-950 text-slate-200 hover:border-slate-500"
                        }`}
                      >
                        {isRecordingReset
                          ? "Bấm tổ hợp phím... (Esc để hủy)"
                          : getAccel(slot, "reset")}
                      </button>
                      {resetConflict && (
                        <p className="mt-1 text-[11px] text-amber-300">
                          {resetConflict.reason}
                        </p>
                      )}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>

        <div className="mt-5 flex flex-wrap items-center justify-between gap-3 border-t border-slate-800 pt-4">
          <button
            type="button"
            disabled={busy}
            onClick={() => {
              setRecording(null);
              setLocalError(null);
              void onResetDefaults().catch((err) => {
                setLocalError(extractAppError(err).message);
              });
            }}
            className="rounded-xl border border-slate-700 bg-slate-800 px-4 py-2 text-sm font-medium text-slate-200 hover:bg-slate-700 disabled:opacity-50"
          >
            Khôi phục mặc định
          </button>

          <button
            type="button"
            onClick={() => {
              setRecording(null);
              setLocalError(null);
              onClose();
            }}
            disabled={busy}
            className="rounded-xl bg-sky-500 px-5 py-2 text-sm font-bold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
          >
            Hoàn tất
          </button>
        </div>
      </div>
    </div>
  );
}
