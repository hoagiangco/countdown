export type ClockMode = "countdown" | "countup";

export type ClockStyle = "digital" | "analog";

export type ClockStatus =
  | "IDLE"
  | "RUNNING"
  | "PAUSED"
  | "OVERTIME"
  | "FINISHED";

export type WarningLevel = "normal" | "warning" | "ended" | "overtime";

export interface ClockConfig {
  id: string;
  slot: number;
  name: string;
  mode: ClockMode;
  durationMs: number;
  allowOvertime: boolean;
  warningMs: number;
  style: ClockStyle;
  monitorId: string;
  x: number;
  y: number;
  width: number;
  height: number;
  visible: boolean;
  bgOpacity: number;
  fontSize: number;
}

export type CreateClockInput = Omit<ClockConfig, "id" | "slot">;

export interface ClockTick {
  id: string;
  status: ClockStatus;
  elapsedMs: number;
  remainingMs: number;
  overtimeMs: number;
  level: WarningLevel;
  sequence: number;
}

export interface DisplayInfo {
  id: string;
  name: string;
  x: number;
  y: number;
  width: number;
  height: number;
  scaleFactor: number;
  isPrimary: boolean;
}

export interface DisplayStatus {
  displays: DisplayInfo[];
  disconnectedClockIds: string[];
}

export type HotkeyAction = "toggle" | "reset";

export interface HotkeyConfig {
  slot: number;
  action: HotkeyAction;
  accelerator: string;
}

export interface HotkeyConflict {
  slot: number;
  action: HotkeyAction;
  accelerator: string;
  reason: string;
}

export interface HotkeyStateResponse {
  hotkeys: HotkeyConfig[];
  conflicts: HotkeyConflict[];
}

export interface AppError {
  code: string;
  message: string;
}

export interface HealthStatus {
  status: string;
  clockCount: number;
  dbReady: boolean;
}

export interface OverlayStyleFlags {
  hasTopmost: boolean;
  hasTransparent: boolean;
  hasNoactivate: boolean;
  hasToolwindow: boolean;
  isVisible: boolean;
}

export interface OverlayBounds {
  id: string;
  monitorId: string;
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface OverlayDiagnostic {
  id: string;
  editMode: boolean;
  bounds: OverlayBounds;
  flags: OverlayStyleFlags;
}

export interface EditModeEvent {
  id: string;
  enabled: boolean;
}

export interface FocusStatus {
  locked: boolean;
  isControlFocused: boolean;
  targetTitle: string;
  lastExternalTitle: string;
  canRestoreExternal: boolean;
}
