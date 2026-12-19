// Shapes sent by the Rust core. Keep in step with core/src/status.rs, variants.rs, fixture_art.rs & trophies.rs.

export type HomeState =
  | "needsFolders"
  | "noManifest"
  | "appUpdateRequired"
  | "platformNotReleased"
  | "notInstalled"
  | "upToDate"
  | "updateAvailable"
  | "repair"
  | "gameUpdated"
  | "gameTooOld";

export type Store = "steam" | "epic" | "gamePass" | "manual";

export interface GameInstall {
  root: string;
  bundleDir: string;
  store: Store;
  protected: boolean;
  steamAppId: string | null;
  version: string | null;
}

export type Compatibility = "supported" | "newer" | "older" | "untested" | "unknown";

export type BundleStatus =
  | { kind: "original" }
  | { kind: "installed" }
  | { kind: "olderRelease"; version: string }
  | { kind: "unknown" }
  | { kind: "missing" };

export interface BundlePlan {
  name: string;
  status: BundleStatus;
  size: number;
  onDisk: string | null;
}

export type SkinStatus = "notInstalled" | "current" | "outdated" | "modified" | "devCopy";

export interface ChangelogSection {
  title: string;
  items: string[];
}

export interface ChangelogEntry {
  version: string;
  date: string;
  sections: ChangelogSection[];
}

export interface Snapshot {
  appVersion: string;
  platform: "win" | "mac";
  home: HomeState;
  game: GameInstall | null;
  gameCandidates: GameInstall[];
  userDir: string | null;
  userCandidates: string[];
  gameRunning: boolean;
  installedVersion: string | null;
  latestVersion: string | null;
  releaseDate: string | null;
  notesUrl: string | null;
  gameBuilds: string[];
  gameVersion: string | null;
  compatibility: Compatibility;
  minApp: string | null;
  manifestError: string | null;
  manifestStale: boolean;
  downloadBytes: number;
  bundles: BundlePlan[];
  skin: SkinStatus | null;
  blocked: string[];
  missing: string[];
  changelog: ChangelogEntry[];
  backup: { path: string; bytes: number; files: number };
  logDir: string;
  recovered: boolean;
  activeVariant: string;
}

export type Step =
  | "checking"
  | "downloading"
  | "backingUp"
  | "staging"
  | "swapping"
  | "finishing"
  | "restoring"
  | "copying"
  | "configuring";

export interface Progress {
  step: Step;
  label: string;
  detail: string;
  percent: number;
  cancellable: boolean;
}

export interface InstallReport {
  version: string;
  replaced: string[];
  skipped: string[];
  skinReplaced: boolean;
  skinDevCopy: boolean;
  warnings?: string[];
}

export interface RestoreReport {
  restored: string[];
  leftAlone: string[];
  missingBackup: string[];
  skinFilesRemoved: number;
  skinLeftAlone: boolean;
}

export interface EngineError {
  code:
    | "io"
    | "network"
    | "signature"
    | "manifest"
    | "hashMismatch"
    | "gameRunning"
    | "notWritable"
    | "blocked"
    | "missingGameFiles"
    | "cancelled"
    | "noGame"
    | "noUserDir"
    | "appTooOld"
    | "gameTooOld"
    | "platformNotReleased"
    | "other";
  message: string;
  names: string[];
}

// Theme & Club Variants (core/src/variants.rs)

export type VariantCategory = "signature" | "club" | "special";

export type LeagueId =
  | "bundesliga"
  | "premier-league"
  | "serie-a"
  | "la-liga"
  | "super-lig"
  | "brasileirao"
  | "primeira-liga";

export interface ThemeVariant {
  slug: string;
  name: string;
  subtitle: string;
  category: VariantCategory;
  league: LeagueId | null;
  bgDark: string;
  bg: string;
  surfaceDark: string;
  surface: string;
  surfaceRaised: string;
  surfaceLight: string;
  surfaceHover: string;
  primary: string;
  secondary: string;
  onPrimary: string;
  keyAttr: string;
  prefAttr: string;
}

export interface VariantStatus {
  active: string;
  activePitch: string;
  skinInstalled: boolean;
  variants: ThemeVariant[];
}

// Manual graphics slots (core/src/slots.rs)

export type GraphicsSlotKind = "stadiumBg" | "stadiumIn" | "city" | "trophy";
export type GraphicsSlotState = "empty" | "ready" | "warning";

export interface GraphicsSlotStatus {
  kind: GraphicsSlotKind;
  path: string | null;
  packRoot: string | null;
  configPath: string | null;
  recoveryConfigPath: string | null;
  linkRoot: string | null;
  skinFallbackRoot: string | null;
  /** False when the output sits outside FM's graphics tree. */
  engineReadable: boolean;
  fallback: boolean;
  images: number;
  mapped: number;
  unresolved: number;
  conflicting: number;
  conflictUnresolved: number;
  nativeBackgrounds: number;
  duplicateStadiumConfig: boolean;
  state: GraphicsSlotState;
  message: string | null;
  warnings: string[];
}

