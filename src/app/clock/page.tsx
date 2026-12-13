"use client";

import { Suspense, useCallback, useEffect, useState } from "react";
import { useSearchParams } from "next/navigation";
import { AnalogClock } from "@/components/AnalogClock";
import { DigitalClock } from "@/components/DigitalClock";
import { getClockDisplayModel } from "@/lib/clockDisplay";
import {
  clockEditPosition,
  getClockTicks,
  isTauriRuntime,
  listClocks,
  listenClockConfigChanged,
  listenClockStateChanged,
  listenClockTick,
  listenEditMode,
  overlaySetEditMode,
  startCurrentWindowDragging,
} from "@/services/tauri";
import type { ClockConfig, ClockTick } from "@/types/clock";

function ClockOverlayContent() {
  const searchParams = useSearchParams();
  const clockId = searchParams.get("id") ?? "clock-1";
  const [config, setConfig] = useState<ClockConfig | null>(null);
  const [tick, setTick] = useState<ClockTick | null>(null);
  const [editMode, setEditMode] = useState(false);

  useEffect(() => {
    let active = true;

    const hydrate = async () => {
      if (!isTauriRuntime()) {
        return;
      }
      try {
        const [configs, ticks] = await Promise.all([
          listClocks(),
          getClockTicks(),
        ]);
        if (!active) {
          return;
        }
        const matchedCfg = configs.find((c) => c.id === clockId) ?? null;
        const matchedTick = ticks.find((t) => t.id === clockId) ?? null;
        setConfig(matchedCfg);
        setTick(matchedTick);
      } catch {
        // Prototype windows not registered in ClockManager fall back to default preview.
      }
    };

    void hydrate();

    let unlistenTick: (() => void) | undefined;
    let unlistenState: (() => void) | undefined;
    let unlistenConfig: (() => void) | undefined;
    let unlistenEdit: (() => void) | undefined;

    const handleTick = (incoming: ClockTick) => {
      if (incoming.id !== clockId) {
        return;
      }
      setTick((prev) => {
        if (prev && incoming.sequence < prev.sequence) {
          return prev;
        }
        return incoming;
      });
    };

    void listenClockTick(handleTick).then((fn) => {
      unlistenTick = fn;
    });

    void listenClockStateChanged(handleTick).then((fn) => {
      unlistenState = fn;
    });

    void listenClockConfigChanged((configs) => {
      const updated = configs.find((c) => c.id === clockId);
      if (updated) {
        setConfig(updated);
      }
    }).then((fn) => {
      unlistenConfig = fn;
    });

    void listenEditMode((payload) => {
      if (payload.id === clockId) {
        setEditMode(payload.enabled);
      }
    }).then((fn) => {
      unlistenEdit = fn;
    });

    return () => {
      active = false;
      unlistenTick?.();
      unlistenState?.();
      unlistenConfig?.();
      unlistenEdit?.();
    };
  }, [clockId]);

  const handleFinishEdit = useCallback(async () => {
    try {
      if (config) {
        await clockEditPosition(clockId, false);
      } else {
        await overlaySetEditMode(clockId, false);
      }
    } catch {
      await overlaySetEditMode(clockId, false);
    }
  }, [clockId, config]);

  const handleDragMouseDown = useCallback(
    (e: React.MouseEvent<HTMLDivElement>) => {
      if (!editMode || e.button !== 0) {
        return;
      }
      if ((e.target as HTMLElement).closest("button")) {
        return;
      }
      void startCurrentWindowDragging();
    },
    [editMode],
  );

  const model = getClockDisplayModel(config, tick);
  const bgOpacity = config?.bgOpacity ?? 75;
  const fontSize = config?.fontSize ?? 0;

  return (
    <div
      onMouseDown={handleDragMouseDown}
      className={`flex h-screen w-screen select-none items-center justify-center bg-transparent p-1 ${
        editMode ? "cursor-move" : ""
      }`}
    >
      {config?.style === "analog" ? (
        <AnalogClock
          model={model}
          bgOpacity={bgOpacity}
          fontSize={fontSize}
          fallbackWidth={config?.width}
          fallbackHeight={config?.height}
          editMode={editMode}
          onFinishEdit={() => void handleFinishEdit()}
        />
      ) : (
        <DigitalClock
          model={model}
          bgOpacity={bgOpacity}
          fontSize={fontSize}
          fallbackWidth={config?.width}
          fallbackHeight={config?.height}
          editMode={editMode}
          onFinishEdit={() => void handleFinishEdit()}
        />
      )}
    </div>
  );
}

export default function ClockOverlayPage() {
  return (
    <Suspense
      fallback={
        <div className="flex h-screen w-screen items-center justify-center bg-transparent" />
      }
    >
      <ClockOverlayContent />
    </Suspense>
  );
}
