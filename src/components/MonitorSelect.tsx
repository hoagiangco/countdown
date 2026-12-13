"use client";

import { useEffect, useRef, useState } from "react";

export interface SelectOption {
  value: string;
  label: string;
  shortLabel?: string;
}

interface MonitorSelectProps {
  value: string;
  options: SelectOption[];
  onChange: (value: string) => void;
  ariaLabel?: string;
  title?: string;
  compactTrigger?: boolean;
  menuAlign?: "left" | "right";
  className?: string;
  buttonClassName?: string;
}

/**
 * Custom DOM dropdown so selecting a monitor never opens a native OS popup
 * that would steal keyboard focus while focus-lock (WS_EX_NOACTIVATE) is enabled.
 */
export function MonitorSelect({
  value,
  options,
  onChange,
  ariaLabel,
  title,
  compactTrigger = false,
  menuAlign = "left",
  className = "",
  buttonClassName = "",
}: MonitorSelectProps) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (!open) {
      return;
    }
    const handlePointerDown = (e: MouseEvent) => {
      if (rootRef.current && !rootRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    window.addEventListener("mousedown", handlePointerDown);
    return () => window.removeEventListener("mousedown", handlePointerDown);
  }, [open]);

  const selected = options.find((opt) => opt.value === value) ?? options[0];
  const triggerText = compactTrigger
    ? (selected?.shortLabel ?? selected?.label ?? "Màn hình")
    : (selected?.label ?? "Chọn màn hình");

  return (
    <div ref={rootRef} className={`relative ${className}`}>
      <button
        type="button"
        aria-label={ariaLabel}
        aria-haspopup="listbox"
        aria-expanded={open}
        title={title ?? selected?.label}
        onClick={() => setOpen((prev) => !prev)}
        className={`flex w-full items-center justify-between gap-1.5 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-left text-xs text-white transition hover:border-slate-500 ${buttonClassName}`}
      >
        <span className="truncate">{triggerText}</span>
        <span aria-hidden="true" className="shrink-0 text-[10px] text-slate-400">
          {open ? "▲" : "▼"}
        </span>
      </button>

      {open && (
        <ul
          role="listbox"
          className={`absolute ${
            menuAlign === "right" ? "right-0" : "left-0"
          } z-50 mt-1 max-h-48 min-w-[210px] overflow-y-auto rounded-lg border border-slate-700 bg-slate-900 py-1 shadow-xl`}
        >
          {options.map((opt) => {
            const isSelected = opt.value === value;
            return (
              <li key={opt.value}>
                <button
                  type="button"
                  role="option"
                  aria-selected={isSelected}
                  onClick={() => {
                    onChange(opt.value);
                    setOpen(false);
                  }}
                  className={`block w-full px-3 py-1.5 text-left text-xs whitespace-nowrap transition ${
                    isSelected
                      ? "bg-sky-500/20 font-semibold text-sky-200"
                      : "text-slate-200 hover:bg-slate-800"
                  }`}
                >
                  {opt.label}
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}
