import type { Api } from "./api";
import { BRAND } from "./brand";
import type {
  FixtureArtStatus,
  HomeState,
  MediaKind,
  MediaPackStatus,
  Progress,
  Snapshot,
  ThemeVariant,
  TrophyFolder,
  TrophyStatus,
  VariantStatus,
} from "./types";

const MOCK_VARIANTS: ThemeVariant[] = [
  {
    slug: "hollyman-crown-gold",
    name: "Hollyman Crown Gold",
    subtitle: "Koyu Lacivert & Altın — X: Holyymann3",
    category: "signature",
    bgDark: "#040914",
    bg: "#060e1f",
    surfaceDark: "#0a152b",
    surface: "#0d1b35",
    surfaceRaised: "#142544",
    surfaceLight: "#1c3157",
    surfaceHover: "#253e6b",
    primary: "#ffc800",
    secondary: "#ffffff",
    onPrimary: "#060e1f",
    keyAttr: "#ffc800",
    prefAttr: "#38bdf8",
  },
  {
    slug: "frankenstein-fenerbahce",
    name: "Frankenstein — Fenerbahçe",
    subtitle: "Belirgin Lacivert, Beyaz & Elektrik Sarı + Stadyum",
    category: "signature",
    bgDark: "#030714",
    bg: "#050c21",
    surfaceDark: "#091433",
    surface: "#0d1d4a",
    surfaceRaised: "#142a66",
    surfaceLight: "#1c3885",
    surfaceHover: "#2548a8",
    primary: "#ffd400",
    secondary: "#ffffff",
    onPrimary: "#050c21",
    keyAttr: "#ffd400",
    prefAttr: "#ffffff",
  },
  {
    slug: "fenerbahce-kadikoy",
    name: "Fenerbahçe 120. Yıl",
    subtitle: "1907-2027 • 120. Yıl Stadyum & Sarı Lacivert",
    category: "club",
    bgDark: "#040814",
    bg: "#060c1f",
    surfaceDark: "#0a132e",
    surface: "#0f1c42",
    surfaceRaised: "#162859",
    surfaceLight: "#1f3673",
    surfaceHover: "#29458f",
    primary: "#ffd100",
    secondary: "#3b82f6",
    onPrimary: "#060c1f",
    keyAttr: "#ffd100",
    prefAttr: "#38bdf8",
  },
  {
    slug: "galatasaray-aslan",
    name: "Galatasaray",
    subtitle: "Parçalı Kırmızı & Altın Sarı + Aslan Stadyum",
    category: "club",
    bgDark: "#100406",
    bg: "#17070a",
    surfaceDark: "#210b10",
    surface: "#2b1017",
    surfaceRaised: "#38161f",
    surfaceLight: "#471e29",
    surfaceHover: "#592634",
    primary: "#fdb912",
    secondary: "#dc2626",
    onPrimary: "#17070a",
    keyAttr: "#fdb912",
    prefAttr: "#fb7185",
  },
  {
    slug: "besiktas-kartal",
    name: "Beşiktaş Kara Kartal",
    subtitle: "Siyah Beyaz & Kızıl Detay + Kartal Stadyum",
    category: "club",
    bgDark: "#060709",
    bg: "#0a0c10",
    surfaceDark: "#11141a",
    surface: "#171b22",
    surfaceRaised: "#1f242e",
    surfaceLight: "#29303d",
    surfaceHover: "#353d4d",
    primary: "#f4f4f5",
    secondary: "#e11d48",
    onPrimary: "#0a0c10",
    keyAttr: "#f4f4f5",
    prefAttr: "#fb7185",
  },
  {
    slug: "gtavi-vice-sunset",
    name: "GTA VI Vice Sunset",
    subtitle: "Neon Magenta & Sunset Gold",
    category: "special",
    bgDark: "#050314",
    bg: "#07041a",
    surfaceDark: "#0c0721",
    surface: "#120c2d",
    surfaceRaised: "#1b1340",
    surfaceLight: "#261c54",
    surfaceHover: "#33266e",
    primary: "#ff4fa8",
    secondary: "#ffd13b",
    onPrimary: "#07041a",
    keyAttr: "#ffd13b",
    prefAttr: "#2ee6e6",
  },
  {
    slug: "liverpool-anfield",
    name: "Liverpool Anfield",
    subtitle: "Anfield Crimson & Teal Glow",
    category: "club",
    bgDark: "#100507",
    bg: "#17070b",
    surfaceDark: "#210b11",
    surface: "#2b0f17",
    surfaceRaised: "#38151f",
    surfaceLight: "#471c28",
    surfaceHover: "#592433",
    primary: "#f43f5e",
    secondary: "#00c2b2",
    onPrimary: "#ffffff",
    keyAttr: "#00d4c2",
    prefAttr: "#fda4af",
  },
];

