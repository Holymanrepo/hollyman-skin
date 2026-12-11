import { useState, type ReactNode } from "react";
import { Badge, Button, Card, Notice, OpenButton, Row } from "../components/ui";
import { useI18n, type Strings } from "../i18n";
import type {
  FixtureArtStatus,
  MediaKind,
  MediaPackStatus,
  Snapshot,
  TrophyFolder,
  TrophyStatus,
} from "../lib/types";

export const TROPHY_PACK_URL = "https://sortitoutsi.net/graphics/style/32/trophies-megapack";
export const STADIUM_PACK_URL = "https://sortitoutsi.net/graphics/style/17/stadium-backgrounds";
export const CITY_PACK_URL = "https://sortitoutsi.net/content/44650/city-pictures-mega-pack";

type PackTab = "trophies" | "stadium" | "city";

interface ExtrasProps {
  snapshot: Snapshot | null;
  trophies: TrophyStatus | null;
  stadiums: MediaPackStatus | null;
  cities: MediaPackStatus | null;
  fixtureArt: FixtureArtStatus | null;
  togglingFixtureArt: boolean;
  onOpenLink: (url: string) => void;
  onInstallTrophies: () => void;
  onChooseTrophyFolder: () => void;
  onSetUpTrophies: (folder: TrophyFolder) => void;
  onUndoTrophies: (folder: TrophyFolder) => void;
  onOpenTrophyFolder: (path: string) => void;
  onInstallMediaPack: (kind: MediaKind) => void;
  onChooseMediaFolder: (kind: MediaKind) => void;
  onScanMediaPack: (kind: MediaKind) => void;
  onUndoMediaPack: (kind: MediaKind) => void;
  onOpenMediaFolder: (kind: MediaKind) => void;
  onToggleFixtureArt: (enabled: boolean) => void;
  onOpenCompetitionsFolder: () => void;
}

