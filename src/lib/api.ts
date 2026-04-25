import { invoke } from '@tauri-apps/api/core';
import type { DirectoryListing, SymlinkEntry, Config } from './types';

export const listDirectory = (path: string) =>
  invoke<DirectoryListing>('list_directory', { path });

export const createSymlink = (dir: string, target: string, overwrite: boolean, keepBoth = false, linkName?: string) =>
  invoke<SymlinkEntry>('create_symlink', { dir, target, overwrite, keepBoth, linkName: linkName ?? null });

export const deleteSymlink = (path: string) =>
  invoke<void>('delete_symlink', { path });

export const disableSymlink = (path: string) =>
  invoke<SymlinkEntry>('disable_symlink', { path });

export const enableSymlink = (path: string) =>
  invoke<SymlinkEntry>('enable_symlink', { path });

export const resolveDropPath = (path: string) =>
  invoke<string>('resolve_drop_path', { path });

export const loadConfig = () =>
  invoke<Config>('load_config');

export const saveConfig = (cfg: Config) =>
  invoke<void>('save_config', { cfg });

export const clearConfig = () =>
  invoke<void>('clear_config');

export const renameSymlink = (path: string, newName: string, overwrite: boolean) =>
  invoke<SymlinkEntry>('rename_symlink', { path, newName, overwrite });

export const openInFileManager = (path: string) =>
  invoke<void>('open_in_file_manager', { path });

export const validateDragOut = (paths: string[]) =>
  invoke<string[]>('validate_drag_out', { paths });

export const getDragIconPath = () =>
  invoke<string>('get_drag_icon_path');
