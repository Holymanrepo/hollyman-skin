import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { ProgressOverlay } from "./components/ProgressOverlay";
import { TitleBar, type Tab } from "./components/TitleBar";
import { Button, Dialog, FileList, Notice } from "./components/ui";
import { api, toEngineError, type Api } from "./lib/api";
import { useI18n } from "./i18n";
import { BRAND } from "./lib/brand";
import type {
  AppUpdate,
  EngineError,
  FixtureArtStatus,
  FolderKind,
  MediaKind,
  MediaPackReport,
  MediaPackStatus,
  Progress,
  RestoreReport,
  Snapshot,
  ThemeVariant,
  TrophyFolder,
  TrophyReport,
  TrophyStatus,
  VariantStatus,
} from "./lib/types";
import { Changelog } from "./screens/Changelog";
import { Extras } from "./screens/Extras";
import { FirstRun } from "./screens/FirstRun";
import { Home } from "./screens/Home";
import { Settings } from "./screens/Settings";
import { Themes } from "./screens/Themes";

type TaskKind = "install" | "restore" | "uninstall" | "appUpdate" | "trophies" | "trophyUndo";

interface Task {
  kind: TaskKind;
  progress: Progress | null;
  log: string[];
  cancelling: boolean;
}

interface Prompt {
  title: string;
  body: ReactNode;
  confirm?: { label: string; danger?: boolean; run: () => void };
}

