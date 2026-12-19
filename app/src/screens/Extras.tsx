import { useState } from "react";
import { StartupBoostCard } from "../components/StartupBoostCard";
import { Badge, Button, Card, Notice, OpenButton } from "../components/ui";
import { useI18n } from "../i18n";
import { formatBytes } from "../lib/format";
import type { CleanupReport, FixtureArtStatus, GraphicsSlotKind, GraphicsSlotStatus, Snapshot } from "../lib/types";

interface ExtrasProps {
  snapshot: Snapshot | null;
  slots: GraphicsSlotStatus[] | null;
  cleanupReport: CleanupReport | null;
  fixtureArt: FixtureArtStatus | null;
  togglingFixtureArt: boolean;
  onOpenLink: (url: string) => void;
  onChooseSlotFolder: (kind: GraphicsSlotKind) => void;
  onChooseSlotConfig: (kind: GraphicsSlotKind) => void;
  onChooseSlotRecovery: (kind: GraphicsSlotKind) => void;
  onClearSlot: (kind: GraphicsSlotKind) => void;
  onCleanup: () => void;
  onOpenSlotFolder: (path: string) => void;
  onToggleFixtureArt: (enabled: boolean) => void;
  onOpenCompetitionsFolder: () => void;
}

const SLOT_ORDER: GraphicsSlotKind[] = ["stadiumBg", "stadiumIn", "city", "trophy"];

const STATE_CLASS: Record<GraphicsSlotStatus["state"], string> = {
  empty: "bg-fill text-text-soft",
  ready: "bg-positive/15 text-positive",
  warning: "bg-warning/15 text-warning",
};

