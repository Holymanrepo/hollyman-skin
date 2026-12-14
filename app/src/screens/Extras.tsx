import type { ReactNode } from "react";
import { Badge, Button, Card, Notice, OpenButton, Row } from "../components/ui";
import { useI18n, type Strings } from "../i18n";
import type {
  FixtureArtStatus,
  GraphicsOverview,
  PackCategory,
  Snapshot,
  StadiumFolder,
  StadiumStatus,
  TrophyFolder,
  TrophyStatus,
} from "../lib/types";

export const TROPHY_PACK_URL = "https://sortitoutsi.net/graphics/style/32/trophies-megapack";
export const STADIUM_PACK_URL = "https://sortitoutsi.net/graphics/style/17/sortitoutsi-backgrounds-megapack";

interface ExtrasProps {
  snapshot: Snapshot | null;
  graphics: GraphicsOverview | null;
  trophies: TrophyStatus | null;
  stadiums: StadiumStatus | null;
  fixtureArt: FixtureArtStatus | null;
  togglingFixtureArt: boolean;
  onOpenLink: (url: string) => void;
  onAutoConfigureGraphics: () => void;
  onInstallGraphicsPack: (category: PackCategory) => void;
  onInstallTrophies: () => void;
  onChooseTrophyFolder: () => void;
  onSetUpTrophies: (folder: TrophyFolder) => void;
  onUndoTrophies: (folder: TrophyFolder) => void;
  onOpenTrophyFolder: (path: string) => void;
  onChooseStadiumFolder: () => void;
  onSetUpStadiums: (folder: StadiumFolder) => void;
  onUndoStadiums: (folder: StadiumFolder) => void;
  onOpenStadiumFolder: (path: string) => void;
  onToggleFixtureArt: (enabled: boolean) => void;
  onOpenCompetitionsFolder: () => void;
}

