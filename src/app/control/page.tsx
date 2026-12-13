"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { ClockCard, ClockCompactRow } from "@/components/ClockCard";
import { ClockFormModal } from "@/components/ClockFormModal";
import { ConfirmDialog } from "@/components/ConfirmDialog";
import { CopyrightModal } from "@/components/CopyrightModal";
import { HotkeySettingsModal } from "@/components/HotkeySettingsModal";
import { MonitorSelect } from "@/components/MonitorSelect";
import {
  formatDisplayLabel,
  formatShortDisplayLabel,
  isClockActiveStatus,
} from "@/lib/clockForm";
import { COPYRIGHT_INFO, formatCopyrightSummary } from "@/lib/copyright";
import {
  clockEditPosition,
  createClock,
  deleteClock,
  extractAppError,
  isTauriRuntime,
  listenClockConfigChanged,
  listenClockStateChanged,
  listenClockTick,
  listenDisplayChanged,
  listenEditMode,
  listenFocusChanged,
  listenHotkeyConflict,
  pauseClock,
  resetClock,
  resetDefaultHotkeys,
  resumeClock,
  setControlFocusLock,
  startClock,
  stopClock,
  updateClock,
  updateHotkey,
} from "@/services/tauri";
import { useClockStore } from "@/stores/clockStore";
import type { ClockConfig, CreateClockInput, HotkeyAction } from "@/types/clock";

const MAX_CLOCKS = 4;

type ConfirmAction =
  | { type: "reset"; clock: ClockConfig }
  | { type: "delete"; clock: ClockConfig };

