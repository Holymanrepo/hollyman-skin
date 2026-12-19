import type { ReactNode } from "react";
import heroEmblem from "../assets/home/hero-emblem.png";
import heroPlate from "../assets/home/hero-plate.png";
import feaSkinMask from "../assets/home/fea-skin-mask.png";
import { Button, CheckIcon, InfoIcon, Notice, Spinner, WarningIcon } from "../components/ui";
import { useI18n, type Strings } from "../i18n";
import { BRAND } from "../lib/brand";
import { formatBytes, formatDate } from "../lib/format";
import type { AppUpdate, EngineError, Snapshot } from "../lib/types";

const VERIFY_FILES = "https://help.steampowered.com/en/faqs/view/0C48-FCBD-DA71-93EB";

interface HomeProps {
  snapshot: Snapshot | null;
  loading: boolean;
  error: EngineError | null;
  appUpdate: AppUpdate | null;
  onInstall: () => void;
  onInstallBundled: () => void;
  onInstallFromZip: () => void;
  onInstallAnyway: () => void;
  onRefresh: () => void;
  onThemes: () => void;
  onChangelog: () => void;
  onAppUpdate: () => void;
  onRelaunchElevated: () => void;
  onOpenLink: (url: string) => void;
  onVerify: () => void;
  onDismissError: () => void;
  engine: (message: string) => string;
}

interface View {
  status: string;
  tone: "positive" | "primary" | "warning" | "neutral";
  headline: string;
  body: ReactNode;
  primary: { label: string; onClick: () => void; disabled?: boolean; done?: boolean } | null;
}

