import { useState } from "react";
import { StartupBoostCard } from "../components/StartupBoostCard";
import { Badge, Button, Card, Notice, OpenButton, Row } from "../components/ui";
import { useI18n } from "../i18n";
import type {
  FixtureArtStatus,
  GraphicsOverview,
  PackCategory,
  PackState,
  PackSummary,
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
  onFixGraphicsLayout: () => void;
  onCopyDiagnostics: () => Promise<string>;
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
  const [copiedPack, setCopiedPack] = useState<PackCategory | null>(null);
  const [copiedAll, setCopiedAll] = useState(false);
  const [openPack, setOpenPack] = useState<PackCategory | null>(null);
  const MAX_SOURCES = 8;
  const layoutIssues = graphics?.layout?.issues ?? [];

  const copyDiagnostics = async (pack: PackSummary) => {
    const sources = pack.sources ?? [];
    const lines = [
      t.extras.gfxHubCategories[pack.category],
      `${t.extras.gfxHubSources(sources.length)} · ${t.extras.gfxHubConflicts(pack.conflicts ?? 0)} · ${t.extras.gfxHubUnresolved(pack.unresolved ?? 0)}`,
      ...(pack.centralOwner ? [`${t.extras.gfxHubCentralOwner}: ${pack.centralOwner}`] : []),
      ...sources.map(
        (source) =>
          `${source.path}\t${source.state}\tmappings=${source.mappings}\timages=${source.images}\tunresolved=${source.unresolved}`,
      ),
    ];
    try {
      await navigator.clipboard.writeText(lines.join("\n"));
      setCopiedPack(pack.category);
    } catch {
      // Clipboard can be unavailable; the lines stay selectable on screen.
    }
  };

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
                    extra={
                      <div className="mt-1 space-y-0.5">
                        <p className="text-[11px] text-text-faint">
                          {t.extras.gfxHubSources(pack.sources?.length ?? pack.folderCount)}
                          {` · ${t.extras.gfxHubConflicts(pack.conflicts ?? 0)}`}
                          {` · ${t.extras.gfxHubUnresolved(pack.unresolved ?? 0)}`}
                        </p>
                        {openPack === pack.category && (
                          <>
                            {pack.centralOwner && (
                              <p
                                className="truncate font-mono text-[11px] text-text-faint"
                                title={pack.centralOwner}
                              >
                                {t.extras.gfxHubCentralOwner}: {pack.centralOwner}
                              </p>
                            )}
                            {(pack.sources ?? []).slice(0, MAX_SOURCES).map((source) => (
                              <p
                                key={source.path}
                                className="selectable truncate font-mono text-[11px] text-text-faint"
                                title={source.path}
                              >
                                {source.path}
                                {source.mappings > 0
                                  ? ` · ${t.extras.gfxHubMappedItems(source.mappings)}`
                                  : ""}
                                {source.unresolved > 0
                                  ? ` · ${t.extras.gfxHubUnresolved(source.unresolved)}`
                                  : ""}
                                {source.state ? ` · ${(t.extras.gfxHubSourceStates as Record<string, string>)[source.state] ?? source.state}` : ""}
                              </p>
                            ))}
                            {(pack.sources?.length ?? 0) > MAX_SOURCES && (
                              <p className="text-[11px] text-text-faint">
                                {t.extras.gfxHubMoreSources((pack.sources?.length ?? 0) - MAX_SOURCES)}
                              </p>
                            )}
                          </>
                        )}
                        <div className="flex flex-wrap gap-2 pt-0.5">
                          <Button
                            size="sm"
                            onClick={() =>
                              setOpenPack(openPack === pack.category ? null : pack.category)
                            }
                          >
                            {openPack === pack.category
                              ? t.extras.gfxHubHideDetails
                              : t.extras.gfxHubShowDetails}
                          </Button>
                          <Button size="sm" onClick={() => void copyDiagnostics(pack)}>
                            {copiedPack === pack.category
                              ? t.extras.gfxHubDiagnosticsCopied
                              : t.extras.gfxHubCopyDiagnostics}
                          </Button>
                        </div>
                      </div>
                    }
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

          {/* 1b. Folder layout + support / troubleshooting */}
          <Card>
            <div className="flex flex-wrap items-start justify-between gap-4">
              <div className="min-w-0 flex-1">
                <h2 className="card-title">{t.extras.layoutTitle}</h2>
                <p className="mt-1 text-text-soft">{t.extras.layoutIntro}</p>
              </div>
              <div className="flex items-center gap-2">
                {graphics?.graphicsDir && (
                  <OpenButton
                    label={t.extras.openFolder}
                    onClick={() => props.onOpenGraphicsFolder(graphics.graphicsDir!)}
                  />
                )}
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={noUserDir}
                  onClick={props.onFixGraphicsLayout}
                >
                  {t.extras.layoutFix}
                </Button>
              </div>
            </div>

            {layoutIssues.map((issue) => (
              <div key={issue.id} className="mt-2 flex flex-wrap items-center gap-2">
                <span className={issue.ok ? "text-positive" : "text-warning"}>
                  {issue.ok ? "\u2713" : "\u2715"}
                </span>
                <span className="text-[13px] font-medium text-text">
                  {(t.extras.layoutIssues as Record<string, string>)[issue.id] ?? issue.id}
                </span>
                <span
                  className="min-w-0 flex-1 truncate font-mono text-[11px] text-text-faint"
                  title={issue.path}
                >
                  {issue.path}
                </span>
              </div>
            ))}

            <div className="mt-3 rounded-button bg-surface-raised p-3 text-[12px] text-text-soft">
              <p className="font-medium text-text">{t.extras.helpTitle}</p>
              <ul className="mt-1 list-disc space-y-1 pl-4">
                <li>{t.extras.helpDisk}</li>
                <li>{t.extras.helpReload}</li>
                <li>{t.extras.helpConflicts}</li>
                <li>{t.extras.helpExternal}</li>
              </ul>
            </div>

            <Button
              size="sm"
              className="mt-3"
              onClick={() =>
                void (async () => {
                  const text = await props.onCopyDiagnostics();
                  try {
                    await navigator.clipboard.writeText(text);
                    setCopiedAll(true);
                  } catch {
                    // Clipboard can be unavailable; the report is also logged by the engine.
                  }
                })()
              }
            >
              {copiedAll ? t.extras.gfxHubDiagnosticsCopied : t.extras.copyFullDiagnostics}
            </Button>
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
