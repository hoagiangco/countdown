"use client";

import { useEffect, useRef, useState } from "react";
import {
  resolveClockFontSize,
  type ClockDisplayModel,
} from "@/lib/clockDisplay";

interface AnalogClockProps {
  model: ClockDisplayModel;
  bgOpacity?: number;
  fontSize?: number;
  fallbackWidth?: number;
  fallbackHeight?: number;
  editMode?: boolean;
  onFinishEdit?: () => void;
}

const RADIUS = 86;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;

export function AnalogClock({
  model,
  bgOpacity = 75,
  fontSize = 0,
  fallbackWidth = 220,
  fallbackHeight = 220,
  editMode = false,
  onFinishEdit,
}: AnalogClockProps) {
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
  const clampedProgress = Math.min(1, Math.max(0, model.progress));
  const strokeDashoffset = CIRCUMFERENCE * (1 - clampedProgress);

  const effectiveFontPx = resolveClockFontSize({
    width: boxSize.width,
    height: boxSize.height,
    textLength: model.timeText.length,
    isAnalog: true,
    hasSubRow: Boolean(model.badgeText) || editMode,
    customFontSize: fontSize,
  });
  const badgeFontPx = Math.max(9, Math.min(20, Math.round(effectiveFontPx * 0.25)));

  return (
    <div
      ref={containerRef}
      className={`relative flex h-full w-full items-center justify-center overflow-hidden ${
        editMode
          ? "cursor-move rounded-2xl border-2 border-dashed border-sky-400 bg-slate-950/55 p-1.5"
          : "rounded-full"
      }`}
    >
      <svg
        viewBox="0 0 200 200"
        className={`pointer-events-none h-full w-full max-h-full max-w-full ${
          hasVisibleBg ? "drop-shadow-lg" : ""
        }`}
        aria-hidden="true"
      >
        <circle
          cx="100"
          cy="100"
          r="94"
          fill={`rgba(2, 6, 23, ${alpha})`}
          stroke={hasVisibleBg ? "rgba(255, 255, 255, 0.14)" : "none"}
          strokeWidth="2"
        />
        <circle
          cx="100"
          cy="100"
          r={RADIUS}
          fill="none"
          stroke="rgba(255, 255, 255, 0.12)"
          strokeWidth="10"
        />
        <circle
          cx="100"
          cy="100"
          r={RADIUS}
          fill="none"
          stroke={model.colorHex}
          strokeWidth="10"
          strokeLinecap="round"
          strokeDasharray={CIRCUMFERENCE}
          strokeDashoffset={strokeDashoffset}
          transform="rotate(-90 100 100)"
        />
      </svg>

      <div className="pointer-events-none absolute inset-0 flex flex-col items-center justify-center px-4 text-center">
        <span
          style={{ color: model.colorHex, fontSize: `${effectiveFontPx}px` }}
          className="font-mono font-bold tabular-nums leading-none tracking-tight"
        >
          {model.timeText}
        </span>

        {model.badgeText && (
          <span
            style={{ color: model.colorHex, fontSize: `${badgeFontPx}px` }}
            className="mt-1 font-bold uppercase tracking-widest leading-none"
          >
            {model.badgeText}
          </span>
        )}

        {editMode && onFinishEdit && (
          <button
            type="button"
            onClick={onFinishEdit}
            className="pointer-events-auto mt-1.5 rounded bg-sky-500 px-2 py-0.5 text-[11px] font-semibold text-slate-950 hover:bg-sky-400"
          >
            Xong
          </button>
        )}
      </div>
    </div>
  );
}
