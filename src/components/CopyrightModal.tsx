"use client";

import { useEffect } from "react";
import { COPYRIGHT_INFO } from "@/lib/copyright";

interface CopyrightModalProps {
  open: boolean;
  onClose: () => void;
}

export function CopyrightModal({ open, onClose }: CopyrightModalProps) {
  useEffect(() => {
    if (!open) {
      return;
    }
    const handleEsc = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        onClose();
      }
    };
    window.addEventListener("keydown", handleEsc);
    return () => window.removeEventListener("keydown", handleEsc);
  }, [open, onClose]);

  if (!open) {
    return null;
  }

  const info = COPYRIGHT_INFO;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-labelledby="copyright-modal-title"
      onClick={(e) => {
        if (e.target === e.currentTarget) {
          onClose();
        }
      }}
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-xs"
    >
      <div className="max-h-[90vh] w-full max-w-lg overflow-y-auto rounded-2xl border border-slate-700 bg-slate-900 p-5 shadow-2xl">
        <div className="flex items-center justify-between border-b border-slate-800 pb-2.5">
          <h2 id="copyright-modal-title" className="text-base font-bold text-white">
            Thông tin bản quyền
          </h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg px-2.5 py-1 text-xs font-medium text-slate-400 hover:bg-slate-800 hover:text-white"
          >
            Đóng
          </button>
        </div>

        <div className="mt-3.5 space-y-2.5">
          {info.note && (
            <p className="rounded-lg border border-slate-800 bg-slate-950/60 px-3 py-2 text-xs leading-relaxed text-slate-300">
              {info.note}
            </p>
          )}

          <dl className="divide-y divide-slate-800/80 rounded-xl border border-slate-800 bg-slate-950/40">
            {info.fields.map((row) => (
              <div
                key={row.key}
                className="flex items-start justify-between gap-4 px-3 py-2 text-xs"
              >
                <dt className="shrink-0 text-slate-400">{row.label}</dt>
                <dd className="text-right font-medium text-slate-100 break-words">
                  {row.value}
                </dd>
              </div>
            ))}
          </dl>
        </div>

        <div className="mt-4 flex justify-end border-t border-slate-800 pt-3">
          <button
            type="button"
            onClick={onClose}
            className="rounded-lg bg-sky-500 px-4 py-1.5 text-xs font-bold text-slate-950 hover:bg-sky-400"
          >
            Đóng
          </button>
        </div>
      </div>
    </div>
  );
}
