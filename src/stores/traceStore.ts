import { create } from 'zustand';

interface TraceEvent {
  id: string;
  timestamp: string;
  message: string;
  level: 'info' | 'warn' | 'error';
}

interface TraceState {
  traces: TraceEvent[];
  addTrace: (trace: TraceEvent) => void;
  clearTraces: () => void;
}

export const useTraceStore = create<TraceState>((set) => ({
  traces: [],
  addTrace: (trace) => set((state) => ({ traces: [...state.traces, trace] })),
  clearTraces: () => set({ traces: [] }),
}));
