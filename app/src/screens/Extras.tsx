import { StartupBoostCard } from "../components/StartupBoostCard";
import { Badge, Button, Card, Notice, OpenButton, Row } from "../components/ui";
import { useI18n } from "../i18n";
import type {
  FixtureArtStatus,
  GraphicsOverview,
  PackCategory,
  PackState,
  Snapshot,
} from "../lib/types";

interface ExtrasProps {
  snapshot: Snapshot | null;
  graphics: GraphicsOverview | null;
  fixtureArt: FixtureArtStatus | null;
  togglingFixtureArt: boolean;
  onOpenLink: (url: string) => void;
  onAutoConfigureGraphics: () => void;
  onInstallGraphicsPack: (category: PackCategory) => void;
  onChooseGraphicsFolder: (category: PackCategory) => void;
  onOpenGraphicsFolder: (path: string) => void;
  onToggleFixtureArt: (enabled: boolean) => void;
  onOpenCompetitionsFolder: () => void;
}

/** Streamlined Extras screen: Unified 5-category Graphics Hub + 25-League Fixture Art. */
export function Extras(props: ExtrasProps) {
  const { t } = useI18n();
  const { snapshot, graphics, fixtureArt } = props;
  const noUserDir = !!snapshot && !snapshot.userDir;
  const packs = graphics?.packs ?? [];
  const competitions = fixtureArt?.competitions ?? [];

  return (
    <div className="scroll-area min-h-0 flex-1 px-5 py-6 sm:px-8 md:px-10 md:py-8">
      <div className="mx-auto max-w-[840px]">
        <h1 className="title">{t.extras.title}</h1>

        <div className="mt-6 space-y-4">
          {/* 1. Unified All-in-One Graphics Manager (Faces, Kits, Stadiums, Cities, Trophies) */}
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

            {noUserDir && (
              <Notice tone="warning" title={t.extras.noUserDirTitle} className="mt-4">
                {t.extras.noUserDirBody}
              </Notice>
            )}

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
                            onClick={() => props.onOpenGraphicsFolder(pack.primaryPath!)}
                          />
                        )}
                        <Button size="sm" onClick={() => props.onOpenLink(pack.downloadUrl)}>
                          {t.extras.getPack}
                        </Button>
                        <Button
                          size="sm"
                          disabled={noUserDir}
                          onClick={() => props.onChooseGraphicsFolder(pack.category)}
                        >
                          {t.extras.useFolder}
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

          {/* 2. 25-League Fixture Art Card */}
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

          {/* 3. Optional Faster Game Startup extra */}
          <StartupBoostCard />
        </div>
      </div>
    </div>
  );
}

const STATUS_CLASS: Record<PackState, string> = {
  ready: "bg-positive/15 text-positive",
  needsSetup: "bg-warning/15 text-warning",
  missing: "bg-fill text-text-soft",
};