export interface CleanupReport {
  exeBackupsRemoved: number;
  linkArchivesRemoved: number;
  linkFarmsRemoved: number;
  legacyStateFieldsCleared: number;
  slotEntriesCleared: number;
  bytesFreed: number;
  failed: number;
}

// 25-League Fixture Art (core/src/fixture_art.rs)

export interface CompetitionArt {
  id: string;
  name: string;
  accent: string;
  hasCustomImage: boolean;
}

export interface FixtureArtStatus {
  enabled: boolean;
  skinInstalled: boolean;
  folder: string | null;
  customImages: number;
  competitions: CompetitionArt[];
}

// Optional Quick Advance Bar (core/src/quick_advance.rs)

export interface QuickAdvanceStatus {
  enabled: boolean;
  show7d: boolean;
  show30d: boolean;
  showMatch: boolean;
  gameDetected: boolean;
  skinInstalled: boolean;
  deltaAvailable: boolean;
  canRestore: boolean;
}

// Trophy packs (core/src/trophies.rs)

export type TrophyState = "missing" | "empty" | "needsSetup" | "ready";

export interface TrophyFolder {
  path: string;
  state: TrophyState;
  trophies: number;
  pending: number;
  unmatched: number;
  canUndo: boolean;
  isDefault: boolean;
  inGraphics: boolean;
  badName: boolean;
}

export interface TrophyStatus {
  defaultDir: string | null;
  folders: TrophyFolder[];
}

export interface TrophyReport {
  path: string;
  copied: number;
  trophies: number;
  renamed: number;
  unmatched: number;
}

export interface TrophyUndoReport {
  path: string;
  renamed: number;
  configs: number;
}

// Stadium backgrounds (core/src/stadiums.rs)

export type StadiumState = "missing" | "empty" | "needsSetup" | "ready" | "superseded";

export interface StadiumFolder {
  path: string;
  state: StadiumState;
  images: number;
  mappedClubs: number;
  canUndo: boolean;
  isDefault: boolean;
}

export interface StadiumStatus {
  defaultDir: string | null;
  folders: StadiumFolder[];
}

export interface StadiumReport {
  path: string;
  images: number;
  mappedClubs: number;
}

export interface StadiumUndoReport {
  path: string;
  restoredBackup: boolean;
}

// All-in-one graphics pack overview (core/src/graphics_packs.rs)

export type PackCategory = "faces" | "kits" | "stadiums" | "cities" | "trophies";
export type PackState = "missing" | "needsSetup" | "ready";

export interface PackSource {
  path: string;
  mappings: number;
  images: number;
  unresolved: number;
  state: string;
}

export interface PackSummary {
  category: PackCategory;
  state: PackState;
  folderCount: number;
  itemCount: number;
  primaryPath: string | null;
  downloadUrl: string;
  /** Every folder that contributes to this category. */
  sources?: PackSource[];
  /** Folders whose records were superseded by the single owner. */
  conflicts?: number;
  /** The central link folder, when it owns the picture slot. */
  centralOwner?: string | null;
  /** Images whose name/config entry no FM27 id could be read from. */
  unresolved?: number;
}

export interface LayoutIssue {
  id: string;
  path: string;
  ok: boolean;
  fixable: boolean;
}

export interface LayoutReport {
  graphicsDir: string | null;
  issues: LayoutIssue[];
}

export interface GraphicsOverview {
  graphicsDir: string | null;
  packs: PackSummary[];
  /** Folder-layout checks; older cached payloads may omit them. */
  layout?: LayoutReport;
}

export interface AutoSetupReport {
  configuredCategories: number;
  stadiumsMapped: number;
  trophiesConfigured: number;
  facesConfigured: number;
  citiesConfigured: number;
  warnings?: string[];
  overview: GraphicsOverview;
}

export interface PackInstallReport {
  category: PackCategory;
  destination: string;
  filesInstalled: number;
  overview: GraphicsOverview;
}

export type FolderKind = "logs" | "backups" | "game" | "user" | "skin" | "competitions";

export interface AppUpdate {
  version: string;
  notes: string | null;
  install: (onProgress: (percent: number | null) => void) => Promise<void>;
}

export interface FontOption {
  file: string;
  label: string;
}

export interface FontStatus {
  active: string | null;
  available: FontOption[];
}

export interface StartupBoostStatus {
  supported: boolean;
  installed: boolean;
  canRestore: boolean;
  detail: string | null;
}