/** Manual graphics slots + fixture art + startup boost. Nothing is auto-scanned. */
export function Extras(props: ExtrasProps) {
  const { t, lang } = useI18n();
  const { snapshot, slots, fixtureArt } = props;
  const noUserDir = !!snapshot && !snapshot.userDir;
  const competitions = fixtureArt?.competitions ?? [];
  const [copiedPath, setCopiedPath] = useState<string | null>(null);

  const copyPath = async (value: string) => {
    try {
      await navigator.clipboard.writeText(value);
      setCopiedPath(value);
    } catch {
      // Clipboard can be unavailable; the path stays selectable.
    }
  };

  return (
    <div className="scroll-area min-h-0 flex-1 px-5 py-6 sm:px-8 md:px-10 md:py-8">
      <div className="mx-auto max-w-[840px]">
        <h1 className="title">{t.extras.title}</h1>

        <div className="mt-6 space-y-4">
          <Card>
            <h2 className="card-title">{t.extras.slotsTitle}</h2>
            <p className="mt-1 text-text-soft">{t.extras.slotsIntro}</p>

            {noUserDir && (
              <Notice tone="warning" title={t.extras.noUserDirTitle} className="mt-4">
                {t.extras.noUserDirBody}
              </Notice>
            )}

            <div className="mt-4 space-y-3">
              {SLOT_ORDER.map((kind) => {
                const slot = slots?.find((item) => item.kind === kind);
                const copy = t.extras.slots[kind];
                const state = slot?.state ?? "empty";
                const stateLabel =
                  state === "ready" ? t.extras.slotReady : state === "warning" ? t.extras.slotWarning : t.extras.slotEmpty;
                return (
                  <div key={kind} className="rounded-button border border-line bg-surface-raised p-4">
                    <div className="flex flex-wrap items-start justify-between gap-3">
                      <div className="min-w-0 flex-1">
                        <div className="flex flex-wrap items-center gap-2">
                          <h3 className="text-[14px] font-semibold text-text">{copy.title}</h3>
                          <Badge dot className={STATE_CLASS[state]}>
                            {stateLabel}
                          </Badge>
                        </div>
                        <p className="mt-1 text-[13px] text-text-soft">{copy.body}</p>
                        <p className="selectable mt-1 truncate font-mono text-[11px] text-text-faint" title={slot?.path ?? undefined}>
                          {slot?.path ?? t.extras.slotNoPath}
                        </p>
                        {slot?.configPath && (
                          <p className="selectable mt-1 truncate font-mono text-[10px] text-text-faint" title={slot.configPath}>
                            config: {slot.configPath}
                          </p>
                        )}
                        {slot?.recoveryConfigPath && (
                          <p className="selectable mt-1 truncate font-mono text-[10px] text-text-faint" title={slot.recoveryConfigPath}>
                            recovery: {slot.recoveryConfigPath}
                          </p>
                        )}
                        <p className="mt-1 text-[11px] text-text-faint">
                          {t.extras.slotMapped(slot?.mapped ?? 0)}
                          {` · ${t.extras.slotUnresolved(slot?.unresolved ?? 0)}`}
                          {` · ${t.extras.slotConflicts(slot?.conflicting ?? 0)}`}
                          {(slot?.nativeBackgrounds ?? 0) > 0
                            ? ` · ${t.extras.slotNativeBackgrounds(slot!.nativeBackgrounds)}`
                            : ""}
                        </p>
                        {slot?.path && slot.linkRoot && (
                          <details className="mt-1">
                            <summary className="cursor-pointer text-[11px] text-text-faint">
                              {t.extras.slotDetails}
                            </summary>
                            <div className="mt-1 flex items-center gap-2">
                              <p
                                className="selectable min-w-0 flex-1 truncate font-mono text-[10px] text-text-faint"
                                title={slot.linkRoot}
                              >
                                {slot.linkRoot}
                              </p>
                              <Button size="sm" variant="ghost" onClick={() => void copyPath(slot.linkRoot!)}>
                                {copiedPath === slot.linkRoot ? t.extras.slotCopied : t.extras.slotCopyPath}
                              </Button>
                            </div>
                          </details>
                        )}
                        {slot?.fallback && slot?.path && (
                          <p className="mt-2 text-[12px] text-text-faint">{t.extras.slotFallbackWarning}</p>
                        )}
                        {slot?.recoveryConfigPath && (
                          <p className="mt-1 text-[12px] text-text-soft">{t.extras.slotRecoveryReady}</p>
                        )}
                        {slot?.kind === "trophy" && (slot?.unresolved ?? 0) > 0 && (
                          <p className="mt-1 text-[12px] text-text-faint">
                            {t.extras.slotUnresolvedKept(slot.unresolved)}
                          </p>
                        )}
                        {slot?.message && slot.state === "warning" && slot.kind !== "trophy" && (
                          <p className="mt-1 text-[12px] text-warning">{slot.message}</p>
                        )}
                        {slot?.duplicateStadiumConfig && (
                          <p className="mt-1 text-[12px] text-warning">{t.extras.slotDuplicateConfig}</p>
                        )}
                      </div>
                      <div className="flex flex-wrap items-center gap-2">
                        {slot?.path && <OpenButton label={t.extras.openFolder} onClick={() => props.onOpenSlotFolder(slot.path!)} />}
                        {kind === "trophy" ? (
                          <Button size="sm" disabled={noUserDir} onClick={() => props.onChooseSlotFolder(kind)}>
                            {t.extras.slotChooseFolder}
                          </Button>
                        ) : (
                          <>
                            <Button
                              size="sm"
                              disabled={noUserDir || slot?.duplicateStadiumConfig}
                              onClick={() => props.onChooseSlotConfig(kind)}
                            >
                              {t.extras.slotChooseConfig}
                            </Button>
                            <Button size="sm" disabled={noUserDir} onClick={() => props.onChooseSlotRecovery(kind)}>
                              {t.extras.slotChooseRecovery}
                            </Button>
                          </>
                        )}
                        {slot?.path && (
                          <Button size="sm" variant="danger" onClick={() => props.onClearSlot(kind)}>
                            {t.extras.slotClear}
                          </Button>
                        )}
                      </div>
                    </div>
                  </div>
                );
              })}
            </div>

            <p className="mt-4 text-[12px] text-text-faint">{t.extras.slotReloadHint}</p>
          </Card>

          <Card>
            <div className="flex flex-wrap items-start justify-between gap-4">
              <div className="min-w-0 flex-1">
                <h2 className="card-title">{t.extras.cleanupTitle}</h2>
                <p className="mt-1 text-text-soft">{t.extras.cleanupIntro}</p>
              </div>
              <Button size="sm" disabled={noUserDir} onClick={props.onCleanup}>
                {t.extras.cleanupButton}
              </Button>
            </div>
            {props.cleanupReport && (
              <p className="mt-3 rounded-button bg-surface-raised p-3 text-[12px] text-text-soft">
                {t.extras.cleanupReport(
                  props.cleanupReport.exeBackupsRemoved,
                  props.cleanupReport.linkArchivesRemoved,
                  props.cleanupReport.linkFarmsRemoved,
                  props.cleanupReport.legacyStateFieldsCleared,
                  props.cleanupReport.slotEntriesCleared,
                  formatBytes(props.cleanupReport.bytesFreed, lang),
                  props.cleanupReport.failed,
                )}
              </p>
            )}
          </Card>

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

          <StartupBoostCard />
        </div>
      </div>
    </div>
  );
}
