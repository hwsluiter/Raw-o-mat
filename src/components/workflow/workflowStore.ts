// Raw-o-mat workflow: shared types, backend calls and a small store.
import { invoke } from '@tauri-apps/api/core';
import { create } from 'zustand';

export type Dest = 'final' | 'finalRaw' | 'main' | 'backlog' | 'trash' | 'stay';

export interface Rule {
  rating: number;
  raw: Dest;
  jpg: Dest;
}
export interface Camera {
  short: string;
  exifName: string;
}
export interface Project {
  name: string;
  folder: string;
  page: number;
}
export interface EventName {
  name: string;
  lastUsed: number;
}
export interface ImportOptions {
  source: string;
  template: string;
  verify: boolean;
  skipTrashed: boolean;
  filterEnabled: boolean;
  filter: string;
  dateRangeEnabled: boolean;
  dateFrom: string;
  dateTo: string;
  cameras: Camera[];
}
export interface Profile {
  name: string;
  inbox: string;
  archiveRoot: string;
  projectsRoot: string;
  trashRoot: string;
  backlogName: string;
  finalName: string;
  finalRawName: string;
  monthFormat: string;
  import: ImportOptions;
  rules: Rule[];
  missingPartnerToMain: boolean;
  projects: Project[];
  events: EventName[];
  scanFolders: string[];
  keepRank: string[];
  trashDays: number;
}
export interface WorkflowConfig {
  activeProfile: string;
  profiles: Profile[];
}

export interface ImportItem {
  src: string;
  oldName: string;
  newName: string;
  destDir: string;
  cameraExif: string;
  cameraShort: string;
  serial: string;
  captured: string;
  size: number;
  status: 'new' | 'imported' | 'trashed';
  importedAt: number;
  selected: boolean;
}
export interface ImportPreview {
  items: ImportItem[];
  unknownCameras: string[];
}
export interface ImportReport {
  total: number;
  copied: number;
  verified: boolean;
  duplicates: number;
  failed: { src: string; error: string }[];
  folders: string[];
}
export interface PlanLine {
  target: string;
  label: string;
  groups: number;
  files: number;
}
export interface MovePlan {
  lines: PlanLine[];
  trashGroups: number;
  trashFiles: number;
  unrated: number;
  foreign: string[];
  eventConflicts: { name: string; planned: string; existing: string[] }[];
}
export interface MoveResult {
  groupsDone: number;
  filesCopied: number;
  collisions: string[];
  renamed: string[];
  finalReplaced: string[];
  promoted: string[];
  alreadyArchived: number;
  editsTaken: string[];
  editConflicts: string[];
  errors: string[];
  trashedFiles: number;
  unrated: number;
  foreign: string[];
}
export interface MoveRequest {
  folder: string;
  paths: string[];
  eventTargets: Record<string, string>;
  /** both copies edited: 'take' = edit of the source wins, 'keep' = archive edit stays, '' = ask */
  editChoice?: string;
}
export interface TrashInfo {
  root: string;
  days: number;
  totalFiles: number;
  totalBytes: number;
  expiredFiles: number;
  expiredBytes: number;
}
export interface Filing {
  kind: 'S' | 'E' | 'P';
  name: string;
}
export interface DupFile {
  path: string;
  rating: number;
  class: string;
  keep: boolean;
}
export interface DupGroup {
  key: string;
  sure: boolean;
  area: string;
  files: DupFile[];
}
export interface ScanReport {
  found: number;
  added: number;
  unchanged: number;
  vanished: number;
  cancelled: boolean;
}
export interface Progress {
  phase: string;
  current: number;
  total: number;
  name?: string;
}

export const wf = {
  getConfig: () => invoke<WorkflowConfig>('workflow_get_config'),
  saveConfig: (config: WorkflowConfig) => invoke<void>('workflow_save_config', { config }),
  defaultProfile: (test: boolean) => invoke<Profile>('workflow_default_profile', { test }),
  importPreview: (source?: string) => invoke<ImportPreview>('workflow_import_preview', { source: source || null }),
  importRun: (items: ImportItem[]) => invoke<ImportReport>('workflow_import_run', { items }),
  setFiling: (paths: string[], kind: string, name?: string) =>
    invoke<void>('workflow_set_filing', { paths, kind, name: name ?? null }),
  getFiling: (paths: string[]) => invoke<Record<string, Filing>>('workflow_get_filing', { paths }),
  movePlan: (request: MoveRequest) => invoke<MovePlan>('workflow_move_plan', { request }),
  moveRun: (request: MoveRequest) => invoke<MoveResult>('workflow_move_run', { request }),
  trashInfo: () => invoke<TrashInfo>('workflow_trash_info'),
  trashEmpty: () => invoke<TrashInfo>('workflow_trash_empty'),
  inventoryScan: () => invoke<ScanReport>('workflow_inventory_scan'),
  inventoryCancel: () => invoke<void>('workflow_inventory_cancel'),
  duplicates: () => invoke<DupGroup[]>('workflow_duplicates'),
  duplicatesApply: (groups: DupGroup[]) =>
    invoke<{ trashed: number; errors: string[] }>('workflow_duplicates_apply', { groups }),
};

export type FilingMenu = { kind: 'E' | 'P'; page: number } | null;
export type WorkflowDialog = 'import' | 'move' | 'trash' | 'rezeptbuch' | null;

interface WorkflowState {
  config: WorkflowConfig | null;
  filingMenu: FilingMenu;
  dialog: WorkflowDialog;
  manualChapter: string | null;
  filingVersion: number;
  load: () => Promise<WorkflowConfig>;
  save: (config: WorkflowConfig) => Promise<void>;
  updateActive: (fn: (p: Profile) => Profile) => Promise<void>;
  set: (partial: Partial<WorkflowState>) => void;
}

export const activeProfile = (config: WorkflowConfig | null): Profile | null =>
  config ? (config.profiles.find((p) => p.name === config.activeProfile) ?? config.profiles[0] ?? null) : null;

export const useWorkflowStore = create<WorkflowState>((set, get) => ({
  config: null,
  filingMenu: null,
  dialog: null,
  manualChapter: null,
  filingVersion: 0,
  load: async () => {
    const config = await wf.getConfig();
    set({ config });
    return config;
  },
  save: async (config) => {
    await wf.saveConfig(config);
    set({ config });
  },
  updateActive: async (fn) => {
    const config = get().config ?? (await get().load());
    const active = activeProfile(config);
    if (!active) return;
    const profiles = config.profiles.map((p) => (p.name === active.name ? fn(p) : p));
    await get().save({ ...config, profiles });
  },
  set: (partial) => set(partial),
}));

export const formatBytes = (bytes: number) => {
  if (bytes >= 1e9) return `${(bytes / 1e9).toFixed(1)} GB`;
  if (bytes >= 1e6) return `${(bytes / 1e6).toFixed(1)} MB`;
  return `${Math.round(bytes / 1e3)} kB`;
};
