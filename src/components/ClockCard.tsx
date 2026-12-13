"use client";

import { getClockDisplayModel } from "@/lib/clockDisplay";
import {
  formatClockStatusLabel,
  formatDisplayLabel,
  formatShortDisplayLabel,
} from "@/lib/clockForm";
import type { ClockConfig, ClockTick, DisplayInfo } from "@/types/clock";

export interface ClockItemProps {
  clock: ClockConfig;
  tick: ClockTick | undefined;
  displays: DisplayInfo[];
  toggleHotkey?: string;
  resetHotkey?: string;
  hasHotkeyConflict?: boolean;
  isDisconnected: boolean;
  isEditingPosition: boolean;
  busy?: boolean;
  onStart: (id: string) => void;
  onPause: (id: string) => void;
  onResume: (id: string) => void;
  onRestart: (id: string) => void;
  onReset: (clock: ClockConfig) => void;
  onStop: (id: string) => void;
  onEdit: (clock: ClockConfig) => void;
  onTogglePositionEdit: (id: string, enabled: boolean) => void;
  onToggleVisibility: (clock: ClockConfig) => void;
  onDelete: (clock: ClockConfig) => void;
}

function useClockRowModel(props: ClockItemProps) {
  const { clock, tick, displays, toggleHotkey, resetHotkey, isDisconnected } =
    props;
  const status = tick?.status ?? "IDLE";
  const displayModel = getClockDisplayModel(clock, tick ?? null);
  const statusLabel = formatClockStatusLabel(status);
  const matchedDisplay = displays.find((d) => d.id === clock.monitorId);
  const fullDisplayText = matchedDisplay
    ? formatDisplayLabel(matchedDisplay, displays)
    : "Chưa thấy màn hình đã chọn";
  const shortDisplayText = isDisconnected
    ? "Mất màn"
    : matchedDisplay
      ? formatShortDisplayLabel(matchedDisplay, displays)
      : "—";

  const primaryLabel =
    status === "IDLE"
      ? "Bắt đầu"
      : status === "RUNNING" || status === "OVERTIME"
        ? "Tạm dừng"
        : status === "PAUSED"
          ? "Tiếp tục"
          : "Chạy lại";

  const primaryClass =
    status === "RUNNING" || status === "OVERTIME"
      ? "bg-amber-400 text-slate-950 hover:bg-amber-300"
      : "bg-emerald-500 text-slate-950 hover:bg-emerald-400";

  const canStop =
    status === "RUNNING" || status === "PAUSED" || status === "OVERTIME";
  const canReset = status !== "IDLE";

  const resolvedToggleHotkey = toggleHotkey ?? `Ctrl+Alt+${clock.slot}`;
  const resolvedResetHotkey = resetHotkey ?? `Ctrl+Alt+Shift+${clock.slot}`;

  const handlePrimary = () => {
    if (status === "IDLE") {
      props.onStart(clock.id);
    } else if (status === "RUNNING" || status === "OVERTIME") {
      props.onPause(clock.id);
    } else if (status === "PAUSED") {
      props.onResume(clock.id);
    } else if (status === "FINISHED") {
      props.onRestart(clock.id);
    }
  };

  return {
    displayModel,
    statusLabel,
    fullDisplayText,
    shortDisplayText,
    primaryLabel,
    primaryClass,
    canStop,
    canReset,
    resolvedToggleHotkey,
    resolvedResetHotkey,
    handlePrimary,
  };
}

