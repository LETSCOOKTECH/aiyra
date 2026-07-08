import { create } from 'zustand';

interface RuntimeState {
  status: 'offline' | 'ready' | 'running' | 'error';
  sqliteConnected: boolean;
  modelsCount: number;
  setStatus: (status: 'offline' | 'ready' | 'running' | 'error') => void;
  setSqliteConnected: (connected: boolean) => void;
  setModelsCount: (count: number) => void;
}

export const useRuntimeStore = create<RuntimeState>((set) => ({
  status: 'offline',
  sqliteConnected: false,
  modelsCount: 0,
  setStatus: (status) => set({ status }),
  setSqliteConnected: (connected) => set({ sqliteConnected: connected }),
  setModelsCount: (count) => set({ modelsCount: count }),
}));