const MOCK_COMPETITIONS = [
  { id: "130286", name: "Turkish Super Lig", accent: "#e30a17", hasCustomImage: false },
  { id: "11", name: "Premier League", accent: "#3d195b", hasCustomImage: false },
  { id: "67", name: "LaLiga", accent: "#ff4b44", hasCustomImage: false },
  { id: "32", name: "Serie A", accent: "#024494", hasCustomImage: false },
  { id: "22", name: "Bundesliga", accent: "#d20515", hasCustomImage: false },
  { id: "16", name: "Ligue 1", accent: "#091c3e", hasCustomImage: false },
  { id: "1301426", name: "FA Cup", accent: "#b91c1c", hasCustomImage: false },
  { id: "40", name: "MLS", accent: "#1d4ed8", hasCustomImage: false },
];

function wait(ms: number) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

export function mockApi(): Api {
  const params = new URLSearchParams(window.location.search);
  let state: HomeState = (params.get("state") as HomeState) || "notInstalled";
  const mac = params.get("platform") === "mac";
  let activeVariant = "hollyman-crown-gold";
  let fixtureArtEnabled = true;
  let skinInstalled = state === "upToDate" || state === "updateAvailable" || state === "repair";

  let progressListener: ((p: Progress) => void) | null = null;
  let logListener: ((line: string) => void) | null = null;

  const userDir = mac
    ? "/Users/hollyman/Library/Application Support/Sports Interactive/Football Manager 27"
    : "C:\\Users\\Hollyman\\Documents\\Sports Interactive\\Football Manager 27";
  const gameRoot = mac
    ? "/Users/hollyman/Library/Application Support/Steam/steamapps/common/Football Manager 27/fm.app"
    : "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Football Manager 27";

  let trophyFolders: TrophyFolder[] = [
    {
      path: `${userDir}${mac ? "/" : "\\"}graphics${mac ? "/" : "\\"}trophy`,
      state: "missing",
      trophies: 0,
      pending: 0,
      unmatched: 0,
      canUndo: false,
      isDefault: true,
      inGraphics: true,
      badName: false,
    },
  ];

  const makeSnapshot = (): Snapshot => ({
    appVersion: "1.0.0",
    platform: mac ? "mac" : "win",
    home: state,
    game:
      state === "needsFolders"
        ? null
        : {
            root: gameRoot,
            bundleDir: `${gameRoot}/fm_Data/StreamingAssets/aa/StandaloneWindows64`,
            store: "steam",
            protected: false,
            steamAppId: "4530370",
            version: "27.2.0",
          },
    gameCandidates: [],
    userDir: state === "needsFolders" ? null : userDir,
    userCandidates: [userDir],
    gameRunning: params.get("running") === "1",
    installedVersion: skinInstalled ? "1.0.0" : null,
    latestVersion: "1.0.0",
    releaseDate: "2026-12-11",
    notesUrl: `${BRAND.repoUrl}/releases/tag/v1.0.0`,
    gameBuilds: ["27.2.0"],
    gameVersion: "27.2.0",
    compatibility: "supported",
    minApp: "1.0.0",
    manifestError: null,
    manifestStale: false,
    downloadBytes: 2_450_000,
    bundles: [],
    skin: skinInstalled ? "current" : "notInstalled",
    blocked: [],
    missing: [],
    changelog: [
      {
        version: "1.0.0",
        date: "2026-12-11",
        sections: [
          {
            title: "Added",
            items: [
              "Pure-skin Windows & macOS architecture (zero game bundle overrides, update-safe).",
              "16 curated colour & club themes including Hollyman Crown Gold, Super Lig clubs, Premier League clubs and GTA VI editions.",
              "Built-in Trophy Pack manager with automatic config.xml generation and full undo.",
              "25-league Fixture Art stylesheet including Turkish Super Lig (130286).",
            ],
          },
        ],
      },
    ],
    backup: { path: `${userDir}/backups`, bytes: 0, files: 0 },
    logDir: `${userDir}/logs`,
    recovered: false,
    activeVariant,
  });

  let activePitch = "pitch-1";

  const makeVariants = (): VariantStatus => ({
    active: activeVariant,
    activePitch,
    skinInstalled,
    variants: MOCK_VARIANTS,
  });

  const makeFixtureArt = (): FixtureArtStatus => ({
    enabled: fixtureArtEnabled,
    skinInstalled,
    folder: `${userDir}${mac ? "/" : "\\"}skins${mac ? "/" : "\\"}${BRAND.skinFolder}${mac ? "/" : "\\"}assets${mac ? "/" : "\\"}competitions`,
    customImages: 0,
    competitions: MOCK_COMPETITIONS,
  });

  const runFakeInstall = async () => {
    logListener?.(`Installing ${BRAND.skinName} 1.0.0...`);
    progressListener?.({ step: "staging", label: "Preparing skin", detail: "hollyman-27", percent: 45, cancellable: true });
    await wait(350);
    progressListener?.({ step: "swapping", label: "Installing", detail: "hollyman-27", percent: 85, cancellable: false });
    await wait(250);
    progressListener?.({ step: "finishing", label: "Finishing up", detail: "", percent: 100, cancellable: false });
    skinInstalled = true;
    state = "upToDate";
    return { version: "1.0.0", replaced: [], skipped: [], skinReplaced: true, skinDevCopy: false };
  };

  return {
    snapshot: async () => makeSnapshot(),
    install: runFakeInstall,
    installBundled: runFakeInstall,
    cancel: async () => {},
    restoreBundles: async () => ({ restored: [], leftAlone: [], missingBackup: [], skinFilesRemoved: 0, skinLeftAlone: false }),
    uninstall: async () => {
      skinInstalled = false;
      state = "notInstalled";
      return { restored: [], leftAlone: [], missingBackup: [], skinFilesRemoved: 24, skinLeftAlone: false };
    },
    setGameDir: async () => {
      if (state === "needsFolders") state = "notInstalled";
    },
    setUserDir: async () => {
      if (state === "needsFolders") state = "notInstalled";
    },
    listVariants: async () => makeVariants(),
    applyVariant: async (slug) => {
      activeVariant = slug;
      return makeVariants();
    },
    applyPitch: async (pitch) => {
      activePitch = pitch;
      return makeVariants();
    },
    fixtureArtStatus: async () => makeFixtureArt(),
    setFixtureArt: async (enabled) => {
      fixtureArtEnabled = enabled;
      return makeFixtureArt();
    },
    pickFolder: async () => userDir,
    pickFile: async () => `${userDir}/trophies.zip`,
    openFolder: async () => {},
    trophies: async (): Promise<TrophyStatus> => ({ defaultDir: trophyFolders[0].path, folders: trophyFolders }),
    inspectTrophies: async (path) => ({
      path,
      state: "needsSetup",
      trophies: 120,
      pending: 120,
      unmatched: 0,
      canUndo: false,
      isDefault: false,
      inGraphics: true,
      badName: false,
    }),
    installTrophies: async () => {
      trophyFolders = [{ ...trophyFolders[0], state: "ready", trophies: 320, pending: 0, canUndo: true }];
      return { path: trophyFolders[0].path, copied: 320, trophies: 320, renamed: 320, unmatched: 0 };
    },
    setupTrophies: async (path) => {
      trophyFolders = trophyFolders.map((f) => (f.path === path ? { ...f, state: "ready", pending: 0, canUndo: true } : f));
      return { path, copied: 0, trophies: 320, renamed: 320, unmatched: 0 };
    },
    undoTrophies: async (path) => {
      trophyFolders = trophyFolders.map((f) => (f.path === path ? { ...f, state: "needsSetup", pending: f.trophies, canUndo: false } : f));
      return { path, renamed: 320, configs: 1 };
    },
    openTrophyFolder: async () => {},
    mediaPackStatus: async (kind: MediaKind): Promise<MediaPackStatus> => ({
      kind,
      defaultDir: `${userDir}${mac ? "/" : "\\"}graphics${mac ? "/" : "\\"}hollyman-${kind === "stadium" ? "stadiums" : "cities"}`,
      state: "missing",
      linked: 0,
      skippedCollisions: 0,
      detectedInGraphics: 0,
      canUndo: false,
    }),
    installMediaPack: async (kind: MediaKind) => ({
      kind,
      path: `${userDir}${mac ? "/" : "\\"}graphics${mac ? "/" : "\\"}hollyman-${kind === "stadium" ? "stadiums" : "cities"}`,
      linked: 1200,
      copied: 1200,
      skippedCollisions: 4,
      skippedCloud: 0,
    }),
    scanMediaPack: async (kind: MediaKind) => ({
      kind,
      path: `${userDir}${mac ? "/" : "\\"}graphics${mac ? "/" : "\\"}hollyman-${kind === "stadium" ? "stadiums" : "cities"}`,
      linked: 1200,
      copied: 0,
      skippedCollisions: 4,
      skippedCloud: 0,
    }),
    undoMediaPack: async (kind: MediaKind) => ({
      kind,
      path: `${userDir}${mac ? "/" : "\\"}graphics${mac ? "/" : "\\"}hollyman-${kind === "stadium" ? "stadiums" : "cities"}`,
      removedFiles: 1201,
    }),
    openMediaPackFolder: async () => {},
    openLink: async (url) => {
      window.open(url, "_blank", "noopener,noreferrer");
    },
    relaunchElevated: async () => {},
    verifyGameFiles: async () => {},
    checkAppUpdate: async () => null,
    onProgress: async (h) => {
      progressListener = h;
      return () => {
        progressListener = null;
      };
    },
    onLog: async (h) => {
      logListener = h;
      return () => {
        logListener = null;
      };
    },
    minimise: async () => {},
    toggleMaximise: async () => {},
    onMaximised: async () => () => {},
    close: async () => {},
  };
}