/** Optional additions: 25-League Fixture Art + Official FM27 Trophy Pack manager. */
export function Extras(props: ExtrasProps) {
  const { t } = useI18n();
  const { snapshot, graphics, trophies, stadiums, fixtureArt } = props;
  const noUserDir = !!snapshot && !snapshot.userDir;
  const packs = graphics?.packs ?? [];
  const folders = trophies?.folders ?? [];
  const stadiumFolders = stadiums?.folders ?? [];
  const trophiesInstalled = folders.some((folder) => folder.isDefault && folder.trophies > 0);
  const competitions = fixtureArt?.competitions ?? [];

  return (
    <div className="scroll-area min-h-0 flex-1 px-5 py-6 sm:px-8 md:px-10 md:py-8">
      <div className="mx-auto max-w-[840px]">
        <h1 className="title">{t.extras.title}</h1>

        <div className="mt-6 space-y-4">
          {/* 0. All-in-One Graphics Pack Manager (Faces, Kits, Stadiums, Cities, Trophies) */}
          <Card>
            <div className="flex flex-wrap items-start justify-between gap-4">
              <div className="min-w-0 flex-1">
                <h2 className="card-title">{t.extras.gfxHubTitle}</h2>
                <p className="mt-1 text-text-soft">{t.extras.gfxHubIntro}</p>
              </div>
              <Button
                size="sm"
                variant="primary"
                disabled={noUserDir}
                onClick={props.onAutoConfigureGraphics}
              >
                {t.extras.gfxHubAutoSetup}
              </Button>
            </div>

            {packs.length > 0 && (
              <div className="mt-4 rounded-button bg-surface-raised p-4 [&>:first-child]:mt-0">
                {packs.map((pack) => (
                  <Row
                    key={pack.category}
                    title={t.extras.gfxHubCategories[pack.category]}
                    status={
                      <Badge dot className={STATUS_CLASS[pack.state]}>
                        {t.extras.states[pack.state]}
                      </Badge>
                    }
                    detail={
                      pack.itemCount > 0
                        ? t.extras.gfxHubItems(pack.itemCount, pack.folderCount)
                        : undefined
                    }
                    value={pack.primaryPath ?? undefined}
                    actions={
                      <>
                        {pack.primaryPath && (
                          <OpenButton
                            label={t.extras.openFolder}
                            onClick={() => props.onOpenStadiumFolder(pack.primaryPath!)}
                          />
                        )}
                        <Button size="sm" onClick={() => props.onOpenLink(pack.downloadUrl)}>
                          {t.extras.getPack}
                        </Button>
                        <Button
                          size="sm"
                          variant={pack.state === "ready" ? "secondary" : "primary"}
                          disabled={noUserDir}
                          onClick={() => props.onInstallGraphicsPack(pack.category)}
                        >
                          {t.extras.chooseZip}
                        </Button>
                      </>
                    }
                  />
                ))}
              </div>
            )}
          </Card>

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

          {/* 2. FEA TV Stadium Backgrounds Card */}
          <Card>
            <h2 className="card-title">{t.extras.stadiumsTitle}</h2>
            <p className="mt-1 text-text-soft">{t.extras.stadiumsIntro}</p>

            {noUserDir && (
              <Notice tone="warning" title={t.extras.noUserDirTitle} className="mt-4">
                {t.extras.noUserDirBody}
              </Notice>
            )}

            <h3 className="label mt-5">{t.extras.stadiumsYourPack}</h3>
            <div className="mt-2 rounded-button bg-surface-raised p-4 [&>:first-child]:mt-0">
              {stadiumFolders.length > 0 ? (
                stadiumFolders.map((folder) => (
                  <Row
                    key={folder.path}
                    title={folderName(folder.path)}
                    status={
                      <Badge dot className={STATUS_CLASS[folder.state]}>
                        {t.extras.states[folder.state]}
                      </Badge>
                    }
                    detail={
                      folder.images > 0
                        ? t.extras.stadiumsStats(folder.mappedClubs, folder.images)
                        : t.extras.noImages
                    }
                    value={folder.path}
                    actions={
                      <>
                        {folder.state !== "missing" && (
                          <OpenButton
                            label={t.extras.stadiumsOpenFolder}
                            onClick={() => props.onOpenStadiumFolder(folder.path)}
                          />
                        )}
                        {folder.canUndo && folder.state === "ready" && (
                          <Button size="sm" onClick={() => props.onUndoStadiums(folder)}>
                            {t.extras.undo}
                          </Button>
                        )}
                        {folder.state === "needsSetup" && (
                          <Button size="sm" variant="primary" onClick={() => props.onSetUpStadiums(folder)}>
                            {t.extras.setUp}
                          </Button>
                        )}
                      </>
                    }
                  />
                ))
              ) : (
                <p className="text-[13px] text-text-soft">{t.extras.stadiumsNoPack}</p>
              )}
            </div>

            <ol className="mt-4">
              <Step
                number={1}
                title={
                  <>
                    {t.extras.stadiumsDownloadTitle}
                    <Badge className="bg-primary/15 text-primary">{t.extras.recommended}</Badge>
                  </>
                }
                body={t.extras.stadiumsDownloadBody}
                button={
                  <Button size="sm" onClick={() => props.onOpenLink(STADIUM_PACK_URL)}>
                    {t.extras.getPack}
                  </Button>
                }
              />
            </ol>

            <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
              <p className="min-w-0 flex-1 text-[13px] text-text-soft">{t.extras.stadiumsOwnFolder}</p>
              <Button size="sm" variant="ghost" disabled={noUserDir} onClick={props.onChooseStadiumFolder}>
                {t.extras.useFolder}
              </Button>
            </div>
          </Card>

          {/* 3. Official FM27 Trophy Pack Card */}
          <Card>
            <h2 className="card-title">{t.extras.trophies}</h2>
            <p className="mt-1 text-text-soft">{t.extras.intro}</p>

            {noUserDir && (
              <Notice tone="warning" title={t.extras.noUserDirTitle} className="mt-4">
                {t.extras.noUserDirBody}
              </Notice>
            )}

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

            <div className="mt-4 flex flex-wrap items-center justify-between gap-3 border-t border-line pt-4">
              <p className="min-w-0 flex-1 text-[13px] text-text-soft">{t.extras.ownFolder}</p>
              <Button size="sm" variant="ghost" disabled={noUserDir} onClick={props.onChooseTrophyFolder}>
                {t.extras.useFolder}
              </Button>
            </div>
          </Card>
        </div>
      </div>
    </div>
  );
}

function Step({ number, title, body, button }: { number: number; title: ReactNode; body: string; button: ReactNode }) {
  return (
    <li className="flex flex-wrap items-center gap-3 py-3 first:pt-1 last:pb-1 sm:flex-nowrap sm:gap-4">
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
