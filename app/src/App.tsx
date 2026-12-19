import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { ProgressOverlay } from "./components/ProgressOverlay";
import { TitleBar, type Tab } from "./components/TitleBar";
import { ToastStack, type ToastItem } from "./components/Toast";
import { Button, Dialog, FileList } from "./components/ui";
import { api, toEngineError } from "./lib/api";
import { announceNewSkins, dismissedUpdateVersion, dismissUpdate } from "./lib/announcements";
import { useI18n } from "./i18n";
import { BRAND } from "./lib/brand";
import type {
  AppUpdate,
  CleanupReport,
  EngineError,
  FixtureArtStatus,
  FolderKind,
  GraphicsSlotKind,
  GraphicsSlotStatus,
  Progress,
  RestoreReport,
  Snapshot,
  ThemeVariant,
  VariantStatus,
} from "./lib/types";
import { Changelog } from "./screens/Changelog";
import { Extras } from "./screens/Extras";
import { FirstRun } from "./screens/FirstRun";
import { Guide } from "./screens/Guide";
import { Home } from "./screens/Home";
import { Settings } from "./screens/Settings";
import { Themes } from "./screens/Themes";

type TaskKind = "install" | "restore" | "uninstall" | "appUpdate" | "trophies" | "trophyUndo";

interface Task {
  kind: TaskKind;
  title?: string;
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
  const [slots, setSlots] = useState<GraphicsSlotStatus[] | null>(null);
  const [variants, setVariants] = useState<VariantStatus | null>(null);
  const [applyingVariant, setApplyingVariant] = useState<string | null>(null);
  const [fixtureArt, setFixtureArt] = useState<FixtureArtStatus | null>(null);
  const [togglingFixtureArt, setTogglingFixtureArt] = useState(false);
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const [cleanupReport, setCleanupReport] = useState<CleanupReport | null>(null);
  const [restoreGraphicsOnUninstall, setRestoreGraphicsOnUninstall] = useState(true);
  const [preserveHmChannels, setPreserveHmChannels] = useState(true);
  const [dismissedUpdate, setDismissedUpdate] = useState<string | null>(() => dismissedUpdateVersion());
  const toastId = useRef(0);
  const requests = useRef(0);

  const pushToast = useCallback((toast: Omit<ToastItem, "id">) => {
    const id = ++toastId.current;
    // Keep the stack short: the newest three announcements at most.
    setToasts((current) => [...current.slice(-2), { ...toast, id }]);
  }, []);

  const dismissToast = useCallback((id: number) => {
    setToasts((current) => current.filter((toast) => toast.id !== id));
  }, []);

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

  const refreshExtras = useCallback(async () => {
    try {
      const client = await api();
      const [fixtureData, slotData] = await Promise.all([
        client.fixtureArtStatus(),
        client.graphicsSlots(),
      ]);
      setFixtureArt(fixtureData);
      setSlots(slotData);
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

      // Permanent announcement standard: each club skin is announced once,
      // in the active interface language, on the first launch that has it.
      const fresh = announceNewSkins(data.variants.map((variant) => variant.slug));
      if (fresh.length > 0) {
        const names = fresh
          .map((slug) => data.variants.find((variant) => variant.slug === slug)?.name ?? slug)
          .join(", ");
        pushToast({
          title: t.notifications.skinsTitle,
          body: t.notifications.skinsBody(names),
          action: { label: t.notifications.skinsAction, onClick: () => setTab("themes") },
        });
      }
    } catch {
      // Non-fatal
    }
  }, [syncUiTheme, pushToast, t]);

  // Load variants on launch & whenever user dir or Themes tab opens.
  const userDir = snapshot?.userDir;
  useEffect(() => {
    void refreshVariants();
  }, [userDir, refreshVariants]);

  useEffect(() => {
    if (tab === "extras") void refreshExtras();
    if (tab === "themes") void refreshVariants();
  }, [tab, userDir, refreshExtras, refreshVariants]);

  // On launch: read the manifest and check for an app update. Neither installs anything.
  useEffect(() => {
    void refresh(true);
    void checkAppUpdate(false);
  }, [refresh, checkAppUpdate]);

  // Legacy leftovers are cleaned once per launch; the report is shown in Extras.
  useEffect(() => {
    void (async () => {
      try {
        setCleanupReport(await (await api()).cleanupLegacyVersions());
      } catch {
        // Optional maintenance: never block the UI.
      }
    })();
  }, []);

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