/** Optional additions: 25-League Fixture Art + Club Overview Graphics Packs (Trophies, Stadiums, Cities). */
export function Extras(props: ExtrasProps) {
  const { t } = useI18n();
  const { snapshot, trophies, stadiums, cities, fixtureArt } = props;
  const [activeTab, setActiveTab] = useState<PackTab>("trophies");
  const noUserDir = !!snapshot && !snapshot.userDir;
  const folders = trophies?.folders ?? [];
  const trophiesInstalled = folders.some((folder) => folder.isDefault && folder.trophies > 0);
  const competitions = fixtureArt?.competitions ?? [];

  const tabItems: Array<{ id: PackTab; label: string; count?: number; ready?: boolean }> = [
    {
      id: "trophies",
      label: t.mediaPacks.tabs.trophies,
      ready: trophiesInstalled,
    },
    {
      id: "stadium",
      label: t.mediaPacks.tabs.stadiums,
      count: stadiums?.linked,
      ready: stadiums?.state === "ready",
    },
    {
      id: "city",
      label: t.mediaPacks.tabs.cities,
      count: cities?.linked,
      ready: cities?.state === "ready",
    },
  ];

  return (
    <div className="scroll-area min-h-0 flex-1 px-10 py-8">
      <div className="mx-auto max-w-[780px]">
        <h1 className="title">{t.extras.title}</h1>

        <div className="mt-6 space-y-4">
          {/* 1. 25-League Fixture Art Card */}
          <Card>
            <div className="flex flex-wrap items-start justify-between gap-4">
              <div className="min-w-0 flex-1">
                <div className="flex items-center gap-2">
                  <h2 className="card-title">{t.fixtureArt.title}</h2>
                  <Badge className={fixtureArt?.enabled ? "bg-positive/15 text-positive" : "bg-fill text-text-soft"}>
                    {fixtureArt?.enabled ? t.fixtureArt.enabled : t.fixtureArt.disabled}
                  </Badge>
                </div>
                <p className="mt-1 text-text-soft">{t.fixtureArt.intro}</p>
              </div>
              <div className="flex items-center gap-2">
                {fixtureArt?.folder && (
                  <OpenButton label={t.fixtureArt.openFolder} onClick={props.onOpenCompetitionsFolder} />
                )}
                <Button
                  size="sm"
                  variant={fixtureArt?.enabled ? "secondary" : "primary"}
                  disabled={props.togglingFixtureArt}
                  onClick={() => props.onToggleFixtureArt(!(fixtureArt?.enabled ?? true))}
                >
                  {fixtureArt?.enabled ? t.fixtureArt.disable : t.fixtureArt.enable}
                </Button>
              </div>
            </div>

            {competitions.length > 0 && (
              <div className="mt-4 flex flex-wrap gap-1.5">
                {competitions.map((comp) => (
                  <span
                    key={comp.id}
                    title={`ID: ${comp.id}`}
                    className="inline-flex items-center gap-1.5 rounded-full border border-line bg-surface-raised px-2.5 py-1 text-[11px] font-medium text-text-soft"
                  >
                    <span className="h-2 w-2 rounded-full" style={{ backgroundColor: comp.accent }} aria-hidden />
                    {comp.name}
                    {comp.hasCustomImage && <span className="text-primary">★</span>}
                  </span>
                ))}
              </div>
            )}

            <p className="mt-3 text-[12px] text-text-faint">{t.fixtureArt.customHint}</p>
          </Card>

          {/* 2. Club Overview Graphics Packs Card (Trophies | Stadiums | Cities) */}
          <Card>
            <div className="flex flex-wrap items-center justify-between gap-3">
              <h2 className="card-title">{t.mediaPacks.cardTitle}</h2>
              <div
                role="tablist"
                aria-label={t.mediaPacks.cardTitle}
                className="inline-flex rounded-button border border-line bg-surface-raised p-1"
              >
                {tabItems.map((item) => {
                  const selected = activeTab === item.id;
                  return (
                    <button
                      key={item.id}
                      type="button"
                      role="tab"
                      aria-selected={selected}
                      onClick={() => setActiveTab(item.id)}
                      className={
                        selected
                          ? "flex items-center gap-1.5 rounded-sm bg-primary px-3 py-1 text-[12px] font-semibold text-on-primary transition-colors"
                          : "flex items-center gap-1.5 rounded-sm px-3 py-1 text-[12px] font-medium text-text-soft transition-colors hover:text-text"
                      }
                    >
                      <span>{item.label}</span>
                      {item.ready && (
                        <span
                          className={
                            selected ? "size-1.5 rounded-full bg-on-primary" : "size-1.5 rounded-full bg-positive"
                          }
                          aria-hidden
                        />
                      )}
                    </button>
                  );
                })}
              </div>
            </div>

            {noUserDir && (
              <Notice tone="warning" title={t.extras.noUserDirTitle} className="mt-4">
                {t.extras.noUserDirBody}
              </Notice>
            )}

            {activeTab === "trophies" && (
              <div className="mt-4">
                <p className="text-text-soft">{t.extras.intro}</p>

                <h3 className="label mt-5">{t.extras.yourPack}</h3>
                <div className="mt-2 rounded-button bg-surface-raised p-4 [&>:first-child]:mt-0">
                  {folders.length > 0 ? (
                    folders.map((folder) => (
                      <Row
                        key={folder.path}
                        title={folderName(folder.path)}
                        status={<StatusBadge folder={folder} t={t} />}
                        detail={describe(folder, t)}
                        value={folder.path}
                        actions={
                          <>
                            {folder.state !== "missing" && (
                              <OpenButton
                                label={t.extras.openFolder}
                                onClick={() => props.onOpenTrophyFolder(folder.path)}
                              />
                            )}
                            {folder.canUndo && folder.state === "ready" && (
                              <Button size="sm" onClick={() => props.onUndoTrophies(folder)}>
                                {t.extras.undo}
                              </Button>
                            )}
                            {folder.state === "needsSetup" && (
                              <Button size="sm" variant="primary" onClick={() => props.onSetUpTrophies(folder)}>
                                {t.extras.setUp}
                              </Button>
                            )}
                          </>
                        }
                      />
                    ))
                  ) : (
                    <p className="text-[13px] text-text-soft">{t.extras.noPack}</p>
                  )}
                </div>

                {folders.some((folder) => folder.badName) && (
                  <Notice tone="warning" title={t.extras.badNameTitle} className="mt-3">
                    {t.extras.badNameBody}
                  </Notice>
                )}

                <h3 className="label mt-6">{trophiesInstalled ? t.extras.updatePack : t.extras.addPack}</h3>
                <ol className="mt-2">
                  <Step
                    number={1}
                    title={
                      <>
                        {t.extras.downloadPack}
                        <Badge className="bg-primary/15 text-primary">{t.extras.recommended}</Badge>
                      </>
                    }
                    body={t.extras.otherPacks}
                    button={
                      <Button size="sm" onClick={() => props.onOpenLink(TROPHY_PACK_URL)}>
                        {t.extras.getPack}
                      </Button>
                    }
                  />
                  <Step
                    number={2}
                    title={t.extras.installZip}
                    body={t.extras.installZipBody}
                    button={
                      <Button
                        size="sm"
                        variant={trophiesInstalled ? "secondary" : "primary"}
                        disabled={noUserDir}
                        onClick={props.onInstallTrophies}
                      >
                        {t.extras.chooseZip}
                      </Button>
                    }
                  />
                </ol>

                <div className="mt-4 flex items-center gap-4 border-t border-line pt-4">
                  <p className="min-w-0 flex-1 text-[13px] text-text-soft">{t.extras.ownFolder}</p>
                  <Button size="sm" variant="ghost" disabled={noUserDir} onClick={props.onChooseTrophyFolder}>
                    {t.extras.useFolder}
                  </Button>
                </div>
              </div>
            )}

            {(activeTab === "stadium" || activeTab === "city") && (
              <MediaPackPanel
                kind={activeTab}
                pack={activeTab === "stadium" ? stadiums : cities}
                noUserDir={noUserDir}
                downloadUrl={activeTab === "stadium" ? STADIUM_PACK_URL : CITY_PACK_URL}
                t={t}
                onOpenLink={props.onOpenLink}
                onInstallZip={() => props.onInstallMediaPack(activeTab)}
                onChooseFolder={() => props.onChooseMediaFolder(activeTab)}
                onScan={() => props.onScanMediaPack(activeTab)}
                onUndo={() => props.onUndoMediaPack(activeTab)}
                onOpenFolder={() => props.onOpenMediaFolder(activeTab)}
              />
            )}
          </Card>
        </div>
      </div>
    </div>
  );
}

