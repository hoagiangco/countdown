import { create } from "zustand";
import type {
  ClockConfig,
  ClockTick,
  DisplayInfo,
  DisplayStatus,
  FocusStatus,
  HealthStatus,
  HotkeyConfig,
  HotkeyConflict,
  HotkeyStateResponse,
} from "@/types/clock";
import {
  checkHealth,
  extractAppError,
  getClockTicks,
  getControlFocusStatus,
  getDisplayStatus,
  listClocks,
  listHotkeys,
} from "@/services/tauri";

interface ClockStoreState {
  clocks: ClockConfig[];
  ticks: Record<string, ClockTick>;
  displays: DisplayInfo[];
  disconnectedClockIds: string[];
  hotkeys: HotkeyConfig[];
  hotkeyConflicts: HotkeyConflict[];
  focusStatus: FocusStatus | null;
  health: HealthStatus | null;
  loading: boolean;
  error: string | null;
  loadInitial: () => Promise<void>;
  setClocks: (clocks: ClockConfig[]) => void;
  applyTick: (tick: ClockTick) => void;
  applyDisplayStatus: (status: DisplayStatus) => void;
  applyHotkeyState: (state: HotkeyStateResponse) => void;
  applyFocusStatus: (status: FocusStatus) => void;
  setHotkeyConflicts: (conflicts: HotkeyConflict[]) => void;
  clearError: () => void;
}

export const useClockStore = create<ClockStoreState>((set) => ({
  clocks: [],
  ticks: {},
  displays: [],
  disconnectedClockIds: [],
  hotkeys: [],
  hotkeyConflicts: [],
  focusStatus: null,
  health: null,
  loading: false,
  error: null,

  loadInitial: async () => {
    set({ loading: true, error: null });
    try {
      const [clocks, ticksList, displayStatus, hotkeyState, health, focusStatus] =
        await Promise.all([
          listClocks(),
          getClockTicks(),
          getDisplayStatus(),
          listHotkeys(),
          checkHealth(),
          getControlFocusStatus().catch(() => null),
        ]);
      const ticks: Record<string, ClockTick> = {};
      for (const tick of ticksList) {
        ticks[tick.id] = tick;
      }
      set({
        clocks,
        ticks,
        displays: displayStatus.displays,
        disconnectedClockIds: displayStatus.disconnectedClockIds,
        hotkeys: hotkeyState.hotkeys,
        hotkeyConflicts: hotkeyState.conflicts,
        focusStatus,
        health,
        loading: false,
      });
    } catch (err) {
      const appErr = extractAppError(err);
      set({ loading: false, error: appErr.message });
    }
  },

  setClocks: (clocks) => set({ clocks }),

  applyTick: (tick) => {
    set((state) => {
      const existing = state.ticks[tick.id];
      if (existing && tick.sequence < existing.sequence) {
        return state;
      }
      return {
        ticks: {
          ...state.ticks,
          [tick.id]: tick,
        },
      };
    });
  },

  applyDisplayStatus: (status) => {
    set({
      displays: status.displays,
      disconnectedClockIds: status.disconnectedClockIds,
    });
  },

  applyHotkeyState: (state) => {
    set({
      hotkeys: state.hotkeys,
      hotkeyConflicts: state.conflicts,
    });
  },

  applyFocusStatus: (focusStatus) => set({ focusStatus }),

  setHotkeyConflicts: (conflicts) => set({ hotkeyConflicts: conflicts }),

  clearError: () => set({ error: null }),
}));
