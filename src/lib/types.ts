export interface SymlinkEntry {
  name: string;
  path: string;
  target: string;
  disabled: boolean;
  broken: boolean;
}

export interface DirectoryListing {
  path: string;
  active: SymlinkEntry[];
  disabled: SymlinkEntry[];
}

export type Theme = 'light' | 'dark' | 'system';

export type TargetDisplayMode = 'absolute' | 'relative';

export interface Config {
  last_directory: string | null;
  theme: Theme;
  target_display_mode: TargetDisplayMode;
}

export interface AppError {
  kind: string;
  message: string;
}
