import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type {
  AppError,
  ClockConfig,
  ClockTick,
  CreateClockInput,
  DisplayInfo,
  DisplayStatus,
  EditModeEvent,
  FocusStatus,
  HealthStatus,
  HotkeyAction,
  HotkeyConflict,
  HotkeyStateResponse,
  OverlayBounds,
  OverlayDiagnostic,
} from "@/types/clock";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function startCurrentWindowDragging(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  await getCurrentWindow().startDragging();
}

export function extractAppError(err: unknown): AppError {
  if (
    typeof err === "object" &&
    err !== null &&
    "code" in err &&
    "message" in err &&
    typeof err.code === "string" &&
    typeof err.message === "string"
  ) {
    return { code: err.code, message: err.message };
  }
  if (err instanceof Error) {
    return { code: "UNKNOWN_ERROR", message: err.message };
  }
  return {
    code: "UNKNOWN_ERROR",
    message: typeof err === "string" ? err : "Đã xảy ra lỗi không xác định.",
  };
}

async function safeInvoke<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!isTauriRuntime()) {
    throw {
      code: "NOT_TAURI",
      message: "Đang chạy ngoài môi trường ứng dụng desktop Tauri.",
    } satisfies AppError;
  }
  return invoke<T>(command, args);
}

export async function listClocks(): Promise<ClockConfig[]> {
  return safeInvoke<ClockConfig[]>("clock_list");
}

export async function getClockTicks(): Promise<ClockTick[]> {
  return safeInvoke<ClockTick[]>("clock_get_ticks");
}

export async function createClock(
  input: CreateClockInput,
): Promise<ClockConfig> {
  return safeInvoke<ClockConfig>("clock_create", { input });
}

export async function updateClock(config: ClockConfig): Promise<ClockConfig> {
  return safeInvoke<ClockConfig>("clock_update", { config });
}

export async function deleteClock(id: string): Promise<void> {
  return safeInvoke<void>("clock_delete", { id });
}

export async function startClock(id: string): Promise<ClockTick> {
  return safeInvoke<ClockTick>("clock_start", { id });
}

export async function pauseClock(id: string): Promise<ClockTick> {
  return safeInvoke<ClockTick>("clock_pause", { id });
}

export async function resumeClock(id: string): Promise<ClockTick> {
  return safeInvoke<ClockTick>("clock_resume", { id });
}

export async function resetClock(id: string): Promise<ClockTick> {
  return safeInvoke<ClockTick>("clock_reset", { id });
}

export async function stopClock(id: string): Promise<ClockTick> {
  return safeInvoke<ClockTick>("clock_stop", { id });
}

export async function listDisplays(): Promise<DisplayInfo[]> {
  return safeInvoke<DisplayInfo[]>("display_list");
}

export async function getDisplayStatus(): Promise<DisplayStatus> {
  return safeInvoke<DisplayStatus>("display_status");
}

export async function clockEditPosition(
  id: string,
  enabled: boolean,
): Promise<ClockConfig> {
  return safeInvoke<ClockConfig>("clock_edit_position", { id, enabled });
}

export async function checkHealth(): Promise<HealthStatus> {
  return safeInvoke<HealthStatus>("health_check");
}

export async function listHotkeys(): Promise<HotkeyStateResponse> {
  return safeInvoke<HotkeyStateResponse>("hotkey_list");
}

export async function updateHotkey(
  slot: number,
  action: HotkeyAction,
  accelerator: string,
): Promise<HotkeyStateResponse> {
  return safeInvoke<HotkeyStateResponse>("hotkey_update", {
    slot,
    action,
    accelerator,
  });
}

export async function resetDefaultHotkeys(): Promise<HotkeyStateResponse> {
  return safeInvoke<HotkeyStateResponse>("hotkey_reset_defaults");
}

export async function overlaySpawn(params: {
  id: string;
  monitorIndex: number;
  x: number;
  y: number;
  width: number;
  height: number;
}): Promise<OverlayBounds> {
  return safeInvoke<OverlayBounds>("overlay_spawn", params);
}

export async function overlayClose(id: string): Promise<void> {
  return safeInvoke<void>("overlay_close", { id });
}

export async function overlayCloseAll(): Promise<void> {
  return safeInvoke<void>("overlay_close_all");
}

export async function overlaySetEditMode(
  id: string,
  enabled: boolean,
): Promise<OverlayBounds> {
  return safeInvoke<OverlayBounds>("overlay_set_edit_mode", { id, enabled });
}

export async function overlayReassertTopmost(): Promise<void> {
  return safeInvoke<void>("overlay_reassert_topmost");
}

export async function overlayDiagnostics(): Promise<OverlayDiagnostic[]> {
  return safeInvoke<OverlayDiagnostic[]>("overlay_diagnostics");
}

export async function getControlFocusStatus(): Promise<FocusStatus> {
  return safeInvoke<FocusStatus>("control_focus_status");
}

export async function setControlFocusLock(
  locked: boolean,
): Promise<FocusStatus> {
  return safeInvoke<FocusStatus>("control_set_focus_lock", { locked });
}

export async function restoreExternalFocus(): Promise<FocusStatus> {
  return safeInvoke<FocusStatus>("control_restore_external_focus");
}

export async function listenClockTick(
  handler: (tick: ClockTick) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ClockTick>("clock:tick", (event) => {
    handler(event.payload);
  });
}

export async function listenClockStateChanged(
  handler: (tick: ClockTick) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ClockTick>("clock:state-changed", (event) => {
    handler(event.payload);
  });
}

export async function listenClockConfigChanged(
  handler: (configs: ClockConfig[]) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<ClockConfig[]>("clock:config-changed", (event) => {
    handler(event.payload);
  });
}

export async function listenEditMode(
  handler: (payload: EditModeEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<EditModeEvent>("clock:edit-mode", (event) => {
    handler(event.payload);
  });
}

export async function listenDisplayChanged(
  handler: (payload: DisplayStatus) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<DisplayStatus>("display:changed", (event) => {
    handler(event.payload);
  });
}

export async function listenHotkeyConflict(
  handler: (conflicts: HotkeyConflict[]) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<HotkeyConflict[]>("hotkey:conflict", (event) => {
    handler(event.payload);
  });
}

export async function listenFocusChanged(
  handler: (status: FocusStatus) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<FocusStatus>("focus:changed", (event) => {
    handler(event.payload);
  });
}