function ClockActionGroups({
  props,
  model,
}: {
  props: ClockItemProps;
  model: ReturnType<typeof useClockRowModel>;
}) {
  const {
    clock,
    isDisconnected,
    isEditingPosition,
    busy = false,
    onReset,
    onStop,
    onTogglePositionEdit,
    onToggleVisibility,
    onEdit,
    onDelete,
  } = props;

  return (
    <div className="inline-flex flex-wrap items-center gap-2">
      {/* Group 1: Điều khiển chạy giờ */}
      <div
        role="group"
        aria-label="Điều khiển chạy đồng hồ"
        className="inline-flex items-center divide-x divide-slate-700/80 overflow-hidden rounded-lg border border-slate-700/80 bg-slate-800/80"
      >
        <button
          type="button"
          onClick={model.handlePrimary}
          disabled={busy}
          className={`inline-flex h-8 w-[74px] items-center justify-center text-xs font-bold whitespace-nowrap transition disabled:opacity-50 ${model.primaryClass}`}
        >
          {model.primaryLabel}
        </button>
        <button
          type="button"
          onClick={() => onReset(clock)}
          disabled={busy || !model.canReset}
          className="inline-flex h-8 w-[54px] items-center justify-center bg-slate-800 text-xs font-semibold text-slate-200 whitespace-nowrap transition hover:bg-slate-700 disabled:opacity-40"
        >
          Đặt lại
        </button>
        <button
          type="button"
          onClick={() => onStop(clock.id)}
          disabled={busy || !model.canStop}
          className="inline-flex h-8 w-[62px] items-center justify-center bg-rose-500/15 text-xs font-semibold text-rose-200 whitespace-nowrap transition hover:bg-rose-500/25 disabled:opacity-40"
        >
          Kết thúc
        </button>
      </div>

      {/* Group 2: Vị trí, hiển thị, sửa & xóa */}
      <div
        role="group"
        aria-label="Tùy chỉnh đồng hồ"
        className="inline-flex items-center divide-x divide-slate-700/80 overflow-hidden rounded-lg border border-slate-700/80 bg-slate-800/80"
      >
        <button
          type="button"
          onClick={() => onTogglePositionEdit(clock.id, !isEditingPosition)}
          disabled={busy || !clock.visible || isDisconnected}
          title="Kéo thả vị trí đồng hồ trên màn hình phụ"
          className={`inline-flex h-8 w-[48px] items-center justify-center text-xs font-semibold whitespace-nowrap transition disabled:opacity-40 ${
            isEditingPosition
              ? "bg-sky-500 text-slate-950 hover:bg-sky-400"
              : "bg-slate-800 text-sky-300 hover:bg-slate-700"
          }`}
        >
          {isEditingPosition ? "Xong" : "Vị trí"}
        </button>
        <button
          type="button"
          onClick={() => onToggleVisibility(clock)}
          disabled={busy}
          className="inline-flex h-8 w-[42px] items-center justify-center bg-slate-800 text-xs font-medium text-slate-200 whitespace-nowrap transition hover:bg-slate-700 disabled:opacity-50"
        >
          {clock.visible ? "Ẩn" : "Hiện"}
        </button>
        <button
          type="button"
          onClick={() => onEdit(clock)}
          disabled={busy}
          className="inline-flex h-8 w-[42px] items-center justify-center bg-slate-800 text-xs font-medium text-slate-200 whitespace-nowrap transition hover:bg-slate-700 disabled:opacity-50"
        >
          Sửa
        </button>
        <button
          type="button"
          onClick={() => onDelete(clock)}
          disabled={busy}
          className="inline-flex h-8 w-[40px] items-center justify-center bg-slate-900/60 text-xs font-medium text-rose-300 whitespace-nowrap transition hover:bg-rose-500/20 disabled:opacity-50"
        >
          Xóa
        </button>
      </div>
    </div>
  );
}