function describe(snapshot: Snapshot, props: HomeProps, t: Strings, lang: string): View {
  const h = t.home;
  const latest = snapshot.latestVersion ?? snapshot.appVersion;
  const size = formatBytes(snapshot.downloadBytes, lang);
  const blockedByGame = snapshot.gameRunning;
  const install = { onClick: props.onInstall, disabled: blockedByGame };
  const builds = t.common.or(snapshot.gameBuilds);
  const gameVersion = snapshot.gameVersion ?? "";
  const launcher = snapshot.game && snapshot.game.store !== "manual" ? t.stores[snapshot.game.store] : h.yourLauncher;
  const checkAgain = { label: t.common.checkAgain, onClick: props.onRefresh };

  switch (snapshot.home) {
    case "notInstalled":
      return {
        status: h.notInstalled.status,
        tone: "neutral",
        headline: h.notInstalled.headline(latest),
        body: h.notInstalled.body(size),
        primary: { label: h.notInstalled.button, ...install },
      };
    case "updateAvailable":
      return {
        status: h.updateAvailable.status,
        tone: "primary",
        headline: h.updateAvailable.headline(latest),
        body: h.updateAvailable.body(size),
        primary: { label: h.updateAvailable.button(latest), ...install },
      };
    case "repair":
      return {
        status: h.repair.status,
        tone: "warning",
        headline: h.repair.headline,
        body: h.repair.body(
          snapshot.bundles.filter((b) => b.status.kind !== "installed").length +
            (snapshot.skin === "current" || snapshot.skin === "devCopy" ? 0 : 1),
          latest,
          size,
        ),
        primary: { label: h.repair.button, ...install },
      };
    case "upToDate":
      return {
        status: h.upToDate.status,
        tone: "positive",
        headline: h.upToDate.headline(latest),
        body: h.upToDate.body,
        primary: { label: h.upToDate.button, onClick: () => {}, disabled: true, done: true },
      };
    case "gameUpdated":
      if (snapshot.missing.length > 0) {
        return {
          status: h.missingFiles.status,
          tone: "warning",
          headline: h.missingFiles.headline,
          body: h.missingFiles.body(
            snapshot.missing.length,
            snapshot.game?.steamAppId ? h.missingFiles.fixSteam : h.missingFiles.fixLauncher(launcher),
          ),
          primary: checkAgain,
        };
      }
      if (snapshot.compatibility === "supported") {
        return {
          status: h.filesChanged.status,
          tone: "warning",
          headline: h.filesChanged.headline,
          body: h.filesChanged.body(gameVersion, latest, snapshot.blocked.length, launcher),
          primary: checkAgain,
        };
      }
      if (snapshot.compatibility === "newer" || snapshot.compatibility === "untested") {
        return {
          status: h.waiting.status,
          tone: "warning",
          headline: h.waiting.headline(gameVersion),
          body: h.waiting.body(latest, builds, gameVersion),
          primary: checkAgain,
        };
      }
      return {
        status: h.waiting.status,
        tone: "warning",
        headline: h.waiting.headlineUnknown,
        body: h.waiting.bodyUnknown,
        primary: checkAgain,
      };
    case "gameTooOld":
      return {
        status: h.gameTooOld.status,
        tone: "warning",
        headline: h.gameTooOld.headline(builds),
        body: h.gameTooOld.body(gameVersion, latest, builds, launcher),
        primary: checkAgain,
      };
    case "noManifest":
      // Pure-skin offline / Day-1 bundled install support!
      return {
        status: snapshot.skin === "current" ? h.upToDate.status : h.notInstalled.status,
        tone: snapshot.skin === "current" ? "positive" : "primary",
        headline: snapshot.skin === "current" ? h.upToDate.headline(snapshot.appVersion) : h.notInstalled.headline(snapshot.appVersion),
        body: snapshot.manifestError ? props.engine(snapshot.manifestError) : h.noManifest.body,
        primary: {
          label: snapshot.skin === "current" ? t.themes.openThemes : h.notInstalled.button,
          onClick: snapshot.skin === "current" ? props.onThemes : props.onInstallBundled,
          disabled: blockedByGame,
        },
      };
    case "appUpdateRequired":
      return {
        status: h.appUpdateRequired.status,
        tone: "primary",
        headline: h.appUpdateRequired.headline,
        body: h.appUpdateRequired.body(latest, snapshot.minApp ?? "", snapshot.appVersion),
        primary: props.appUpdate
          ? { label: h.appUpdateRequired.button(props.appUpdate.version), onClick: props.onAppUpdate }
          : checkAgain,
      };
    case "platformNotReleased":
      return {
        status: h.platformNotReleased.status,
        tone: "neutral",
        headline: snapshot.platform === "mac" ? h.platformNotReleased.headlineMac : h.platformNotReleased.headlineWin,
        body: h.platformNotReleased.body(latest),
        primary: checkAgain,
      };
    case "needsFolders":
      return { status: "", tone: "neutral", headline: "", body: null, primary: null };
  }
}

const tonePill: Record<View["tone"], string> = {
  positive: "border-positive/40 bg-positive/10 text-positive",
  primary: "border-primary/45 bg-primary/10 text-primary",
  warning: "border-warning/45 bg-warning/10 text-warning",
  neutral: "border-line-strong/60 bg-fill text-text-soft",
};

function StatusIcon({ tone }: { tone: View["tone"] }) {
  if (tone === "positive") return <CheckIcon />;
  if (tone === "warning") return <WarningIcon />;
  return <InfoIcon />;
}

