// The only file that talks to the Rust core. Outside Tauri (plain `npm run dev`
// in a browser) a mock stands in, so all screens can be previewed cleanly.

import type {
  AppUpdate,
  CleanupReport,
  EngineError,
  FixtureArtStatus,
  FolderKind,
  FontStatus,
  GraphicsSlotKind,
  GraphicsSlotStatus,
  InstallReport,
  Progress,
  QuickAdvanceStatus,
  RestoreReport,
  Snapshot,
  StartupBoostStatus,
  StadiumFolder,
  StadiumReport,
  StadiumStatus,
  StadiumUndoReport,
  TrophyFolder,
  TrophyReport,
  TrophyStatus,
  TrophyUndoReport,
  VariantStatus,
} from "./types";

export interface Api {
  snapshot(refresh: boolean): Promise<Snapshot>;
  install(force: boolean): Promise<InstallReport>;
  installBundled(): Promise<InstallReport>;
  installSkinZip(zipPath: string): Promise<InstallReport>;
  cancel(): Promise<void>;
  restoreBundles(): Promise<RestoreReport>;
  uninstall(restoreGraphics: boolean, preserveHmChannels: boolean): Promise<RestoreReport>;
  setGameDir(path: string): Promise<void>;
  setUserDir(path: string): Promise<void>;
  listVariants(): Promise<VariantStatus>;
  applyVariant(slug: string): Promise<VariantStatus>;
  applyPitch(pitch: string): Promise<VariantStatus>;
  fixtureArtStatus(): Promise<FixtureArtStatus>;
  setFixtureArt(enabled: boolean): Promise<FixtureArtStatus>;
  quickAdvanceStatus(): Promise<QuickAdvanceStatus>;
  setQuickAdvanceEnabled(enabled: boolean): Promise<QuickAdvanceStatus>;
  setQuickAdvanceButtons(show7d: boolean, show30d: boolean, showMatch: boolean): Promise<QuickAdvanceStatus>;
  pickFolder(title: string, startAt?: string | null): Promise<string | null>;
  pickFile(title: string, extensions: string[], startAt?: string | null): Promise<string | null>;
  openFolder(which: FolderKind): Promise<void>;
  trophies(): Promise<TrophyStatus>;
  inspectTrophies(path: string): Promise<TrophyFolder>;
  installTrophies(source: string): Promise<TrophyReport>;
  setupTrophies(path: string): Promise<TrophyReport>;
  undoTrophies(path: string): Promise<TrophyUndoReport>;
  openTrophyFolder(path: string): Promise<void>;
  stadiums(): Promise<StadiumStatus>;
  inspectStadiums(path: string): Promise<StadiumFolder>;
  setupStadiums(path: string): Promise<StadiumReport>;
  undoStadiums(path: string): Promise<StadiumUndoReport>;
  openStadiumFolder(path: string): Promise<void>;
  graphicsSlots(): Promise<GraphicsSlotStatus[]>;
  selectGraphicsSlot(kind: GraphicsSlotKind, path: string): Promise<GraphicsSlotStatus[]>;
  selectGraphicsSlotConfig(kind: GraphicsSlotKind, configPath: string): Promise<GraphicsSlotStatus>;
  selectGraphicsSlotRecovery(kind: GraphicsSlotKind, configPath: string): Promise<GraphicsSlotStatus>;
  clearGraphicsSlot(kind: GraphicsSlotKind): Promise<GraphicsSlotStatus[]>;
  cleanupLegacyVersions(): Promise<CleanupReport>;
  openLink(url: string): Promise<void>;
  relaunchElevated(): Promise<void>;
  verifyGameFiles(): Promise<void>;
  skinFontStatus(): Promise<FontStatus>;
  setSkinFont(font: string | null, language?: string | null): Promise<FontStatus>;
  startupBoostStatus(): Promise<StartupBoostStatus>;
  setStartupBoost(enabled: boolean): Promise<StartupBoostStatus>;
  checkAppUpdate(): Promise<AppUpdate | null>;
  onProgress(handler: (progress: Progress) => void): Promise<() => void>;
  onLog(handler: (line: string) => void): Promise<() => void>;
  minimise(): Promise<void>;
  toggleMaximise(): Promise<void>;
  onMaximised(handler: (maximised: boolean) => void): Promise<() => void>;
  close(): Promise<void>;
}

export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export function toEngineError(error: unknown): EngineError {
  if (error && typeof error === "object" && "code" in error && "message" in error) {
    const known = error as Partial<EngineError>;
    return {
      code: known.code ?? "other",
      message: String(known.message),
      names: Array.isArray(known.names) ? known.names : [],
    };
  }
  return { code: "other", message: error instanceof Error ? error.message : String(error), names: [] };
}