export default function ControlPage() {
  const {
    clocks,
    ticks,
    displays,
    disconnectedClockIds,
    hotkeys,
    hotkeyConflicts,
    focusStatus,
    loading,
    error,
    loadInitial,
    setClocks,
    applyTick,
    applyDisplayStatus,
    applyHotkeyState,
    applyFocusStatus,
    setHotkeyConflicts,
    clearError,
  } = useClockStore();

  const [defaultMonitorId, setDefaultMonitorId] = useState<string>("");
  const [inTauri, setInTauri] = useState<boolean | null>(null);
  const [actionBusy, setActionBusy] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const [formOpen, setFormOpen] = useState(false);
  const [hotkeyModalOpen, setHotkeyModalOpen] = useState(false);
  const [copyrightOpen, setCopyrightOpen] = useState(false);
  const [editingClock, setEditingClock] = useState<ClockConfig | null>(null);
  const [editingPositionIds, setEditingPositionIds] = useState<
    Record<string, boolean>
  >({});
  const [confirmAction, setConfirmAction] = useState<ConfirmAction | null>(
    null,
  );

  useEffect(() => {
    setInTauri(isTauriRuntime());
    void loadInitial();

    let unlistenTick: (() => void) | undefined;
    let unlistenState: (() => void) | undefined;
    let unlistenConfig: (() => void) | undefined;
    let unlistenDisplay: (() => void) | undefined;
    let unlistenEdit: (() => void) | undefined;
    let unlistenHotkey: (() => void) | undefined;
    let unlistenFocus: (() => void) | undefined;

    void listenClockTick((tick) => {
      applyTick(tick);
    }).then((fn) => {
      unlistenTick = fn;
    });

    void listenClockStateChanged((tick) => {
      applyTick(tick);
    }).then((fn) => {
      unlistenState = fn;
    });

    void listenClockConfigChanged((configs) => {
      setClocks(configs);
    }).then((fn) => {
      unlistenConfig = fn;
    });

    void listenDisplayChanged((status) => {
      applyDisplayStatus(status);
    }).then((fn) => {
      unlistenDisplay = fn;
    });

    void listenEditMode((payload) => {
      setEditingPositionIds((prev) => ({
        ...prev,
        [payload.id]: payload.enabled,
      }));
    }).then((fn) => {
      unlistenEdit = fn;
    });

    void listenHotkeyConflict((conflicts) => {
      setHotkeyConflicts(conflicts);
    }).then((fn) => {
      unlistenHotkey = fn;
    });

    void listenFocusChanged((status) => {
      applyFocusStatus(status);
    }).then((fn) => {
      unlistenFocus = fn;
    });

    return () => {
      unlistenTick?.();
      unlistenState?.();
      unlistenConfig?.();
      unlistenDisplay?.();
      unlistenEdit?.();
      unlistenHotkey?.();
      unlistenFocus?.();
    };
  }, [
    loadInitial,
    applyTick,
    setClocks,
    applyDisplayStatus,
    applyFocusStatus,
    setHotkeyConflicts,
  ]);

  useEffect(() => {
    if (displays.length === 0) {
      return;
    }
    const stillExists = displays.some((d) => d.id === defaultMonitorId);
    if (!stillExists) {
      const secondary = displays.find((d) => !d.isPrimary) ?? displays[0];
      if (secondary) {
        setDefaultMonitorId(secondary.id);
      }
    }
  }, [displays, defaultMonitorId]);

  const nextFreeSlot = useMemo(() => {
    const used = new Set(clocks.map((c) => c.slot));
    for (let slot = 1; slot <= MAX_CLOCKS; slot += 1) {
      if (!used.has(slot)) {
        return slot;
      }
    }
    return MAX_CLOCKS;
  }, [clocks]);

  const secondaryCount = displays.filter((d) => !d.isPrimary).length;

  const runAction = useCallback(async (fn: () => Promise<void>) => {
    setActionBusy(true);
    setActionError(null);
    try {
      await fn();
    } catch (err) {
      setActionError(extractAppError(err).message);
    } finally {
      setActionBusy(false);
    }
  }, []);

  const handleOpenCreate = () => {
    setEditingClock(null);
    setFormOpen(true);
  };

  const handleOpenEdit = (clock: ClockConfig) => {
    setEditingClock(clock);
    setFormOpen(true);
  };

  const handleCreate = async (input: CreateClockInput) => {
    setActionBusy(true);
    setActionError(null);
    try {
      await createClock(input);
      setFormOpen(false);
    } finally {
      setActionBusy(false);
    }
  };

  const handleUpdate = async (config: ClockConfig) => {
    setActionBusy(true);
    setActionError(null);
    try {
      await updateClock(config);
      setFormOpen(false);
      setEditingClock(null);
    } finally {
      setActionBusy(false);
    }
  };

  const handleResetRequest = (clock: ClockConfig) => {
    const status = ticks[clock.id]?.status;
    if (isClockActiveStatus(status)) {
      setConfirmAction({ type: "reset", clock });
      return;
    }
    void runAction(async () => {
      const tick = await resetClock(clock.id);
      applyTick(tick);
    });
  };

  const handleDeleteRequest = (clock: ClockConfig) => {
    const status = ticks[clock.id]?.status;
    if (isClockActiveStatus(status)) {
      setConfirmAction({ type: "delete", clock });
      return;
    }
    void runAction(async () => {
      await deleteClock(clock.id);
    });
  };

  const handleConfirmProceed = () => {
    if (!confirmAction) {
      return;
    }
    const pending = confirmAction;
    void runAction(async () => {
      if (pending.type === "reset") {
        const tick = await resetClock(pending.clock.id);
        applyTick(tick);
      } else {
        await deleteClock(pending.clock.id);
      }
      setConfirmAction(null);
    });
  };

  const handleToggleVisibility = (clock: ClockConfig) => {
    void runAction(async () => {
      await updateClock({ ...clock, visible: !clock.visible });
    });
  };

  const handleTogglePositionEdit = (id: string, enabled: boolean) => {
    void runAction(async () => {
      await clockEditPosition(id, enabled);
      setEditingPositionIds((prev) => ({ ...prev, [id]: enabled }));
    });
  };

  const handleUpdateHotkey = async (
    slot: number,
    action: HotkeyAction,
    accelerator: string,
  ) => {
    setActionBusy(true);
    try {
      const next = await updateHotkey(slot, action, accelerator);
      applyHotkeyState(next);
    } finally {
      setActionBusy(false);
    }
  };

  const handleResetDefaultHotkeys = async () => {
    setActionBusy(true);
    try {
      const next = await resetDefaultHotkeys();
      applyHotkeyState(next);
    } finally {
      setActionBusy(false);
    }
  };

  const handleToggleFocusLock = (locked: boolean) => {
    void runAction(async () => {
      const next = await setControlFocusLock(locked);
      applyFocusStatus(next);
    });
  };

  const displayOptions = useMemo(
    () =>
      displays.map((d) => ({
        value: d.id,
        label: formatDisplayLabel(d, displays),
        shortLabel: formatShortDisplayLabel(d, displays),
      })),
    [displays],
  );

  const focusLocked = focusStatus?.locked ?? false;
  const isControlFocused = focusStatus?.isControlFocused ?? true;
  const focusTargetTitle = focusStatus?.targetTitle || "Bảng điều khiển";

  const buildClockItemProps = (clock: ClockConfig) => {
    const toggleHk = hotkeys.find(
      (h) => h.slot === clock.slot && h.action === "toggle",
    )?.accelerator;
    const resetHk = hotkeys.find(
      (h) => h.slot === clock.slot && h.action === "reset",
    )?.accelerator;
    const hasConflict = hotkeyConflicts.some((c) => c.slot === clock.slot);

    return {
      clock,
      tick: ticks[clock.id],
      displays,
      toggleHotkey: toggleHk,
      resetHotkey: resetHk,
      hasHotkeyConflict: hasConflict,
      isDisconnected: disconnectedClockIds.includes(clock.id),
      isEditingPosition: Boolean(editingPositionIds[clock.id]),
      busy: actionBusy,
      onStart: (id: string) =>
        void runAction(async () => {
          applyTick(await startClock(id));
        }),
      onPause: (id: string) =>
        void runAction(async () => {
          applyTick(await pauseClock(id));
        }),
      onResume: (id: string) =>
        void runAction(async () => {
          applyTick(await resumeClock(id));
        }),
      onRestart: (id: string) =>
        void runAction(async () => {
          await resetClock(id);
          applyTick(await startClock(id));
        }),
      onReset: handleResetRequest,
      onStop: (id: string) =>
        void runAction(async () => {
          applyTick(await stopClock(id));
        }),
      onEdit: handleOpenEdit,
      onTogglePositionEdit: handleTogglePositionEdit,
      onToggleVisibility: handleToggleVisibility,
      onDelete: handleDeleteRequest,
    };
  };

  const hasVisibleError = actionError ?? error;

  return (
    <main className="flex min-h-screen flex-col bg-[#0f172a] p-3 text-slate-100 sm:p-4">
      <div className="flex-1 pb-3">
      <header className="mb-2.5 flex items-center justify-between gap-2 border-b border-slate-800 pb-2.5">
        <div className="flex min-w-0 items-center gap-2">
          <h1 className="hidden truncate text-base font-bold tracking-tight text-white min-[640px]:block sm:text-lg">
            Countdown Presenter
          </h1>
          <span className="shrink-0 rounded-full bg-slate-800 px-2 py-0.5 text-xs font-semibold tabular-nums text-slate-300">
            {clocks.length}/{MAX_CLOCKS}
          </span>
        </div>

        <div className="flex shrink-0 items-center gap-1.5">
          {displays.length > 0 && (
            <MonitorSelect
              ariaLabel="Màn hình phụ mặc định"
              title="Màn hình phụ mặc định khi tạo đồng hồ mới"
              value={defaultMonitorId}
              options={displayOptions}
              onChange={setDefaultMonitorId}
              compactTrigger
              className="w-[84px] min-[760px]:w-32"
            />
          )}

          <span
            title={
              inTauri === null
                ? "Đang kiểm tra trạng thái màn hình"
                : !inTauri
                  ? "Xem trước trình duyệt"
                  : disconnectedClockIds.length > 0
                    ? "Mất kết nối màn hình phụ"
                    : secondaryCount > 0
                      ? `Sẵn sàng (${secondaryCount} màn hình phụ)`
                      : "Chỉ có 1 màn hình"
            }
            className={`inline-flex shrink-0 items-center gap-1.5 rounded-full px-2 py-1 text-[11px] font-semibold whitespace-nowrap ${
              disconnectedClockIds.length > 0
                ? "bg-rose-500/20 text-rose-200 ring-1 ring-rose-500/40"
                : secondaryCount > 0
                  ? "bg-emerald-500/15 text-emerald-300 ring-1 ring-emerald-500/30"
                  : "bg-slate-800 text-slate-300"
            }`}
          >
            <span
              className={`h-2 w-2 rounded-full ${
                disconnectedClockIds.length > 0
                  ? "bg-rose-400"
                  : secondaryCount > 0
                    ? "bg-emerald-400"
                    : "bg-amber-400"
              }`}
            />
            {inTauri === null
              ? "..."
              : !inTauri
                ? "Web"
                : disconnectedClockIds.length > 0
                  ? "Mất màn"
                  : secondaryCount > 0
                    ? `${secondaryCount} phụ`
                    : "1 màn"}
          </span>

          <button
            type="button"
            onClick={() => setHotkeyModalOpen(true)}
            disabled={actionBusy}
            className="inline-flex shrink-0 items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-xs font-semibold text-slate-200 whitespace-nowrap transition hover:bg-slate-800 disabled:opacity-50"
          >
            {hotkeyConflicts.length > 0 && (
              <span className="h-2 w-2 rounded-full bg-amber-400" />
            )}
            Phím tắt
          </button>

          <button
            type="button"
            onClick={handleOpenCreate}
            disabled={actionBusy || clocks.length >= MAX_CLOCKS}
            className="shrink-0 rounded-lg bg-sky-500 px-2.5 py-1.5 text-xs font-bold text-slate-950 whitespace-nowrap transition hover:bg-sky-400 disabled:cursor-not-allowed disabled:opacity-50"
          >
            {clocks.length >= MAX_CLOCKS ? (
              `Đủ ${MAX_CLOCKS}/${MAX_CLOCKS}`
            ) : (
              <>
                + Thêm
                <span className="hidden min-[720px]:inline"> đồng hồ</span>
              </>
            )}
          </button>
        </div>
      </header>

      {inTauri && (
        <div className="mb-2.5 flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-slate-950/65 px-3 py-1.5 text-xs">
          <div
            className="flex min-w-0 flex-1 items-center gap-1.5"
            title={
              focusLocked && isControlFocused && !focusStatus?.canRestoreExternal
                ? `${focusTargetTitle} — Click vào Slide 1 lần để nhận phím`
                : focusTargetTitle
            }
          >
            <span
              className={`h-2 w-2 shrink-0 rounded-full ${
                isControlFocused ? "bg-amber-400" : "bg-emerald-400"
              }`}
            />
            <span className="shrink-0 text-slate-400">Phím:</span>
            <span
              className={`min-w-0 truncate font-semibold ${
                isControlFocused ? "text-amber-200" : "text-emerald-300"
              }`}
            >
              {focusTargetTitle}
            </span>
          </div>

          <label
            className="inline-flex shrink-0 cursor-pointer items-center gap-1.5 select-none"
            title={
              focusLocked
                ? "Keyboard đang tắt cho bảng điều khiển (chỉ dùng chuột). Bật để gõ chữ/phím tắt tại đây."
                : "Keyboard đang bật cho bảng điều khiển. Tắt để trả phím về Slide và chỉ thao tác chuột."
            }
          >
            <span className="text-xs font-medium text-slate-300">Keyboard</span>
            <button
              type="button"
              role="switch"
              aria-checked={!focusLocked}
              aria-label="Keyboard"
              disabled={actionBusy}
              onClick={() => handleToggleFocusLock(!focusLocked)}
              className={`relative inline-flex h-5 w-9 shrink-0 items-center rounded-full p-0.5 transition-colors disabled:opacity-50 ${
                !focusLocked ? "bg-sky-500" : "bg-slate-700"
              }`}
            >
              <span
                className={`inline-block h-4 w-4 rounded-full bg-white shadow-xs transition-transform ${
                  !focusLocked ? "translate-x-4" : "translate-x-0"
                }`}
              />
            </button>
          </label>
        </div>
      )}

      {disconnectedClockIds.length > 0 && (
        <div
          role="alert"
          className="mb-3 rounded-xl border border-rose-500/40 bg-rose-500/10 px-4 py-2.5 text-xs text-rose-100"
        >
          <span className="font-bold">
            Không tìm thấy màn hình trình chiếu ({disconnectedClockIds.length}{" "}
            đồng hồ):{" "}
          </span>
          <span className="text-rose-200/90">
            Đồng hồ vẫn chạy bình thường trên bảng điều khiển. Kiểm tra lại dây
            kết nối hoặc bấm &ldquo;Sửa&rdquo; để chọn màn hình khác.
          </span>
        </div>
      )}

      {hasVisibleError && (
        <div
          role="alert"
          className="mb-3 flex items-center justify-between gap-4 rounded-xl border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-100"
        >
          <div>
            <span className="font-bold">Thao tác chưa hoàn tất: </span>
            <span className="text-amber-200/90">
              {hasVisibleError} Các đồng hồ khác vẫn tiếp tục hoạt động bình
              thường.
            </span>
          </div>
          <button
            type="button"
            onClick={() => {
              setActionError(null);
              clearError();
            }}
            className="shrink-0 rounded-md px-2 py-1 text-xs font-medium text-amber-200 hover:bg-amber-500/20"
          >
            Đóng
          </button>
        </div>
      )}

      {loading && clocks.length === 0 ? (
        <div className="rounded-xl border border-slate-800 bg-slate-900/60 p-10 text-center text-sm text-slate-400">
          Đang tải danh sách đồng hồ...
        </div>
      ) : clocks.length === 0 ? (
        <section className="rounded-xl border border-dashed border-slate-700 bg-slate-900/50 p-8 text-center">
          <h2 className="text-base font-bold text-white">Chưa có đồng hồ nào</h2>
          <p className="mt-1 text-xs text-slate-400">
            Tạo tối đa {MAX_CLOCKS} đồng hồ để hiển thị nổi và điều khiển nhanh.
          </p>
          <button
            type="button"
            onClick={handleOpenCreate}
            disabled={actionBusy}
            className="mt-4 rounded-lg bg-sky-500 px-4 py-2 text-xs font-bold text-slate-950 transition hover:bg-sky-400 disabled:opacity-50"
          >
            + Thêm đồng hồ
          </button>
        </section>
      ) : (
        <>
          <section
            aria-label="Danh sách đồng hồ"
            className="hidden overflow-x-auto rounded-xl border border-slate-800 bg-slate-900/90 min-[880px]:block"
          >
            <table className="w-full border-collapse text-left">
              <thead>
                <tr className="border-b border-slate-800 bg-slate-950/60 text-[11px] font-semibold uppercase tracking-wider text-slate-400">
                  <th className="w-9 px-2.5 py-2">#</th>
                  <th className="px-2 py-2">Đồng hồ</th>
                  <th className="px-2 py-2 whitespace-nowrap">Chế độ</th>
                  <th className="px-2 py-2 whitespace-nowrap">Kiểu</th>
                  <th className="px-2 py-2 whitespace-nowrap">Màn hình</th>
                  <th className="px-2 py-2 whitespace-nowrap">Phím tắt</th>
                  <th className="px-2 py-2 text-right whitespace-nowrap">
                    Thời gian
                  </th>
                  <th className="px-2.5 py-2 text-right whitespace-nowrap">
                    Thao tác
                  </th>
                </tr>
              </thead>
              <tbody className="divide-y divide-slate-800/80">
                {clocks.map((clock) => (
                  <ClockCard key={clock.id} {...buildClockItemProps(clock)} />
                ))}
              </tbody>
            </table>
          </section>

          <section
            aria-label="Danh sách đồng hồ thu gọn"
            className="divide-y divide-slate-800/80 rounded-xl border border-slate-800 bg-slate-900/90 min-[880px]:hidden"
          >
            {clocks.map((clock) => (
              <ClockCompactRow key={clock.id} {...buildClockItemProps(clock)} />
            ))}
          </section>
        </>
      )}
      </div>

      <ClockFormModal
        open={formOpen}
        initialClock={editingClock}
        initialStatus={
          editingClock ? ticks[editingClock.id]?.status : undefined
        }
        nextSlot={nextFreeSlot}
        displays={displays}
        defaultMonitorId={defaultMonitorId}
        focusLocked={focusLocked}
        focusTargetTitle={focusTargetTitle}
        onUnlockFocus={() => handleToggleFocusLock(false)}
        busy={actionBusy}
        onClose={() => {
          setFormOpen(false);
          setEditingClock(null);
        }}
        onCreate={handleCreate}
        onUpdate={handleUpdate}
      />

      <HotkeySettingsModal
        open={hotkeyModalOpen}
        clocks={clocks}
        hotkeys={hotkeys}
        conflicts={hotkeyConflicts}
        focusLocked={focusLocked}
        onUnlockFocus={() => handleToggleFocusLock(false)}
        busy={actionBusy}
        onClose={() => setHotkeyModalOpen(false)}
        onUpdateHotkey={handleUpdateHotkey}
        onResetDefaults={handleResetDefaultHotkeys}
      />

      <ConfirmDialog
        open={confirmAction !== null}
        title={
          confirmAction?.type === "delete"
            ? `Xóa đồng hồ "${confirmAction.clock.name}"?`
            : `Đặt lại đồng hồ "${confirmAction?.clock.name ?? ""}"?`
        }
        description={
          confirmAction?.type === "delete"
            ? "Đồng hồ này đang chạy hoặc tạm dừng. Nếu xóa, đồng hồ sẽ đóng khỏi màn hình phụ và mất cấu hình hiện tại."
            : "Đồng hồ này đang chạy hoặc tạm dừng. Đặt lại sẽ đưa thời gian về mức ban đầu."
        }
        confirmLabel={
          confirmAction?.type === "delete" ? "Xóa đồng hồ" : "Đặt lại"
        }
        danger={confirmAction?.type === "delete"}
        busy={actionBusy}
        onConfirm={handleConfirmProceed}
        onCancel={() => setConfirmAction(null)}
      />

      <CopyrightModal
        open={copyrightOpen}
        onClose={() => setCopyrightOpen(false)}
      />

      <footer className="mt-auto flex items-center justify-between gap-2 border-t border-slate-800/80 px-1 pt-2.5 text-[11px] text-slate-500">
        <span className="truncate">
          {formatCopyrightSummary(COPYRIGHT_INFO)}
        </span>
        <button
          type="button"
          onClick={() => setCopyrightOpen(true)}
          className="shrink-0 font-medium text-slate-400 transition hover:text-slate-200"
        >
          Bản quyền
        </button>
      </footer>
    </main>
  );
}
