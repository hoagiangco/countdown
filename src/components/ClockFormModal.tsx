"use client";

import { useEffect, useMemo, useState } from "react";
import { MonitorSelect } from "@/components/MonitorSelect";
import {
  formatDisplayLabel,
  getDefaultSlotPosition,
  hmsToMs,
  isClockActiveStatus,
  msToHms,
} from "@/lib/clockForm";
import type {
  ClockConfig,
  ClockMode,
  ClockStatus,
  ClockStyle,
  CreateClockInput,
  DisplayInfo,
} from "@/types/clock";

interface ClockFormModalProps {
  open: boolean;
  initialClock: ClockConfig | null;
  initialStatus?: ClockStatus;
  nextSlot: number;
  displays: DisplayInfo[];
  defaultMonitorId: string;
  focusLocked?: boolean;
  focusTargetTitle?: string;
  onUnlockFocus?: () => void;
  busy?: boolean;
  onClose: () => void;
  onCreate: (input: CreateClockInput) => Promise<void>;
  onUpdate: (config: ClockConfig) => Promise<void>;
}

const QUICK_MINUTES = [5, 10, 15, 20, 30] as const;
const QUICK_OPACITIES = [0, 25, 50, 75, 100] as const;
const QUICK_FONT_SIZES = [36, 56, 80, 120] as const;

export function ClockFormModal({
  open,
  initialClock,
  initialStatus,
  nextSlot,
  displays,
  defaultMonitorId,
  focusLocked = false,
  focusTargetTitle = "",
  onUnlockFocus,
  busy = false,
  onClose,
  onCreate,
  onUpdate,
}: ClockFormModalProps) {
  if (!open) {
    return null;
  }

  return (
    <ClockFormModalInner
      key={initialClock ? initialClock.id : `new-${nextSlot}`}
      initialClock={initialClock}
      initialStatus={initialStatus}
      nextSlot={nextSlot}
      displays={displays}
      defaultMonitorId={defaultMonitorId}
      focusLocked={focusLocked}
      focusTargetTitle={focusTargetTitle}
      onUnlockFocus={onUnlockFocus}
      busy={busy}
      onClose={onClose}
      onCreate={onCreate}
      onUpdate={onUpdate}
    />
  );
}