export function App() {
  const { t, engine } = useI18n();
  const d = t.dialogs;
  // Engine progress arrives through a listener set up once, so it reads the current language from here.
  const steps = useRef(t.progress.steps);
  steps.current = t.progress.steps;
  const [tab, setTab] = useState<Tab>("home");
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<EngineError | null>(null);
  const [task, setTask] = useState<Task | null>(null);
  const [prompt, setPrompt] = useState<Prompt | null>(null);
  const [appUpdate, setAppUpdate] = useState<AppUpdate | null>(null);
  const [checkingAppUpdate, setCheckingAppUpdate] = useState(false);
  const [appUpdateNote, setAppUpdateNote] = useState<"latest" | "failed" | null>(null);
  const [maximised, setMaximised] = useState(false);
  const [trophies, setTrophies] = useState<TrophyStatus | null>(null);
  const [stadiums, setStadiums] = useState<MediaPackStatus | null>(null);
  const [cities, setCities] = useState<MediaPackStatus | null>(null);
  const [variants, setVariants] = useState<VariantStatus | null>(null);
  const [applyingVariant, setApplyingVariant] = useState<string | null>(null);
  const [applyingPitch, setApplyingPitch] = useState<string | null>(null);
  const [fixtureArt, setFixtureArt] = useState<FixtureArtStatus | null>(null);
  const [togglingFixtureArt, setTogglingFixtureArt] = useState(false);
  const requests = useRef(0);

  const syncUiTheme = useCallback((variant: ThemeVariant | undefined) => {
    if (!variant) return;
    const root = document.documentElement.style;
    root.setProperty("--hollyman-background-dark", variant.bgDark);
    root.setProperty("--hollyman-background", variant.bg);
    root.setProperty("--hollyman-surface-dark", variant.surfaceDark);
    root.setProperty("--hollyman-surface", variant.surface);
    root.setProperty("--hollyman-surface-raised", variant.surfaceRaised);
    root.setProperty("--hollyman-surface-light", variant.surfaceLight);
    root.setProperty("--hollyman-surface-hover", variant.surfaceHover);
    root.setProperty("--hollyman-primary", variant.primary);
    root.setProperty("--hollyman-secondary", variant.secondary);
    root.setProperty("--hollyman-on-primary", variant.onPrimary);
  }, []);

  const refresh = useCallback(async (fetchManifest: boolean) => {
    const request = ++requests.current;
    setLoading(true);
    try {
      const next = await (await api()).snapshot(fetchManifest);
      if (request === requests.current) setSnapshot(next);
    } catch (failure) {
      if (request === requests.current) setError(toEngineError(failure));
    } finally {
      if (request === requests.current) setLoading(false);
    }
  }, []);

  const checkAppUpdate = useCallback(async (announce: boolean) => {
    setCheckingAppUpdate(true);
    try {
      const update = await (await api()).checkAppUpdate();
      setAppUpdate(update);
      if (announce) setAppUpdateNote(update ? null : "latest");
    } catch {
      // A failed check is not worth interrupting anyone for at launch.
      if (announce) setAppUpdateNote("failed");
    } finally {
      setCheckingAppUpdate(false);
    }
  }, []);

  const refreshTrophies = useCallback(async () => {
    try {
      const client = await api();
      const [trophyData, stadiumData, cityData, fixtureData] = await Promise.all([
        client.trophies(),
        client.mediaPackStatus("stadium"),
        client.mediaPackStatus("city"),
        client.fixtureArtStatus(),
      ]);
      setTrophies(trophyData);
      setStadiums(stadiumData);
      setCities(cityData);
      setFixtureArt(fixtureData);
    } catch {
      // Extras actions report their own errors.
    }
  }, []);

  const refreshVariants = useCallback(async () => {
    try {
      const data = await (await api()).listVariants();
      setVariants(data);
      const current = data.variants.find((v) => v.slug === data.active);
      syncUiTheme(current);
    } catch {
      // Non-fatal
    }
  }, [syncUiTheme]);

  // Load variants on launch & whenever user dir or Themes tab opens.
  const userDir = snapshot?.userDir;
  useEffect(() => {
    void refreshVariants();
  }, [userDir, refreshVariants]);

  useEffect(() => {
    if (tab === "extras") void refreshTrophies();
    if (tab === "themes") void refreshVariants();
  }, [tab, userDir, refreshTrophies, refreshVariants]);

  // On launch: read the manifest and check for an app update. Neither installs anything.
  useEffect(() => {
    void refresh(true);
    void checkAppUpdate(false);
  }, [refresh, checkAppUpdate]);

  // Engine progress and log lines feed the overlay. The title bar follows the window state.
  useEffect(() => {
    let stop: Array<() => void> = [];
    let cancelled = false;
    void (async () => {
      const client = await api();
      const off = await Promise.all([
        client.onProgress((progress) =>
          setTask((current) =>
            current ? { ...current, progress: { ...progress, label: steps.current[progress.step] ?? progress.label } } : current,
          ),
        ),
        client.onLog((line) => setTask((current) => (current ? { ...current, log: [...current.log.slice(-400), line] } : current))),
        client.onMaximised(setMaximised),
      ]);
      if (cancelled) off.forEach((unlisten) => unlisten());
      else stop = off;
    })();
    return () => {
      cancelled = true;
      stop.forEach((unlisten) => unlisten());
    };
  }, []);

  const begin = (kind: TaskKind) => {
    setError(null);
    setPrompt(null);
    setTask({ kind, progress: null, log: [], cancelling: false });
  };

  const finish = async () => {
    setTask(null);
    await refresh(false);
  };

  const runInstall = async (force: boolean) => {
    begin("install");
    try {
      const report = await (await api()).install(force);
      await finish();
      setPrompt({
        title: d.installed.title(report.version),
        body: (
          <>
            <p>
              {report.replaced.length > 0 ? d.installed.replaced(report.replaced.length) : d.installed.noneReplaced}
              {report.skinReplaced ? d.installed.skinUpdated : d.installed.end}
            </p>
            <p>{d.installed.next}</p>
            {report.skinDevCopy && <p>{d.installed.devCopy}</p>}
          </>
        ),
      });
    } catch (failure) {
      const engineError = toEngineError(failure);
      await finish();
      // Cancelling is the user's own choice, so it is not shown as a failure.
      if (engineError.code !== "cancelled") setError(engineError);
      setTab("home");
    }
  };

  const runInstallBundled = async () => {
    begin("install");
    try {
      const report = await (await api()).installBundled();
      await finish();
      await refreshVariants();
      setPrompt({
        title: d.installed.title(report.version),
        body: (
          <>
            <p>
              {d.installed.noneReplaced}
              {report.skinReplaced ? d.installed.skinUpdated : d.installed.end}
            </p>
            <p>{d.installed.next}</p>
          </>
        ),
      });
    } catch (failure) {
      const engineError = toEngineError(failure);
      await finish();
      if (engineError.code !== "cancelled") setError(engineError);
      setTab("home");
    }
  };

  const applyThemeVariant = async (variant: ThemeVariant) => {
    setApplyingVariant(variant.slug);
    syncUiTheme(variant);
    try {
      const updated = await (await api()).applyVariant(variant.slug);
      setVariants(updated);
      await refresh(false);
    } catch (failure) {
      setError(toEngineError(failure));
    } finally {
      setApplyingVariant(null);
    }
  };

  const applyTacticsPitch = async (pitch: string) => {
    setApplyingPitch(pitch);
    try {
      const updated = await (await api()).applyPitch(pitch);
      setVariants(updated);
    } catch (failure) {
      setError(toEngineError(failure));
    } finally {
      setApplyingPitch(null);
    }
  };

  const toggleFixtureArt = async (enabled: boolean) => {
    setTogglingFixtureArt(true);
    try {
      const updated = await (await api()).setFixtureArt(enabled);
      setFixtureArt(updated);
    } catch (failure) {
      setError(toEngineError(failure));
    } finally {
      setTogglingFixtureArt(false);
    }
  };

  const describeRestore = (report: RestoreReport, uninstalled: boolean): Prompt => ({
    title: uninstalled ? d.restored.titleUninstalled : d.restored.titleRestored,
    body: (
      <>
        <p>
          {report.restored.length > 0 ? d.restored.restored(report.restored.length) : d.restored.noneRestored}
          {uninstalled && report.skinFilesRemoved > 0 && ` ${d.restored.skinFilesRemoved(report.skinFilesRemoved)}`}
        </p>
        {report.leftAlone.length > 0 && <p>{d.restored.leftAlone(report.leftAlone.length)}</p>}
        {report.missingBackup.length > 0 && (
          <>
            <p>{d.restored.missingBackup}</p>
            <FileList names={report.missingBackup} />
          </>
        )}
        {uninstalled && report.skinLeftAlone && <p>{d.restored.skinLeftAlone}</p>}
        {uninstalled && <p>{d.restored.switchSkin}</p>}
      </>
    ),
  });

  const runRemove = async (kind: "restore" | "uninstall") => {
    begin(kind);
    try {
      const client = await api();
      const report = kind === "restore" ? await client.restoreBundles() : await client.uninstall();
      await finish();
      setPrompt(describeRestore(report, kind === "uninstall"));
    } catch (failure) {
      await finish();
      setError(toEngineError(failure));
      setTab("home");
    }
  };

  const runAppUpdate = async () => {
    if (!appUpdate) return;
    begin("appUpdate");
    try {
      await appUpdate.install((percent) =>
        setTask((current) =>
          current
            ? {
                ...current,
                progress: {
                  step: "downloading",
                  label: percent === 100 ? t.progress.restarting : t.progress.downloadingApp,
                  detail: `${BRAND.appName} ${appUpdate.version}`,
                  percent: percent ?? 0,
                  cancellable: false,
                },
              }
            : current,
        ),
      );
    } catch (failure) {
      setTask(null);
      setError({
        code: "other",
        message: d.appUpdateFailed(toEngineError(failure).message),
        names: [],
      });
      setTab("home");
    }
  };

  const askInstallAnyway = () => {
    if (!snapshot) return;
    setPrompt({
      title: d.installAnyway.title,
      body: (
        <>
          <p>{d.installAnyway.body(snapshot.latestVersion ?? "")}</p>
          <FileList names={snapshot.blocked} />
          <p>{d.installAnyway.risk}</p>
          <p>{d.installAnyway.safer}</p>
        </>
      ),
      confirm: { label: d.installAnyway.confirm, danger: true, run: () => void runInstall(true) },
    });
  };

  const askRestore = () =>
    setPrompt({
      title: d.restore.title,
      body: <p>{d.restore.body}</p>,
      confirm: { label: d.restore.confirm, run: () => void runRemove("restore") },
    });

  const askUninstall = () =>
    setPrompt({
      title: d.uninstall.title,
      body: (
        <>
          <p>{d.uninstall.body}</p>
          <p>{d.uninstall.switchFirst}</p>
        </>
      ),
      confirm: { label: d.uninstall.confirm, danger: true, run: () => void runRemove("uninstall") },
    });

  const runVerify = async () => {
    setPrompt(null);
    try {
      await (await api()).verifyGameFiles();
      setPrompt({
        title: d.verifying.title,
        body: (
          <>
            <p>{d.verifying.body}</p>
            <p>{d.verifying.next}</p>
          </>
        ),
      });
    } catch (failure) {
      setPrompt({ title: d.steamFailed, body: <p className="selectable">{engine(toEngineError(failure).message)}</p> });
    }
  };

  const askVerify = () => {
    const hasCtrlBundles = snapshot?.bundles.some((b) => b.status.kind === "installed" || b.status.kind === "olderCtrl") ?? false;
    setPrompt({
      title: d.verify.title,
      body: (
        <>
          <p>{d.verify.body}</p>
          <p>
            {hasCtrlBundles ? d.verify.withCtrl : d.verify.withoutCtrl} {d.verify.untouched}
          </p>
        </>
      ),
      confirm: { label: d.verify.confirm, run: () => void runVerify() },
    });
  };

  const chooseFolder = async (kind: "game" | "user", path?: string) => {
    try {
      const client = await api();
      const picked =
        path ??
        (await client.pickFolder(
          kind === "game" ? t.pickers.gameFolder : t.pickers.userFolder,
          kind === "game" ? snapshot?.game?.root : snapshot?.userDir,
        ));
      if (!picked) return;
      setError(null);
      if (kind === "game") await client.setGameDir(picked);
      else await client.setUserDir(picked);
      await refresh(false);
    } catch (failure) {
      setPrompt({ title: d.badFolder, body: <p className="selectable">{engine(toEngineError(failure).message)}</p> });
    }
  };

  const openFolder = async (which: FolderKind) => {
    try {
      await (await api()).openFolder(which);
    } catch (failure) {
      setPrompt({ title: d.openFailed, body: <p>{engine(toEngineError(failure).message)}</p> });
    }
  };

  /** Runs one trophy operation behind the progress overlay, then says how it went. */
  const runTrophies = async (kind: "trophies" | "trophyUndo", work: (client: Api) => Promise<Prompt>) => {
    begin(kind);
    try {
      const done = await work(await api());
      setTask(null);
      await refreshTrophies();
      setPrompt(done);
    } catch (failure) {
      const engineError = toEngineError(failure);
      setTask(null);
      await refreshTrophies();
      // Cancelling is the user's own choice, so it is not shown as a failure.
      if (engineError.code !== "cancelled") {
        setPrompt({
          title: kind === "trophies" ? d.trophiesFailed : d.undoFailed,
          body: <p className="selectable">{engine(engineError.message)}</p>,
        });
      }
    }
  };

  const describeTrophies = (report: TrophyReport): Prompt => ({
    title: d.trophiesDone.title(report.trophies),
    body: (
      <>
        <p>{report.renamed > 0 ? d.trophiesDone.renamed(report.renamed) : d.trophiesDone.alreadyNamed}</p>
        {report.unmatched > 0 && <p>{d.trophiesDone.unmatched(report.unmatched)}</p>}
        <FileList names={[report.path]} />
        <p>{d.trophiesDone.reload}</p>
      </>
    ),
  });

  const askInstallTrophies = (source: string, found?: TrophyFolder) =>
    setPrompt({
      title: d.installPack.title,
      body: (
        <>
          <FileList names={[source]} />
          <p>{found ? d.installPack.found(found.trophies) : d.installPack.body}</p>
          <p>{d.installPack.kept}</p>
        </>
      ),
      confirm: {
        label: d.installPack.confirm,
        run: () => void runTrophies("trophies", async (client) => describeTrophies(await client.installTrophies(source))),
      },
    });

  const askSetUpTrophies = (folder: TrophyFolder) =>
    setPrompt({
      title: d.setUp.title,
      body: (
        <>
          <FileList names={[folder.path]} />
          <p>
            {d.setUp.found(folder.trophies)} {folder.pending > 0 ? d.setUp.rename(folder.pending) : d.setUp.rewrite}
          </p>
          <p>{d.setUp.undoable}</p>
          {folder.badName && (
            <Notice tone="warning" title={t.extras.badNameTitle}>
              {d.setUp.badNameBody}
            </Notice>
          )}
        </>
      ),
      confirm: {
        label: d.setUp.confirm,
        run: () => void runTrophies("trophies", async (client) => describeTrophies(await client.setupTrophies(folder.path))),
      },
    });

  const askUndoTrophies = (folder: TrophyFolder) =>
    setPrompt({
      title: d.undo.title,
      body: (
        <>
          <FileList names={[folder.path]} />
          <p>{d.undo.body}</p>
        </>
      ),
      confirm: {
        label: d.undo.confirm,
        run: () =>
          void runTrophies("trophyUndo", async (client) => {
            const report = await client.undoTrophies(folder.path);
            return {
              title: d.undo.doneTitle,
              body: (
                <p>
                  {d.undo.renamed(report.renamed)}
                  {report.configs > 0 ? d.undo.configRestored : d.undo.end}
                </p>
              ),
            };
          }),
      },
    });

  const chooseTrophyPack = async () => {
    try {
      const picked = await (await api()).pickFile(t.pickers.trophyPack, ["zip"]);
      if (picked) askInstallTrophies(picked);
    } catch (failure) {
      setPrompt({ title: d.badFile, body: <p className="selectable">{engine(toEngineError(failure).message)}</p> });
    }
  };

  // A folder inside graphics is set up where it is. Any other folder is a pack to copy in.
  const chooseTrophyFolder = async () => {
    try {
      const client = await api();
      const picked = await client.pickFolder(t.pickers.trophyFolder, trophies?.defaultDir ?? snapshot?.userDir);
      if (!picked) return;
      const folder = await client.inspectTrophies(picked);
      if (folder.trophies === 0) {
        setPrompt({
          title: d.noTrophies.title,
          body: (
            <>
              <FileList names={[picked]} />
              <p>{d.noTrophies.body}</p>
            </>
          ),
        });
      } else if (!folder.inGraphics) {
        askInstallTrophies(picked, folder);
      } else if (folder.state === "ready") {
        await refreshTrophies();
        setPrompt({
          title: d.alreadySetUp.title,
          body: (
            <>
              <p>{d.alreadySetUp.body(folder.trophies)}</p>
              {folder.badName && (
                <Notice tone="warning" title={t.extras.badNameTitle}>
                  {d.alreadySetUp.badNameBody}
                </Notice>
              )}
            </>
          ),
        });
      } else {
        askSetUpTrophies(folder);
      }
    } catch (failure) {
      setPrompt({ title: d.badFolder, body: <p className="selectable">{engine(toEngineError(failure).message)}</p> });
    }
  };

  const openTrophyFolder = async (path: string) => {
    try {
      await (await api()).openTrophyFolder(path);
    } catch (failure) {
      setPrompt({ title: d.openFailed, body: <p>{engine(toEngineError(failure).message)}</p> });
    }
  };

  const describeMediaPack = (report: MediaPackReport): Prompt => {
    const copy = report.kind === "stadium" ? t.mediaPacks.stadium : t.mediaPacks.city;
    return {
      title: copy.doneTitle(report.linked),
      body: (
        <>
          <FileList names={[report.path]} />
          {report.skippedCollisions > 0 && <p>{t.mediaPacks.protectedNote(report.skippedCollisions)}</p>}
          {report.skippedCloud > 0 && <p>{t.mediaPacks.cloudNote(report.skippedCloud)}</p>}
          <p>{t.mediaPacks.reloadNote}</p>
        </>
      ),
    };
  };

  const chooseMediaPackZip = async (kind: MediaKind) => {
    const copy = kind === "stadium" ? t.mediaPacks.stadium : t.mediaPacks.city;
    try {
      const picked = await (await api()).pickFile(copy.pickerZip, ["zip"]);
      if (!picked) return;
      void runTrophies("trophies", async (client) => describeMediaPack(await client.installMediaPack(kind, picked)));
    } catch (failure) {
      setPrompt({ title: d.badFile, body: <p className="selectable">{engine(toEngineError(failure).message)}</p> });
    }
  };

  const chooseMediaPackFolder = async (kind: MediaKind) => {
    const copy = kind === "stadium" ? t.mediaPacks.stadium : t.mediaPacks.city;
    try {
      const picked = await (await api()).pickFolder(copy.pickerFolder, snapshot?.userDir);
      if (!picked) return;
      void runTrophies("trophies", async (client) => describeMediaPack(await client.installMediaPack(kind, picked)));
    } catch (failure) {
      setPrompt({ title: d.badFolder, body: <p className="selectable">{engine(toEngineError(failure).message)}</p> });
    }
  };

  const scanMediaPack = (kind: MediaKind) => {
    void runTrophies("trophies", async (client) => describeMediaPack(await client.scanMediaPack(kind)));
  };

  const askUndoMediaPack = (kind: MediaKind) => {
    const copy = kind === "stadium" ? t.mediaPacks.stadium : t.mediaPacks.city;
    setPrompt({
      title: copy.undoTitle,
      body: <p>{copy.undoBody}</p>,
      confirm: {
        label: t.extras.undo,
        run: () =>
          void runTrophies("trophyUndo", async (client) => {
            const report = await client.undoMediaPack(kind);
            return {
              title: copy.undoDoneTitle,
              body: <p>{t.mediaPacks.undoDoneBody(report.removedFiles)}</p>,
            };
          }),
      },
    });
  };

  const openMediaFolder = async (kind: MediaKind) => {
    try {
      await (await api()).openMediaPackFolder(kind);
    } catch (failure) {
      setPrompt({ title: d.openFailed, body: <p>{engine(toEngineError(failure).message)}</p> });
    }
  };

  const openLink = (url: string) => void api().then((client) => client.openLink(url).catch(() => {}));

  const cancelTask = async () => {
    setTask((current) => (current ? { ...current, cancelling: true } : current));
    await (await api()).cancel();
  };

  const firstRun = snapshot?.home === "needsFolders";
  const mac = snapshot ? snapshot.platform === "mac" : /Mac/i.test(navigator.userAgent);

  return (
    <div className="relative flex h-full flex-col overflow-hidden bg-bg">
      <TitleBar
        tab={tab}
        onTab={setTab}
        mac={mac}
        tabsDisabled={task !== null}
        maximised={maximised}
        onMinimise={() => void api().then((client) => client.minimise())}
        onToggleMaximise={() => void api().then((client) => client.toggleMaximise())}
        onClose={() => void api().then((client) => client.close())}
        appUpdate={appUpdate?.version ?? null}
        onAppUpdate={() => void runAppUpdate()}
      />

      <main className="relative flex min-h-0 flex-1 flex-col">
        {tab === "home" &&
          (firstRun && snapshot ? (
            <FirstRun
              snapshot={snapshot}
              error={error}
              onPickGame={(path) => void chooseFolder("game", path)}
              onBrowseGame={() => void chooseFolder("game")}
              onBrowseUser={() => void chooseFolder("user")}
            />
          ) : (
            <Home
              snapshot={snapshot}
              loading={loading}
              error={error}
              appUpdate={appUpdate}
              onInstall={() => void runInstall(false)}
              onInstallBundled={() => void runInstallBundled()}
              onInstallAnyway={askInstallAnyway}
              onRefresh={() => {
                setError(null);
                void refresh(true);
              }}
              onThemes={() => setTab("themes")}
              onChangelog={() => setTab("changelog")}
              onAppUpdate={() => void runAppUpdate()}
              onRelaunchElevated={() => void api().then((client) => client.relaunchElevated())}
              onOpenLink={openLink}
              onVerify={askVerify}
              onDismissError={() => setError(null)}
              engine={engine}
            />
          ))}
        {tab === "themes" && (
          <Themes
            status={variants}
            applying={applyingVariant}
            applyingPitch={applyingPitch}
            onApply={(variant) => void applyThemeVariant(variant)}
            onApplyPitch={(pitch) => void applyTacticsPitch(pitch)}
            onInstallSkin={() => {
              setTab("home");
              void (snapshot?.home === "noManifest" ? runInstallBundled() : runInstall(false));
            }}
          />
        )}
        {tab === "changelog" && <Changelog snapshot={snapshot} onOpenLink={openLink} />}
        {tab === "extras" && (
          <Extras
            snapshot={snapshot}
            trophies={trophies}
            stadiums={stadiums}
            cities={cities}
            fixtureArt={fixtureArt}
            togglingFixtureArt={togglingFixtureArt}
            onOpenLink={openLink}
            onInstallTrophies={() => void chooseTrophyPack()}
            onChooseTrophyFolder={() => void chooseTrophyFolder()}
            onSetUpTrophies={askSetUpTrophies}
            onUndoTrophies={askUndoTrophies}
            onOpenTrophyFolder={(path) => void openTrophyFolder(path)}
            onInstallMediaPack={(kind) => void chooseMediaPackZip(kind)}
            onChooseMediaFolder={(kind) => void chooseMediaPackFolder(kind)}
            onScanMediaPack={scanMediaPack}
            onUndoMediaPack={askUndoMediaPack}
            onOpenMediaFolder={(kind) => void openMediaFolder(kind)}
            onToggleFixtureArt={(enabled) => void toggleFixtureArt(enabled)}
            onOpenCompetitionsFolder={() => void openFolder("competitions")}
          />
        )}
        {tab === "settings" && (
          <Settings
            snapshot={snapshot}
            appUpdate={appUpdate}
            checkingAppUpdate={checkingAppUpdate}
            appUpdateNote={appUpdateNote}
            onChangeGame={() => void chooseFolder("game")}
            onChangeUser={() => void chooseFolder("user")}
            onOpenFolder={(which) => void openFolder(which)}
            onRestore={askRestore}
            onVerify={askVerify}
            onUninstall={askUninstall}
            onCheckAppUpdate={() => void checkAppUpdate(true)}
            onAppUpdate={() => void runAppUpdate()}
          />
        )}

        {task && (
          <ProgressOverlay
            title={t.tasks[task.kind]}
            progress={task.progress}
            log={task.log}
            cancelling={task.cancelling}
            onCancel={() => void cancelTask()}
          />
        )}
      </main>

      {prompt && !task && (
        <Dialog
          title={prompt.title}
          onClose={() => setPrompt(null)}
          actions={
            prompt.confirm ? (
              <>
                <Button onClick={() => setPrompt(null)}>{t.common.cancel}</Button>
                <Button variant={prompt.confirm.danger ? "danger" : "primary"} onClick={prompt.confirm.run}>
                  {prompt.confirm.label}
                </Button>
              </>
            ) : (
              <Button variant="primary" onClick={() => setPrompt(null)}>
                {t.common.done}
              </Button>
            )
          }
        >
          {prompt.body}
        </Dialog>
      )}
    </div>
  );
}