async function tauriApi(): Promise<Api> {
  const [{ invoke }, { listen }, { getCurrentWindow }, dialog] = await Promise.all([
    import("@tauri-apps/api/core"),
    import("@tauri-apps/api/event"),
    import("@tauri-apps/api/window"),
    import("@tauri-apps/plugin-dialog"),
  ]);
  const appWindow = getCurrentWindow();

  return {
    snapshot: (refresh) => invoke<Snapshot>("snapshot", { refresh }),
    install: (force) => invoke<InstallReport>("install", { force }),
    installBundled: () => invoke<InstallReport>("install_bundled"),
    installSkinZip: (zipPath) => invoke<InstallReport>("install_skin_zip", { zipPath }),
    cancel: () => invoke("cancel"),
    restoreBundles: () => invoke<RestoreReport>("restore_bundles"),
    uninstall: (restoreGraphics, preserveHmChannels) =>
      invoke<RestoreReport>("uninstall", { restoreGraphics, preserveHmChannels }),
    setGameDir: (path) => invoke("set_game_dir", { path }),
    setUserDir: (path) => invoke("set_user_dir", { path }),
    listVariants: () => invoke<VariantStatus>("list_variants"),
    applyVariant: (slug) => invoke<VariantStatus>("apply_variant", { slug }),
    applyPitch: (pitch) => invoke<VariantStatus>("apply_pitch", { pitch }),
    fixtureArtStatus: () => invoke<FixtureArtStatus>("fixture_art_status"),
    setFixtureArt: (enabled) => invoke<FixtureArtStatus>("set_fixture_art", { enabled }),
    quickAdvanceStatus: () => invoke<QuickAdvanceStatus>("quick_advance_status"),
    setQuickAdvanceEnabled: (enabled) => invoke<QuickAdvanceStatus>("set_quick_advance_enabled", { enabled }),
    setQuickAdvanceButtons: (show7d, show30d, showMatch) =>
      invoke<QuickAdvanceStatus>("set_quick_advance_buttons", {
        show7d,
        show30d,
        showMatch,
      }),
    pickFolder: async (title, startAt) => {
      const picked = await dialog.open({ directory: true, multiple: false, title, defaultPath: startAt ?? undefined });
      return typeof picked === "string" ? picked : null;
    },
    pickFile: async (title, extensions, startAt) => {
      const picked = await dialog.open({
        directory: false,
        multiple: false,
        title,
        defaultPath: startAt ?? undefined,
        filters: [{ name: extensions.map((extension) => extension.toUpperCase()).join(", "), extensions }],
      });
      return typeof picked === "string" ? picked : null;
    },
    openFolder: (which) => invoke("open_folder", { which }),
    trophies: () => invoke<TrophyStatus>("trophies"),
    inspectTrophies: (path) => invoke<TrophyFolder>("inspect_trophies", { path }),
    installTrophies: (source) => invoke<TrophyReport>("install_trophies", { source }),
    setupTrophies: (path) => invoke<TrophyReport>("setup_trophies", { path }),
    undoTrophies: (path) => invoke<TrophyUndoReport>("undo_trophies", { path }),
    openTrophyFolder: (path) => invoke("open_trophy_folder", { path }),
    stadiums: () => invoke<StadiumStatus>("stadiums"),
    inspectStadiums: (path) => invoke<StadiumFolder>("inspect_stadiums", { path }),
    setupStadiums: (path) => invoke<StadiumReport>("setup_stadiums", { path }),
    undoStadiums: (path) => invoke<StadiumUndoReport>("undo_stadiums", { path }),
    openStadiumFolder: (path) => invoke("open_stadium_folder", { path }),
    graphicsSlots: () => invoke<GraphicsSlotStatus[]>("graphics_slots"),
    selectGraphicsSlot: (kind, path) => invoke<GraphicsSlotStatus[]>("select_graphics_slot", { kind, path }),
    selectGraphicsSlotConfig: (kind, configPath) =>
      invoke<GraphicsSlotStatus>("select_graphics_slot_config", { slot: kind, configPath }),
    selectGraphicsSlotRecovery: (kind, configPath) =>
      invoke<GraphicsSlotStatus>("select_graphics_slot_recovery", { slot: kind, configPath }),
    clearGraphicsSlot: (kind) => invoke<GraphicsSlotStatus[]>("clear_graphics_slot", { kind }),
    cleanupLegacyVersions: () => invoke<CleanupReport>("cleanup_legacy_versions"),
    openLink: (url) => invoke("open_link", { url }),
    relaunchElevated: () => invoke("relaunch_elevated"),
    verifyGameFiles: () => invoke("verify_game_files"),
    skinFontStatus: () => invoke<FontStatus>("skin_font_status"),
    setSkinFont: (font, language) =>
      invoke<FontStatus>("set_skin_font", { font, language: language ?? null }),
    startupBoostStatus: () => invoke<StartupBoostStatus>("startup_boost_status"),
    setStartupBoost: (enabled) => invoke<StartupBoostStatus>("set_startup_boost", { enabled }),
    checkAppUpdate: async () => {
      const [{ check }, { relaunch }] = await Promise.all([
        import("@tauri-apps/plugin-updater"),
        import("@tauri-apps/plugin-process"),
      ]);
      const update = await check();
      if (!update) return null;
      return {
        version: update.version,
        notes: update.body ?? null,
        install: async (onProgress) => {
          let total = 0;
          let done = 0;
          await update.downloadAndInstall((event) => {
            if (event.event === "Started") {
              total = event.data.contentLength ?? 0;
              onProgress(total > 0 ? 0 : null);
            } else if (event.event === "Progress") {
              done += event.data.chunkLength;
              onProgress(total > 0 ? Math.min(100, (done / total) * 100) : null);
            } else {
              onProgress(100);
            }
          });
          await relaunch();
        },
      };
    },
    onProgress: (handler) => listen<Progress>("engine://progress", (event) => handler(event.payload)),
    onLog: (handler) => listen<string>("engine://log", (event) => handler(event.payload)),
    minimise: () => appWindow.minimize(),
    toggleMaximise: () => appWindow.toggleMaximize(),
    onMaximised: async (handler) => {
      const report = () => void appWindow.isMaximized().then(handler, () => {});
      report();
      return appWindow.onResized(report);
    },
    close: () => appWindow.close(),
  };
}

let instance: Promise<Api> | null = null;

export function api(): Promise<Api> {
  if (!instance) {
    instance = inTauri ? tauriApi() : import("./mock").then((module) => module.mockApi());
  }
  return instance;
}