  const begin = (kind: TaskKind, title?: string) => {
    setError(null);
    setPrompt(null);
    setTask({ kind, title, progress: null, log: [], cancelling: false });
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
            {report.warnings?.map((warning) => (
              <p key={warning} className="text-warning">
                {warning}
              </p>
            ))}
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
            {report.warnings?.map((warning) => (
              <p key={warning} className="text-warning">
                {warning}
              </p>
            ))}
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

  const runInstallZip = async () => {
    try {
      const client = await api();
      const picked = await client.pickFile(t.home.installFromZip, ["zip"]);
      if (!picked) return;
      begin("install");
      const report = await client.installSkinZip(picked);
      await finish();
      await refreshVariants();
      setPrompt({
        title: d.installed.title(report.version),
        body: (
          <>
            <p>
              {d.installed.noneReplaced}
              {d.installed.skinUpdated}
            </p>
            <p>{d.installed.next}</p>
            {report.warnings?.map((warning) => (
              <p key={warning} className="text-warning">
                {warning}
              </p>
            ))}
          </>
        ),
      });
    } catch (failure) {
      await finish();
      const engineError = toEngineError(failure);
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
      const report = kind === "restore" ? await client.restoreBundles() : await client.uninstall(restoreGraphicsOnUninstall, preserveHmChannels);
      await finish();
      setPrompt(describeRestore(report, kind === "uninstall"));
    } catch (failure) {
      await finish();
      setError(toEngineError(failure));
      setTab("home");
    }
  };

  const runAppUpdate = async (update: AppUpdate) => {
    begin("appUpdate");
    try {
      await update.install((percent) =>
        setTask((current) =>
          current
            ? {
                ...current,
                progress: {
                  step: "downloading",
                  label: percent === 100 ? t.progress.restarting : t.progress.downloadingApp,
                  detail: `${BRAND.appName} ${update.version}`,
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

  // Show the release notes in the active language before anything is downloaded.
  const requestAppUpdate = () => {
    if (!appUpdate) return;
    const update = appUpdate;
    setPrompt({
      title: t.updatePrompt.title(update.version),
      body: (
        <>
          <p>{t.updatePrompt.intro}</p>
          {update.notes ? (
            <p className="selectable whitespace-pre-line">{update.notes}</p>
          ) : (
            <p>{t.updatePrompt.noNotes}</p>
          )}
        </>
      ),
      confirm: {
        label: t.updatePrompt.confirm,
        run: () => {
          setPrompt(null);
          void runAppUpdate(update);
        },
      },
    });
  };

  // Permanent update-popup standard: one clean popup per app version on Home.
  // Dismissing it records that exact version, so it never loops in this or a
  // later run, while the next release can announce itself again.
  const dismissUpdatePopup = useCallback(() => {
    if (!appUpdate) return;
    dismissUpdate(appUpdate.version);
    setDismissedUpdate(appUpdate.version);
  }, [appUpdate]);

  const updatePopupVisible =
    tab === "home" && appUpdate !== null && appUpdate.version !== dismissedUpdate && task === null && prompt === null;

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
          <label className="flex cursor-pointer items-center gap-2 text-[13px] text-text">
            <input
              type="checkbox"
              checked={restoreGraphicsOnUninstall}
              onChange={(event) => setRestoreGraphicsOnUninstall(event.target.checked)}
            />
            {d.uninstall.restoreGraphics}
          </label>
          <label className="flex cursor-pointer items-center gap-2 text-[13px] text-text">
            <input
              type="checkbox"
              checked={preserveHmChannels}
              disabled={!restoreGraphicsOnUninstall}
              onChange={(event) => setPreserveHmChannels(event.target.checked)}
            />
            {d.uninstall.preserveHmChannels}
          </label>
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
    const hasSkinBundles = snapshot?.bundles.some((b) => b.status.kind === "installed" || b.status.kind === "olderRelease") ?? false;
    setPrompt({
      title: d.verify.title,
      body: (
        <>
          <p>{d.verify.body}</p>
          <p>
            {hasSkinBundles ? d.verify.withSkin : d.verify.withoutSkin} {d.verify.untouched}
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

  const openStadiumFolder = async (path: string) => {
    try {
      await (await api()).openStadiumFolder(path);
    } catch (failure) {
      setPrompt({ title: d.openFailed, body: <p>{engine(toEngineError(failure).message)}</p> });
    }
  };

  /** Runs only after the user picked a folder or config.xml for one slot. */
  const chooseSlotPath = async (kind: GraphicsSlotKind, mode: "folder" | "config") => {
    const label = t.extras.slots[kind].title;
    try {
      const client = await api();
      const picked =
        mode === "folder"
          ? await client.pickFolder(label, snapshot?.userDir)
          : await client.pickFile(label, ["xml"], snapshot?.userDir);
      if (!picked) return;
      begin("trophies", label);
      try {
        setSlots(await client.selectGraphicsSlot(kind, picked));
      } finally {
        setTask(null);
      }
    } catch (failure) {
      setTask(null);
      const engineError = toEngineError(failure);
      if (engineError.code !== "cancelled") {
        setPrompt({
          title: mode === "folder" ? d.badFolder : d.badFile,
          body: <p className="selectable">{engine(engineError.message)}</p>,
        });
      }
    }
  };

  const chooseRecoveryPath = async (kind: GraphicsSlotKind) => {
    const label = t.extras.slots[kind].title;
    try {
      const client = await api();
      const picked = await client.pickFile(label, ["xml"], snapshot?.userDir);
      if (!picked) return;
      begin("trophies", label);
      try {
        const updated = await client.selectGraphicsSlotRecovery(kind, picked);
        setSlots((current) => (current ? current.map((slot) => (slot.kind === kind ? updated : slot)) : [updated]));
      } finally {
        setTask(null);
      }
    } catch (failure) {
      setTask(null);
      const engineError = toEngineError(failure);
      if (engineError.code !== "cancelled") {
        setPrompt({ title: d.badFile, body: <p className="selectable">{engine(engineError.message)}</p> });
      }
    }
  };

  const clearSlot = async (kind: GraphicsSlotKind) => {
    try {
      begin("trophies", t.extras.slots[kind].title);
      try {
        setSlots(await (await api()).clearGraphicsSlot(kind));
      } finally {
        setTask(null);
      }
    } catch (failure) {
      setTask(null);
      const engineError = toEngineError(failure);
      setPrompt({
        title: t.extras.slots[kind].title,
        body: <p className="selectable">{engine(engineError.message)}</p>,
      });
    }
  };

  const runCleanup = async () => {
    begin("trophies", t.extras.cleanupTitle);
    try {
      setCleanupReport(await (await api()).cleanupLegacyVersions());
    } finally {
      setTask(null);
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
        onAppUpdate={requestAppUpdate}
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
              onInstallFromZip={() => void runInstallZip()}
              onInstallAnyway={askInstallAnyway}
              onRefresh={() => {
                setError(null);
                void refresh(true);
              }}
              onThemes={() => setTab("themes")}
              onChangelog={() => setTab("changelog")}
              onAppUpdate={requestAppUpdate}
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
            onApply={(variant) => void applyThemeVariant(variant)}
            onInstallSkin={() => {
              setTab("home");
              void (snapshot?.home === "noManifest" ? runInstallBundled() : runInstall(false));
            }}
          />
        )}
        {tab === "changelog" && <Changelog snapshot={snapshot} onOpenLink={openLink} />}
        {tab === "guide" && <Guide />}
        {tab === "extras" && (
          <Extras
            snapshot={snapshot}
            slots={slots}
            cleanupReport={cleanupReport}
            fixtureArt={fixtureArt}
            togglingFixtureArt={togglingFixtureArt}
            onOpenLink={openLink}
            onChooseSlotFolder={(kind) => void chooseSlotPath(kind, "folder")}
            onChooseSlotConfig={(kind) => void chooseSlotPath(kind, "config")}
            onChooseSlotRecovery={(kind) => void chooseRecoveryPath(kind)}
            onClearSlot={(kind) => void clearSlot(kind)}
            onCleanup={() => void runCleanup()}
            onOpenSlotFolder={(path) => void openStadiumFolder(path)}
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
            onAppUpdate={requestAppUpdate}
          />
        )}

        {task && (
          <ProgressOverlay
            title={task.title ?? t.tasks[task.kind]}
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

      {updatePopupVisible && appUpdate && (
        <Dialog
          title={t.updatePopup.title(appUpdate.version)}
          onClose={dismissUpdatePopup}
          actions={
            <>
              <Button onClick={dismissUpdatePopup}>{t.updatePopup.later}</Button>
              <Button
                variant="primary"
                onClick={() => {
                  dismissUpdatePopup();
                  requestAppUpdate();
                }}
              >
                {t.updatePopup.updateNow}
              </Button>
            </>
          }
        >
          <p>{t.updatePopup.body}</p>
        </Dialog>
      )}

      <ToastStack toasts={toasts} onDismiss={dismissToast} />
    </div>
  );
}
