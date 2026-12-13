"use client";

import { useEffect, useRef, useState } from "react";
import {
  resolveClockFontSize,
  type ClockDisplayModel,
} from "@/lib/clockDisplay";

interface DigitalClockProps {
  model: ClockDisplayModel;
  bgOpacity?: number;
  fontSize?: number;
  fallbackWidth?: number;
  fallbackHeight?: number;
  editMode?: boolean;
  onFinishEdit?: () => void;
}

export function DigitalClock({
  model,
  bgOpacity = 75,
  fontSize = 0,
  fallbackWidth = 320,
  fallbackHeight = 140,
  editMode = false,
  onFinishEdit,
}: DigitalClockProps) {
  const containerRef = useRef<HTMLDivElement>(null);
  const [boxSize, setBoxSize] = useState({
    width: fallbackWidth,
    height: fallbackHeight,
  });

  useEffect(() => {
    const el = containerRef.current;
    if (!el || typeof ResizeObserver === "undefined") {
      return;
    }
    const update = () => {
      const rect = el.getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        setBoxSize({ width: rect.width, height: rect.height });
      }
    };
    update();
    const observer = new ResizeObserver(update);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);

  const safeOpacity = Math.min(100, Math.max(0, bgOpacity));
  const alpha = safeOpacity / 100;
  const hasVisibleBg = safeOpacity > 0;
  const hasSubRow = Boolean(model.badgeText) || editMode;

  const effectiveFontPx = resolveClockFontSize({
    width: boxSize.width,
    height: boxSize.height,
    textLength: model.timeText.length,
    isAnalog: false,
    hasSubRow,
    customFontSize: fontSize,
  });
  const badgeFontPx = Math.max(10, Math.min(26, Math.round(effectiveFontPx * 0.22)));

  return (
    <div
      ref={containerRef}
      style={{
        backgroundColor: `rgba(2, 6, 23, ${editMode ? Math.max(0.55, alpha) : alpha})`,
      }}
      className={`relative flex h-full w-full flex-col items-center justify-center overflow-hidden rounded-2xl px-4 py-2 ${
        editMode
          ? "cursor-move border-2 border-dashed border-sky-400 shadow-lg backdrop-blur-sm"
          : hasVisibleBg
            ? "shadow-lg ring-1 ring-white/15 backdrop-blur-sm"
            : ""
      }`}
    >
      <span
        style={{ color: model.colorHex, fontSize: `${effectiveFontPx}px` }}
        className="pointer-events-none font-mono font-bold tabular-nums leading-none tracking-tight"
      >
        {model.timeText}
      </span>

      {model.badgeText && (
        <span
          style={{ color: model.colorHex, fontSize: `${badgeFontPx}px` }}
          className="pointer-events-none mt-1.5 font-bold uppercase tracking-widest leading-none"
        >
          {model.badgeText}
        </span>
      )}

      {editMode && (
        <div className="mt-1.5 flex items-center gap-2">
          <span className="pointer-events-none text-[11px] font-medium text-sky-300">
            Kéo · bấm ngoài để lưu
          </span>
          {onFinishEdit && (
            <button
              type="button"
              onClick={onFinishEdit}
              className="rounded bg-sky-500 px-2 py-0.5 text-[11px] font-semibold text-slate-950 hover:bg-sky-400"
            >
              Xong
            </button>
          )}
        </div>
      )}
    </div>
  );
}