function ClockFormModalInner({
  initialClock,
  initialStatus,
  nextSlot,
  displays,
  defaultMonitorId,
  focusLocked = false,
  focusTargetTitle = "",
  onUnlockFocus,
  busy,
  onClose,
  onCreate,
  onUpdate,
}: Omit<ClockFormModalProps, "open">) {
  const isEditing = initialClock !== null;
  const modeLocked = isEditing && isClockActiveStatus(initialStatus);
  const defaultPos = getDefaultSlotPosition(nextSlot);
  const initialHms = initialClock
    ? msToHms(initialClock.durationMs)
    : { hours: 0, minutes: 15, seconds: 0 };

  const [name, setName] = useState(
    initialClock?.name ?? `Đồng hồ ${nextSlot}`,
  );
  const [mode, setMode] = useState<ClockMode>(
    initialClock?.mode ?? "countdown",
  );
  const [hours, setHours] = useState<number>(initialHms.hours);
  const [minutes, setMinutes] = useState<number>(initialHms.minutes);
  const [seconds, setSeconds] = useState<number>(initialHms.seconds);
  const [allowOvertime, setAllowOvertime] = useState<boolean>(
    initialClock?.allowOvertime ?? true,
  );
  const [warningSeconds, setWarningSeconds] = useState<number>(
    initialClock ? Math.floor(initialClock.warningMs / 1000) : 60,
  );
  const [style, setStyle] = useState<ClockStyle>(
    initialClock?.style ?? "digital",
  );
  const [monitorId, setMonitorId] = useState<string>(
    initialClock?.monitorId || defaultMonitorId || displays[0]?.id || "",
  );
  const [x, setX] = useState<number>(initialClock?.x ?? defaultPos.x);
  const [y, setY] = useState<number>(initialClock?.y ?? defaultPos.y);
  const [width, setWidth] = useState<number>(initialClock?.width ?? 320);
  const [height, setHeight] = useState<number>(initialClock?.height ?? 140);
  const [visible, setVisible] = useState<boolean>(
    initialClock?.visible ?? true,
  );
  const [bgOpacity, setBgOpacity] = useState<number>(
    initialClock?.bgOpacity ?? 75,
  );
  const [fontSize, setFontSize] = useState<number>(
    initialClock?.fontSize ?? 0,
  );
  const [formError, setFormError] = useState<string | null>(null);

  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && !busy) {
        onClose();
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [busy, onClose]);

  const handleStyleChange = (nextStyle: ClockStyle) => {
    setStyle(nextStyle);
    if (!isEditing) {
      if (nextStyle === "analog" && width === 320 && height === 140) {
        setWidth(220);
        setHeight(220);
      } else if (nextStyle === "digital" && width === 220 && height === 220) {
        setWidth(320);
        setHeight(140);
      }
    }
  };

  const handleQuickDuration = (mins: number) => {
    setHours(0);
    setMinutes(mins);
    setSeconds(0);
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setFormError(null);

    const trimmedName = name.trim();
    if (!trimmedName) {
      setFormError("Vui lòng nhập tên đồng hồ.");
      return;
    }

    const durationMs = mode === "countdown" ? hmsToMs(hours, minutes, seconds) : 0;
    if (mode === "countdown" && durationMs <= 0 && !allowOvertime) {
      setFormError(
        "Thời lượng đếm ngược phải lớn hơn 0 giây khi tắt chế độ quá giờ.",
      );
      return;
    }

    if (!Number.isFinite(width) || width < 120) {
      setFormError("Chiều rộng đồng hồ tối thiểu là 120 pixel.");
      return;
    }
    if (!Number.isFinite(height) || height < 64) {
      setFormError("Chiều cao đồng hồ tối thiểu là 64 pixel.");
      return;
    }

    const safeWarningMs =
      mode === "countdown"
        ? Math.max(0, Math.floor(warningSeconds || 0)) * 1000
        : 0;

    try {
      if (initialClock) {
        await onUpdate({
          ...initialClock,
          name: trimmedName,
          mode,
          durationMs,
          allowOvertime: mode === "countdown" ? allowOvertime : false,
          warningMs: safeWarningMs,
          style,
          monitorId,
          x: Math.round(x || 0),
          y: Math.round(y || 0),
          width: Math.round(width),
          height: Math.round(height),
          visible,
          bgOpacity: Math.min(100, Math.max(0, Math.round(bgOpacity))),
          fontSize:
            fontSize <= 0
              ? 0
              : Math.min(300, Math.max(16, Math.round(fontSize))),
        });
      } else {
        await onCreate({
          name: trimmedName,
          mode,
          durationMs,
          allowOvertime: mode === "countdown" ? allowOvertime : false,
          warningMs: safeWarningMs,
          style,
          monitorId,
          x: Math.round(x || 0),
          y: Math.round(y || 0),
          width: Math.round(width),
          height: Math.round(height),
          visible,
          bgOpacity: Math.min(100, Math.max(0, Math.round(bgOpacity))),
          fontSize:
            fontSize <= 0
              ? 0
              : Math.min(300, Math.max(16, Math.round(fontSize))),
        });
      }
    } catch (err) {
      setFormError(
        err instanceof Error
          ? err.message
          : typeof err === "object" && err !== null && "message" in err
            ? String(err.message)
            : "Không thể lưu đồng hồ. Vui lòng thử lại.",
      );
    }
  };

  const hasDisconnectedSavedMonitor =
    Boolean(monitorId) && !displays.some((d) => d.id === monitorId);

  const monitorOptions = useMemo(() => {
    const opts = displays.map((d) => ({
      value: d.id,
      label: formatDisplayLabel(d, displays),
    }));
    if (hasDisconnectedSavedMonitor) {
      opts.unshift({
        value: monitorId,
        label: "Màn hình đã lưu trước đó (đang ngắt kết nối)",
      });
    }
    return opts;
  }, [displays, hasDisconnectedSavedMonitor, monitorId]);

  const clampStep = (val: number, delta: number, min: number, max: number) =>
    Math.min(max, Math.max(min, Math.floor((Number.isFinite(val) ? val : 0) + delta)));

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="clock-form-title"
      onClick={(e) => {
        if (e.target === e.currentTarget && !busy) {
          onClose();
        }
      }}
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-xs"
    >
      <form
        onSubmit={(e) => void handleSubmit(e)}
        className="max-h-[92vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-slate-700 bg-slate-900 p-5 shadow-2xl"
      >
        <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
          <h2 id="clock-form-title" className="text-lg font-bold text-white">
            {isEditing ? `Sửa đồng hồ #${initialClock.slot}` : "Thêm đồng hồ mới"}
          </h2>
          <button
            type="button"
            onClick={onClose}
            disabled={busy}
            className="rounded-lg px-2.5 py-1 text-xs font-medium text-slate-400 hover:bg-slate-800 hover:text-white"
          >
            Đóng
          </button>
        </div>

        {focusLocked && (
          <div className="mt-3 flex flex-wrap items-center justify-between gap-2 rounded-lg border border-emerald-500/30 bg-emerald-500/10 px-3 py-2 text-xs text-emerald-200">
            <span>
              Keyboard đang hướng tới{" "}
              <strong className="text-white">{focusTargetTitle}</strong> (chỉ
              thao tác chuột).
            </span>
            {onUnlockFocus && (
              <button
                type="button"
                onClick={onUnlockFocus}
                className="rounded-md bg-slate-800 px-2.5 py-1 text-xs font-semibold text-white hover:bg-slate-700"
              >
                Bật Keyboard để gõ chữ
              </button>
            )}
          </div>
        )}

        {formError && (
          <div
            role="alert"
            className="mt-3 rounded-lg border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-200"
          >
            {formError}
          </div>
        )}

        <div className="mt-3.5 space-y-3">
          {/* Row 1: Name + Monitor */}
          <div className="grid gap-3 sm:grid-cols-2">
            <label className="block text-xs font-medium text-slate-300">
              Tên đồng hồ
              <input
                type="text"
                value={name}
                onChange={(e) => setName(e.target.value)}
                placeholder="Ví dụ: Phiên khai mạc"
                className="mt-1 w-full rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-white focus:border-sky-500 focus:outline-none"
              />
            </label>

            <div className="block text-xs font-medium text-slate-300">
              <span>Màn hình hiển thị</span>
              <MonitorSelect
                ariaLabel="Màn hình hiển thị"
                value={monitorId}
                options={monitorOptions}
                onChange={setMonitorId}
                className="mt-1"
                buttonClassName="bg-slate-950 px-3 py-2 text-sm"
              />
            </div>
          </div>

          {/* Row 2: Mode + Style */}
          <div className="grid gap-3 sm:grid-cols-2">
            <div>
              <span className="block text-xs font-medium text-slate-300">
                Chế độ đếm
              </span>
              <div className="mt-1 grid grid-cols-2 gap-1.5">
                <button
                  type="button"
                  disabled={modeLocked}
                  onClick={() => setMode("countdown")}
                  className={`rounded-lg border px-2.5 py-1.5 text-xs font-semibold transition disabled:opacity-50 ${
                    mode === "countdown"
                      ? "border-sky-500 bg-sky-500/20 text-sky-200"
                      : "border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                  }`}
                >
                  Đếm ngược
                </button>
                <button
                  type="button"
                  disabled={modeLocked}
                  onClick={() => setMode("countup")}
                  className={`rounded-lg border px-2.5 py-1.5 text-xs font-semibold transition disabled:opacity-50 ${
                    mode === "countup"
                      ? "border-sky-500 bg-sky-500/20 text-sky-200"
                      : "border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                  }`}
                >
                  Đếm xuôi
                </button>
              </div>
              {modeLocked && (
                <p className="mt-1 text-[11px] text-amber-300">
                  Đặt lại đồng hồ trước khi đổi chế độ đếm.
                </p>
              )}
            </div>

            <div>
              <span className="block text-xs font-medium text-slate-300">
                Kiểu dáng hiển thị
              </span>
              <div className="mt-1 grid grid-cols-2 gap-1.5">
                <button
                  type="button"
                  onClick={() => handleStyleChange("digital")}
                  className={`rounded-lg border px-2.5 py-1.5 text-xs font-semibold transition ${
                    style === "digital"
                      ? "border-sky-500 bg-sky-500/20 text-sky-200"
                      : "border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                  }`}
                >
                  Số (Digital)
                </button>
                <button
                  type="button"
                  onClick={() => handleStyleChange("analog")}
                  className={`rounded-lg border px-2.5 py-1.5 text-xs font-semibold transition ${
                    style === "analog"
                      ? "border-sky-500 bg-sky-500/20 text-sky-200"
                      : "border-slate-700 bg-slate-950 text-slate-300 hover:bg-slate-800"
                  }`}
                >
                  Tròn (Analog)
                </button>
              </div>
            </div>
          </div>

          {/* Row 3: Countdown options */}
          {mode === "countdown" && (
            <div className="space-y-2.5 rounded-xl border border-slate-800 bg-slate-950/60 p-3">
              <div className="flex flex-wrap items-end justify-between gap-3">
                <div className="grid grid-cols-3 gap-2">
                  <div className="text-[11px] text-slate-400">
                    <span>Giờ</span>
                    <div className="mt-0.5 flex items-center gap-1">
                      <button
                        type="button"
                        aria-label="Giảm giờ"
                        onClick={() => setHours((v) => clampStep(v, -1, 0, 99))}
                        className="h-8 w-7 rounded-md border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                      >
                        -
                      </button>
                      <input
                        type="number"
                        aria-label="Giờ"
                        min={0}
                        max={99}
                        value={hours}
                        onChange={(e) => setHours(Number(e.target.value))}
                        className="h-8 w-12 rounded-md border border-slate-700 bg-slate-900 px-1.5 text-center text-sm text-white"
                      />
                      <button
                        type="button"
                        aria-label="Tăng giờ"
                        onClick={() => setHours((v) => clampStep(v, 1, 0, 99))}
                        className="h-8 w-7 rounded-md border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                      >
                        +
                      </button>
                    </div>
                  </div>
                  <div className="text-[11px] text-slate-400">
                    <span>Phút</span>
                    <div className="mt-0.5 flex items-center gap-1">
                      <button
                        type="button"
                        aria-label="Giảm phút"
                        onClick={() =>
                          setMinutes((v) => clampStep(v, -1, 0, 59))
                        }
                        className="h-8 w-7 rounded-md border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                      >
                        -
                      </button>
                      <input
                        type="number"
                        aria-label="Phút"
                        min={0}
                        max={59}
                        value={minutes}
                        onChange={(e) => setMinutes(Number(e.target.value))}
                        className="h-8 w-12 rounded-md border border-slate-700 bg-slate-900 px-1.5 text-center text-sm text-white"
                      />
                      <button
                        type="button"
                        aria-label="Tăng phút"
                        onClick={() =>
                          setMinutes((v) => clampStep(v, 1, 0, 59))
                        }
                        className="h-8 w-7 rounded-md border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                      >
                        +
                      </button>
                    </div>
                  </div>
                  <div className="text-[11px] text-slate-400">
                    <span>Giây</span>
                    <div className="mt-0.5 flex items-center gap-1">
                      <button
                        type="button"
                        aria-label="Giảm giây"
                        onClick={() =>
                          setSeconds((v) => clampStep(v, -5, 0, 59))
                        }
                        className="h-8 w-7 rounded-md border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                      >
                        -
                      </button>
                      <input
                        type="number"
                        aria-label="Giây"
                        min={0}
                        max={59}
                        value={seconds}
                        onChange={(e) => setSeconds(Number(e.target.value))}
                        className="h-8 w-12 rounded-md border border-slate-700 bg-slate-900 px-1.5 text-center text-sm text-white"
                      />
                      <button
                        type="button"
                        aria-label="Tăng giây"
                        onClick={() =>
                          setSeconds((v) => clampStep(v, 5, 0, 59))
                        }
                        className="h-8 w-7 rounded-md border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                      >
                        +
                      </button>
                    </div>
                  </div>
                </div>

                <div className="flex flex-wrap gap-1.5">
                  {QUICK_MINUTES.map((m) => (
                    <button
                      key={m}
                      type="button"
                      onClick={() => handleQuickDuration(m)}
                      className="rounded-md border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-xs font-medium text-slate-300 hover:border-sky-500/60 hover:text-white"
                    >
                      {m} phút
                    </button>
                  ))}
                </div>
              </div>

              <div className="flex flex-wrap items-center justify-between gap-3 border-t border-slate-800/80 pt-2">
                <label className="flex items-center gap-2 text-xs text-slate-200">
                  <input
                    type="checkbox"
                    checked={allowOvertime}
                    onChange={(e) => setAllowOvertime(e.target.checked)}
                    className="h-4 w-4 rounded border-slate-600 accent-sky-500"
                  />
                  Cho phép đếm tiếp khi quá giờ
                </label>

                <label className="flex items-center gap-2 text-xs text-slate-200">
                  <span>Báo sắp hết trước (giây):</span>
                  <input
                    type="number"
                    min={0}
                    max={3600}
                    value={warningSeconds}
                    onChange={(e) => setWarningSeconds(Number(e.target.value))}
                    className="w-20 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1 text-sm text-white"
                  />
                </label>
              </div>
            </div>
          )}

          {/* Row 4: Position & Size */}
          <div>
            <span className="block text-xs font-medium text-slate-300">
              Vị trí & kích thước trên màn hình (pixel)
            </span>
            <div className="mt-1 grid grid-cols-4 gap-2">
              <label className="text-[11px] text-slate-400">
                X
                <input
                  type="number"
                  value={x}
                  onChange={(e) => setX(Number(e.target.value))}
                  className="mt-0.5 w-full rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-sm text-white"
                />
              </label>
              <label className="text-[11px] text-slate-400">
                Y
                <input
                  type="number"
                  value={y}
                  onChange={(e) => setY(Number(e.target.value))}
                  className="mt-0.5 w-full rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-sm text-white"
                />
              </label>
              <label className="text-[11px] text-slate-400">
                Rộng
                <input
                  type="number"
                  min={120}
                  value={width}
                  onChange={(e) => setWidth(Number(e.target.value))}
                  className="mt-0.5 w-full rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-sm text-white"
                />
              </label>
              <label className="text-[11px] text-slate-400">
                Cao
                <input
                  type="number"
                  min={64}
                  value={height}
                  onChange={(e) => setHeight(Number(e.target.value))}
                  className="mt-0.5 w-full rounded-lg border border-slate-700 bg-slate-950 px-2.5 py-1.5 text-sm text-white"
                />
              </label>
            </div>
          </div>

          {/* Row 5: Font Size & Background Opacity */}
          <div className="grid gap-3 sm:grid-cols-2">
            <div className="rounded-xl border border-slate-800 bg-slate-950/60 px-3 py-2">
              <div className="flex flex-wrap items-center justify-between gap-1.5">
                <span className="text-xs font-medium text-slate-300">
                  Cỡ chữ:{" "}
                  <strong className="tabular-nums text-white">
                    {fontSize <= 0 ? "Tự động" : `${fontSize}px`}
                  </strong>
                </span>
                <div className="flex items-center gap-1">
                  <button
                    type="button"
                    onClick={() => setFontSize(0)}
                    className={`rounded-md border px-1.5 py-0.5 text-[11px] font-medium transition ${
                      fontSize <= 0
                        ? "border-sky-500 bg-sky-500/20 text-sky-200"
                        : "border-slate-700 bg-slate-900 text-slate-300 hover:border-slate-500"
                    }`}
                  >
                    Tự động
                  </button>
                  {QUICK_FONT_SIZES.map((px) => (
                    <button
                      key={px}
                      type="button"
                      onClick={() => setFontSize(px)}
                      className={`rounded-md border px-1.5 py-0.5 text-[11px] font-medium transition ${
                        fontSize === px
                          ? "border-sky-500 bg-sky-500/20 text-sky-200"
                          : "border-slate-700 bg-slate-900 text-slate-300 hover:border-slate-500"
                      }`}
                    >
                      {px}
                    </button>
                  ))}
                </div>
              </div>
              <div className="mt-2 flex items-center gap-1.5">
                <button
                  type="button"
                  aria-label="Giảm cỡ chữ"
                  onClick={() =>
                    setFontSize((v) =>
                      clampStep(v <= 0 ? 56 : v, -4, 16, 300),
                    )
                  }
                  className="h-6 w-6 shrink-0 rounded border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                >
                  -
                </button>
                <input
                  type="range"
                  aria-label="Cỡ chữ đồng hồ"
                  min={16}
                  max={240}
                  step={2}
                  value={fontSize <= 0 ? 56 : fontSize}
                  onChange={(e) => setFontSize(Number(e.target.value))}
                  className="h-1.5 w-full cursor-pointer accent-sky-500"
                />
                <button
                  type="button"
                  aria-label="Tăng cỡ chữ"
                  onClick={() =>
                    setFontSize((v) =>
                      clampStep(v <= 0 ? 56 : v, 4, 16, 300),
                    )
                  }
                  className="h-6 w-6 shrink-0 rounded border border-slate-700 bg-slate-900 text-xs font-bold text-slate-200 hover:bg-slate-800"
                >
                  +
                </button>
              </div>
            </div>

            <div className="rounded-xl border border-slate-800 bg-slate-950/60 px-3 py-2">
              <div className="flex flex-wrap items-center justify-between gap-1.5">
                <span className="text-xs font-medium text-slate-300">
                  Độ đục nền:{" "}
                  <strong className="tabular-nums text-white">
                    {bgOpacity}%
                  </strong>
                </span>
                <div className="flex items-center gap-1">
                  {QUICK_OPACITIES.map((pct) => (
                    <button
                      key={pct}
                      type="button"
                      onClick={() => setBgOpacity(pct)}
                      className={`rounded-md border px-1.5 py-0.5 text-[11px] font-medium transition ${
                        bgOpacity === pct
                          ? "border-sky-500 bg-sky-500/20 text-sky-200"
                          : "border-slate-700 bg-slate-900 text-slate-300 hover:border-slate-500"
                      }`}
                    >
                      {pct}%
                    </button>
                  ))}
                </div>
              </div>
              <input
                type="range"
                aria-label="Độ đục nền đồng hồ"
                min={0}
                max={100}
                step={5}
                value={bgOpacity}
                onChange={(e) => setBgOpacity(Number(e.target.value))}
                className="mt-2.5 h-1.5 w-full cursor-pointer accent-sky-500"
              />
            </div>
          </div>
        </div>

        <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-slate-800 pt-3.5">
          <label className="flex items-center gap-2 text-xs text-slate-200">
            <input
              type="checkbox"
              checked={visible}
              onChange={(e) => setVisible(e.target.checked)}
              className="h-4 w-4 rounded border-slate-600 accent-sky-500"
            />
            Hiển thị đồng hồ nổi ngay sau khi lưu
          </label>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onClose}
              disabled={busy}
              className="rounded-lg border border-slate-700 bg-slate-800 px-3.5 py-2 text-xs font-semibold text-slate-200 hover:bg-slate-700 disabled:opacity-50"
            >
              Hủy bỏ
            </button>
            <button
              type="submit"
              disabled={busy}
              className="rounded-lg bg-sky-500 px-4 py-2 text-xs font-bold text-slate-950 hover:bg-sky-400 disabled:opacity-50"
            >
              {busy
                ? "Đang lưu..."
                : isEditing
                  ? "Lưu thay đổi"
                  : "Tạo đồng hồ"}
            </button>
          </div>
        </div>
      </form>
    </div>
  );
}
