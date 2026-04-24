import { writable } from 'svelte/store';
import type { SymlinkEntry, Theme } from './types';

export const currentDirectory = writable<string | null>(null);
export const activeEntries = writable<SymlinkEntry[]>([]);
export const disabledEntries = writable<SymlinkEntry[]>([]);
export const selectedPaths = writable<Set<string>>(new Set());
export const theme = writable<Theme>('system');
export const isLoading = writable(false);
export const errorMessage = writable<string | null>(null);