function MediaPackPanel({
  kind,
  pack,
  noUserDir,
  downloadUrl,
  t,
  onOpenLink,
  onInstallZip,
  onChooseFolder,
  onScan,
  onUndo,
  onOpenFolder,
}: {
  kind: MediaKind;
  pack: MediaPackStatus | null;
  noUserDir: boolean;
  downloadUrl: string;
  t: Strings;
  onOpenLink: (url: string) => void;
  onInstallZip: () => void;
  onChooseFolder: () => void;
  onScan: () => void;
  onUndo: () => void;
  onOpenFolder: () => void;
}) {
  const copy = kind === "stadium" ? t.mediaPacks.stadium : t.mediaPacks.city;
  const ready = pack?.state === "ready";
  const detected = pack?.detectedInGraphics ?? 0;

  const detail =
    pack && pack.state === "ready"
      ? pack.skippedCollisions > 0
        ? `${copy.linkedCount(pack.linked)} · ${copy.skippedCount(pack.skippedCollisions)}`
        : copy.linkedCount(pack.linked)
      : undefined;

  return (
    <div className="mt-4">
      <p className="text-text-soft">{copy.intro}</p>

      <h3 className="label mt-5">{copy.yourPack}</h3>
      <div className="mt-2 rounded-button bg-surface-raised p-4 [&>:first-child]:mt-0">
        {pack?.defaultDir ? (
          <Row
            title={folderName(pack.defaultDir)}
            status={
              <Badge dot className={MEDIA_STATUS_CLASS[pack.state]}>
                {t.extras.states[pack.state]}
              </Badge>
            }
            detail={detail}
            value={pack.defaultDir}
            actions={
              <>
                {pack.state !== "missing" && <OpenButton label={copy.openFolder} onClick={onOpenFolder} />}
                {pack.canUndo && (
                  <Button size="sm" onClick={onUndo}>
                    {t.extras.undo}
                  </Button>
                )}
              </>
            }
          />
        ) : (
          <p className="text-[13px] text-text-soft">{copy.noPack}</p>
        )}
      </div>

      {/* One-click scan for existing packs already in Documents/.../graphics/ */}
      <div className="mt-4 flex items-center gap-4 rounded-button border border-line bg-surface-raised/60 p-4">
        <div className="min-w-0 flex-1">
          <p className="font-medium text-text">{copy.scanTitle}</p>
          <p className="mt-0.5 text-[13px] text-text-soft">{copy.scanBody(detected)}</p>
        </div>
        <Button
          size="sm"
          variant={detected > 0 && !ready ? "primary" : "secondary"}
          disabled={noUserDir}
          onClick={onScan}
        >
          {copy.scanButton}
        </Button>
      </div>

      <h3 className="label mt-6">{ready ? t.extras.updatePack : t.extras.addPack}</h3>
      <ol className="mt-2">
        <Step
          number={1}
          title={
            <>
              {copy.downloadTitle}
              <Badge className="bg-primary/15 text-primary">{t.extras.recommended}</Badge>
            </>
          }
          body={copy.downloadBody}
          button={
            <Button size="sm" onClick={() => onOpenLink(downloadUrl)}>
              {t.extras.getPack}
            </Button>
          }
        />
        <Step
          number={2}
          title={t.extras.installZip}
          body={copy.installZipBody}
          button={
            <Button size="sm" variant={ready ? "secondary" : "primary"} disabled={noUserDir} onClick={onInstallZip}>
              {t.extras.chooseZip}
            </Button>
          }
        />
      </ol>

      <div className="mt-4 flex items-center gap-4 border-t border-line pt-4">
        <p className="min-w-0 flex-1 text-[13px] text-text-soft">{copy.ownFolder}</p>
        <Button size="sm" variant="ghost" disabled={noUserDir} onClick={onChooseFolder}>
          {t.extras.useFolder}
        </Button>
      </div>
    </div>
  );
}