export function Home(props: HomeProps) {
  const { t, lang } = useI18n();
  const { snapshot, loading, error } = props;
  const view = snapshot ? describe(snapshot, props, t, lang) : null;
  const filesChanged = snapshot?.home === "gameUpdated" && (snapshot.missing.length > 0 || snapshot.compatibility === "supported");
  const canVerify = !!snapshot?.game?.steamAppId && !snapshot.gameRunning;
  const canForce = snapshot?.home === "gameUpdated" && snapshot.missing.length === 0 && !snapshot.gameRunning;

  return (
    <div className="relative flex min-h-0 flex-1 overflow-hidden">
      {/* Original Hollyman backdrop + brand emblem */}
      <img src={heroPlate} alt="" aria-hidden draggable={false} className="pointer-events-none absolute inset-0 h-full w-full object-cover" />
      <div className="pointer-events-none absolute inset-y-0 right-0 flex w-[46%] items-center justify-center pr-4 opacity-30 transition-opacity duration-200 sm:opacity-70 lg:w-[52%] lg:pr-6 lg:opacity-100 [animation:fade_450ms_ease-out]">
        <img
          src={heroEmblem}
          alt=""
          aria-hidden
          draggable={false}
          className="max-h-[78%] max-w-[90%] object-contain drop-shadow-[0_24px_50px_rgba(0,0,0,0.65)] lg:max-h-[82%]"
        />
      </div>
      <div
        aria-hidden
        className="pointer-events-none absolute inset-0 opacity-75"
        style={{
          background:
            "linear-gradient(90deg, var(--hollyman-background) 0%, color-mix(in srgb, var(--hollyman-background) 90%, transparent) 38%, transparent 72%), linear-gradient(0deg, var(--hollyman-background-dark) 0%, transparent 24%)",
        }}
      />

      <div className="relative z-10 flex min-h-0 w-full flex-col justify-between px-5 pb-4 pt-4 sm:px-8 md:px-10 md:pb-5 md:pt-5">
        <div className="scroll-area my-auto min-h-0 max-w-[460px] pr-2 xl:max-w-[540px]">
          <h1 className="display text-[42px] leading-none text-white sm:text-[52px] md:text-[62px]">
            {BRAND.skinWordmarkPrefix} <span className="text-primary">{BRAND.skinWordmarkAccent}</span>
          </h1>
          <div className="mt-2 flex flex-wrap items-center gap-2">
            <button
              type="button"
              onClick={() => props.onOpenLink(BRAND.xUrl)}
              aria-label="X: Holyymann3"
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-full border border-primary/45 bg-surface-raised/90 px-3 py-1 text-[12px] font-semibold tracking-wide text-text transition-colors hover:border-primary hover:bg-surface-light focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
            >
              <svg viewBox="0 0 24 24" aria-hidden className="h-3.5 w-3.5 fill-primary">
                <path d="M18.244 2.25h3.308l-7.227 8.26 8.502 11.24H16.17l-5.214-6.817L4.99 21.75H1.68l7.73-8.835L1.254 2.25H8.08l4.713 6.231zm-1.161 17.52h1.833L7.084 4.126H5.117z" />
              </svg>
              <span>Holyymann3</span>
            </button>
            <button
              type="button"
              onClick={() => props.onOpenLink(BRAND.discordUrl)}
              aria-label="Discord Hollyman"
              className="inline-flex cursor-pointer items-center gap-1.5 rounded-full border border-[#5865F2]/55 bg-[#5865F2]/20 px-3 py-1 text-[12px] font-semibold tracking-wide text-white transition-colors hover:border-[#7983f5] hover:bg-[#5865F2]/35 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[#7983f5]"
            >
              <svg viewBox="0 0 24 24" aria-hidden className="h-3.5 w-3.5 fill-[#a5b4fc]">
                <path d="M20.317 4.37a19.791 19.791 0 0 0-4.885-1.515.074.074 0 0 0-.079.037c-.21.375-.444.864-.608 1.25a18.27 18.27 0 0 0-5.487 0 12.64 12.64 0 0 0-.617-1.25.077.077 0 0 0-.079-.037A19.736 19.736 0 0 0 3.677 4.37a.07.07 0 0 0-.032.027C.533 9.046-.32 13.58.099 18.057a.082.082 0 0 0 .031.057 19.9 19.9 0 0 0 5.993 3.03.078.078 0 0 0 .084-.028c.462-.63.874-1.295 1.226-1.994.021-.041.001-.09-.041-.106a13.107 13.107 0 0 1-1.872-.892.077.077 0 0 1-.008-.128 10.2 10.2 0 0 0 .372-.292.074.074 0 0 1 .077-.01c3.928 1.793 8.18 1.793 12.062 0a.074.074 0 0 1 .078.01c.12.098.246.198.373.292a.077.077 0 0 1-.006.127 12.299 12.299 0 0 1-1.873.892.077.077 0 0 0-.041.107c.36.698.772 1.362 1.225 1.993a.076.076 0 0 0 .084.028 19.839 19.839 0 0 0 6.002-3.03.077.077 0 0 0 .032-.054c.5-5.177-.838-9.674-3.549-13.66a.061.061 0 0 0-.031-.028zM8.02 15.33c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.956-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.956 2.418-2.157 2.418zm7.975 0c-1.183 0-2.157-1.085-2.157-2.419 0-1.333.955-2.419 2.157-2.419 1.21 0 2.176 1.096 2.157 2.42 0 1.333-.946 2.418-2.157 2.418z" />
              </svg>
              <span>Discord Hollyman</span>
            </button>
          </div>

          {!view ? (
            <div className="mt-4 flex items-center gap-3 text-text-soft" role="status">
              <Spinner />
              <span>{t.home.checking}</span>
            </div>
          ) : (
            <div className="mt-3.5 [animation:rise_220ms_ease-out]" key={snapshot?.home}>
              <p className={`inline-flex items-center gap-2 rounded-full border px-3 py-1 text-[12px] font-semibold tracking-wide ${tonePill[view.tone]}`}>
                <span aria-hidden className="inline-flex shrink-0">
                  <StatusIcon tone={view.tone} />
                </span>
                {view.status}
              </p>
              <h2 className="mt-1 text-[20px] font-semibold leading-tight text-text">{view.headline}</h2>
              <p className="mt-1.5 text-text-soft [overflow-wrap:anywhere]">{view.body}</p>

              <div className="mt-3.5 flex flex-wrap items-center gap-2">
                {view.primary && (
                  <Button
                    variant="primary"
                    className="min-w-[168px]"
                    disabled={view.primary.disabled || loading}
                    onClick={view.primary.onClick}
                  >
                    {loading ? <Spinner /> : view.primary.done ? <CheckIcon /> : null}
                    {view.primary.label}
                  </Button>
                )}
                <Button variant="secondary" onClick={props.onThemes}>
                  {t.themes.openThemes}
                </Button>
                <Button variant="secondary" onClick={props.onInstallFromZip}>
                  {t.home.installFromZip}
                </Button>
                {snapshot && snapshot.changelog.length > 0 && (
                  <Button variant="ghost" onClick={props.onChangelog}>
                    {t.home.viewChangelog}
                  </Button>
                )}
                {filesChanged && canVerify && (
                  <Button variant="secondary" onClick={props.onVerify}>
                    {t.common.verifyGameFiles}
                  </Button>
                )}
                {canForce && (
                  <Button variant="ghost" onClick={props.onInstallAnyway}>
                    {t.home.installAnyway}
                  </Button>
                )}
              </div>
            </div>
          )}

          <div className="mt-3.5 space-y-2">
            {error && (
              <Notice
                tone="error"
                title={t.home.failed}
                actions={
                  <>
                    {error.code === "notWritable" && snapshot?.platform === "win" && !snapshot.game?.protected && (
                      <Button size="sm" variant="primary" onClick={props.onRelaunchElevated}>
                        {t.home.restartAsAdmin}
                      </Button>
                    )}
                    {error.code === "notWritable" && snapshot?.game?.protected && (
                      <Button size="sm" onClick={() => props.onOpenLink(BRAND.manualStepsUrl)}>
                        {t.common.openManualSteps}
                      </Button>
                    )}
                    {error.code === "missingGameFiles" && canVerify && (
                      <Button size="sm" variant="primary" onClick={props.onVerify}>
                        {t.common.verifyGameFiles}
                      </Button>
                    )}
                    {error.code === "missingGameFiles" && !canVerify && (
                      <Button size="sm" onClick={() => props.onOpenLink(VERIFY_FILES)}>
                        {t.home.howToVerify}
                      </Button>
                    )}
                    <Button size="sm" variant="ghost" onClick={props.onDismissError}>
                      {t.common.dismiss}
                    </Button>
                  </>
                }
              >
                <span className="selectable">{props.engine(error.message)}</span>
              </Notice>
            )}
            {snapshot?.gameRunning && (
              <Notice
                tone="warning"
                title={t.home.gameRunning.title}
                actions={
                  <Button size="sm" onClick={props.onRefresh}>
                    {t.common.checkAgain}
                  </Button>
                }
              >
                {t.home.gameRunning.body}
              </Notice>
            )}
            {snapshot && <VersionNotice snapshot={snapshot} />}
            {snapshot?.recovered && (
              <Notice tone="info" title={t.home.recovered.title}>
                {t.home.recovered.body}
              </Notice>
            )}
            {snapshot?.skin === "devCopy" && <Notice tone="info">{t.home.devCopy}</Notice>}
            {snapshot?.manifestStale && snapshot.home !== "noManifest" && <Notice tone="info">{t.home.stale}</Notice>}
          </div>
        </div>

        <div className="mt-4 flex flex-col gap-3 shrink-0">
          {/* Dynamic FEA SKIN brand signature — automatically follows the active skin's colors */}
          <div className="flex items-center">
            <div
              role="img"
              aria-label="FEA SKIN"
              className="h-7 w-[140px] shrink-0 sm:h-8 sm:w-[160px]"
              style={{
                background:
                  "linear-gradient(100deg, var(--hollyman-primary) 0%, var(--hollyman-primary) 62%, color-mix(in srgb, var(--hollyman-secondary) 78%, white) 100%)",
                WebkitMaskImage: `url(${feaSkinMask})`,
                maskImage: `url(${feaSkinMask})`,
                WebkitMaskRepeat: "no-repeat",
                maskRepeat: "no-repeat",
                WebkitMaskPosition: "left center",
                maskPosition: "left center",
                WebkitMaskSize: "contain",
                maskSize: "contain",
                filter: "drop-shadow(0 2px 10px color-mix(in srgb, var(--hollyman-primary) 32%, transparent))",
              }}
            />
          </div>

          {snapshot && snapshot.home !== "needsFolders" && (
            <dl className="grid shrink-0 grid-cols-2 gap-x-6 gap-y-2.5 rounded-card border border-line bg-bg-dark/45 px-4 py-3 text-[12.5px] backdrop-blur-sm sm:text-[13px] md:grid-cols-[auto_auto_auto_1fr] md:gap-x-8">
              <Fact label={t.home.facts.installed} value={snapshot.installedVersion ?? t.common.none} />
              <Fact
                label={t.home.facts.latest}
                value={
                  snapshot.latestVersion
                    ? snapshot.releaseDate
                      ? t.home.facts.latestOn(snapshot.latestVersion, formatDate(snapshot.releaseDate, lang))
                      : snapshot.latestVersion
                    : snapshot.appVersion
                }
              />
              <Fact label={t.home.facts.gameVersion} value={snapshot.gameVersion ?? t.common.unknown} />
              <Fact
                label={snapshot.game ? t.home.facts.gameFrom(t.stores[snapshot.game.store]) : t.home.facts.game}
                value={snapshot.game?.root ?? t.common.notFound}
                path
              />
            </dl>
          )}
        </div>
      </div>
    </div>
  );
}

function VersionNotice({ snapshot }: { snapshot: Snapshot }) {
  const { t } = useI18n();
  const { compatibility, gameVersion, home } = snapshot;
  if (!gameVersion || compatibility === "supported" || compatibility === "unknown" || compatibility === "older") return null;
  if (snapshot.bundles.length === 0) return null;
  if (!["notInstalled", "updateAvailable", "repair", "upToDate"].includes(home)) return null;
  const release = t.home.untested.release(snapshot.latestVersion ?? "", t.common.or(snapshot.gameBuilds));
  const title = t.home.untested.title(gameVersion);
  return (
    <Notice tone="warning" title={title}>
      {release} {home === "upToDate" ? t.home.untested.installed : t.home.untested.notInstalled}
    </Notice>
  );
}

function Fact({ label, value, path = false }: { label: string; value: string; path?: boolean }) {
  return (
    <div className="min-w-0">
      <dt className="label truncate">{label}</dt>
      <dd className={`mt-0.5 text-text ${path ? "selectable truncate" : "whitespace-nowrap"}`} title={path ? value : undefined}>
        {value}
      </dd>
    </div>
  );
}