export function ClockCard(props: ClockItemProps) {
  const { clock, hasHotkeyConflict = false, isDisconnected } = props;
  const model = useClockRowModel(props);

  return (
    <tr className="transition hover:bg-slate-800/35">
      <td className="w-9 px-2.5 py-2.5 font-mono text-xs font-bold text-sky-400 whitespace-nowrap">
        #{clock.slot}
      </td>

      <td className="max-w-[160px] px-2 py-2.5">
        <div className="flex items-center gap-2">
          <span
            title={
              isDisconnected
                ? "Mất màn hình phụ"
                : clock.visible
                  ? "Đang hiển thị trên màn hình"
                  : "Đang ẩn"
            }
            className={`h-2 w-2 shrink-0 rounded-full ${
              isDisconnected
                ? "bg-rose-400"
                : clock.visible
                  ? "bg-emerald-400"
                  : "bg-slate-600"
            }`}
          />
          <span
            className="truncate text-sm font-semibold text-white"
            title={clock.name}
          >
            {clock.name}
          </span>
        </div>
      </td>

      <td className="px-2 py-2.5 text-xs text-slate-300 whitespace-nowrap">
        {clock.mode === "countdown" ? "Ngược" : "Xuôi"}
      </td>

      <td className="px-2 py-2.5 text-xs text-slate-300 whitespace-nowrap">
        {clock.style === "digital" ? "Số" : "Tròn"}
      </td>

      <td
        className={`px-2 py-2.5 text-xs whitespace-nowrap ${
          isDisconnected ? "font-semibold text-rose-300" : "text-slate-300"
        }`}
        title={`${model.fullDisplayText} • (${clock.x}, ${clock.y}) ${clock.width}×${clock.height}`}
      >
        {model.shortDisplayText}
      </td>

      <td
        className={`px-2 py-2.5 font-mono text-xs whitespace-nowrap ${
          hasHotkeyConflict ? "font-semibold text-amber-300" : "text-slate-400"
        }`}
        title={`Chạy/Dừng: ${model.resolvedToggleHotkey} • Đặt lại: ${model.resolvedResetHotkey}`}
      >
        {model.resolvedToggleHotkey}
        {hasHotkeyConflict ? " !" : ""}
      </td>

      <td className="px-2 py-2.5 text-right whitespace-nowrap">
        <div
          style={{ color: model.displayModel.colorHex }}
          className="font-mono text-base font-bold leading-tight tabular-nums"
        >
          {model.displayModel.timeText}
        </div>
        <div
          style={{ color: model.displayModel.colorHex }}
          className="text-[10px] font-semibold uppercase tracking-wide opacity-85"
        >
          {model.displayModel.badgeText ?? model.statusLabel}
        </div>
      </td>

      <td className="px-2.5 py-2.5 text-right whitespace-nowrap">
        <ClockActionGroups props={props} model={model} />
      </td>
    </tr>
  );
}

export function ClockCompactRow(props: ClockItemProps) {
  const { clock, hasHotkeyConflict = false, isDisconnected } = props;
  const model = useClockRowModel(props);

  return (
    <article className="space-y-2 px-3 py-2.5 transition hover:bg-slate-800/35">
      <div className="flex items-center justify-between gap-3">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span className="shrink-0 font-mono text-xs font-bold text-sky-400">
              #{clock.slot}
            </span>
            <span
              className={`h-2 w-2 shrink-0 rounded-full ${
                isDisconnected
                  ? "bg-rose-400"
                  : clock.visible
                    ? "bg-emerald-400"
                    : "bg-slate-600"
              }`}
            />
            <span className="truncate text-sm font-semibold text-white">
              {clock.name}
            </span>
          </div>

          <p className="mt-0.5 truncate text-[11px] text-slate-400">
            <span>{clock.mode === "countdown" ? "Ngược" : "Xuôi"}</span>
            <span className="mx-1 text-slate-600">·</span>
            <span>{clock.style === "digital" ? "Số" : "Tròn"}</span>
            <span className="mx-1 text-slate-600">·</span>
            <span className={isDisconnected ? "text-rose-300" : ""}>
              {model.shortDisplayText}
            </span>
            <span className="mx-1 text-slate-600">·</span>
            <span className={hasHotkeyConflict ? "text-amber-300" : ""}>
              {model.resolvedToggleHotkey}
            </span>
          </p>
        </div>

        <div className="shrink-0 text-right">
          <div
            style={{ color: model.displayModel.colorHex }}
            className="font-mono text-base font-bold leading-tight tabular-nums"
          >
            {model.displayModel.timeText}
          </div>
          <div
            style={{ color: model.displayModel.colorHex }}
            className="text-[10px] font-semibold uppercase tracking-wide opacity-85"
          >
            {model.displayModel.badgeText ?? model.statusLabel}
          </div>
        </div>
      </div>

      <div className="flex justify-end">
        <ClockActionGroups props={props} model={model} />
      </div>
    </article>
  );
}