function Step({ number, title, body, button }: { number: number; title: ReactNode; body: string; button: ReactNode }) {
  return (
    <li className="flex items-center gap-4 py-3 first:pt-1 last:pb-1">
      <span
        className="flex size-7 shrink-0 items-center justify-center rounded-full bg-fill text-[13px] font-semibold tabular-nums text-text"
        aria-hidden
      >
        {number}
      </span>
      <div className="min-w-0 flex-1">
        <p className="flex flex-wrap items-center gap-x-2 gap-y-1 font-medium text-text">{title}</p>
        <p className="mt-0.5 text-[13px] text-text-soft">{body}</p>
      </div>
      {button}
    </li>
  );
}

function folderName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

const STATUS_CLASS: Record<TrophyFolder["state"], string> = {
  ready: "bg-positive/15 text-positive",
  needsSetup: "bg-warning/15 text-warning",
  empty: "bg-fill text-text-soft",
  missing: "bg-fill text-text-soft",
};

const MEDIA_STATUS_CLASS: Record<MediaPackStatus["state"], string> = {
  ready: "bg-positive/15 text-positive",
  empty: "bg-fill text-text-soft",
  missing: "bg-fill text-text-soft",
};

function StatusBadge({ folder, t }: { folder: TrophyFolder; t: Strings }) {
  return (
    <Badge dot className={STATUS_CLASS[folder.state]}>
      {t.extras.states[folder.state]}
    </Badge>
  );
}

function describe(folder: TrophyFolder, t: Strings): string | undefined {
  switch (folder.state) {
    case "missing":
      return undefined;
    case "empty":
      return t.extras.noImages;
    case "needsSetup":
    case "ready": {
      const count = t.extras.trophyCount(folder.trophies);
      return folder.unmatched > 0 ? `${count} · ${t.extras.unmatched(folder.unmatched)}` : count;
    }
  }
}
