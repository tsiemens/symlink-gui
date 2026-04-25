import { writable } from 'svelte/store';
import type { SymlinkEntry, Theme, TargetDisplayMode } from './types';

export const currentDirectory = writable<string | null>(null);
export const activeEntries = writable<SymlinkEntry[]>([]);
export const disabledEntries = writable<SymlinkEntry[]>([]);
export const selectedPaths = writable<Set<string>>(new Set());
export const theme = writable<Theme>('system');
export const targetDisplayMode = writable<TargetDisplayMode>('absolute');
export const isLoading = writable(false);
export const errorMessage = writable<string | null>(null);
export const isDraggingOut = writable(false);

export interface Toast {
  id: number;
  message: string;
  kind: 'error' | 'info';
}

let _toastId = 0;

function createToastStore() {
  const { subscribe, update } = writable<Toast[]>([]);
  function remove(id: number) {
    update(ts => ts.filter(t => t.id !== id));
  }
  return {
    subscribe,
    add(message: string, kind: Toast['kind'] = 'error') {
      const id = ++_toastId;
      update(ts => [...ts, { id, message, kind }]);
      setTimeout(() => remove(id), 5000);
    },
    remove,
  };
}

export const toasts = createToastStore();
