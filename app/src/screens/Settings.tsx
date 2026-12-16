import { useEffect, useState } from "react";
import { Action, Button, Card, OpenButton, Row, Select } from "../components/ui";
import { localeCodes, locales, useI18n } from "../i18n";
import { api } from "../lib/api";
import { BRAND } from "../lib/brand";
import { formatBytes } from "../lib/format";
import type { AppUpdate, FolderKind, FontStatus, Snapshot } from "../lib/types";

interface SettingsProps {
  snapshot: Snapshot | null;
  appUpdate: AppUpdate | null;
  checkingAppUpdate: boolean;
  appUpdateNote: "latest" | "failed" | null;
  onChangeGame: () => void;
  onChangeUser: () => void;
  onOpenFolder: (which: FolderKind) => void;
  onRestore: () => void;
  onVerify: () => void;
  onUninstall: () => void;
  onCheckAppUpdate: () => void;
  onAppUpdate: () => void;
}

export function Settings(props: SettingsProps) {
  const { t, lang, locale, setLocale } = useI18n();
  const { snapshot } = props;
  const [copiedMac, setCopiedMac] = useState(false);
  const hasSkinFiles =
    !!snapshot &&
    (snapshot.installedVersion !== null ||
      snapshot.skin === "current" ||
      snapshot.skin === "modified" ||
      snapshot.bundles.some((b) => b.status.kind === "installed" || b.status.kind === "olderRelease"));
  const busyGame = snapshot?.gameRunning ?? false;

  const [font, setFont] = useState<FontStatus | null>(null);
  const [fontChoice, setFontChoice] = useState("");
  const [alphabet, setAlphabet] = useState("auto");
  const [fontBusy, setFontBusy] = useState(false);

  useEffect(() => {
    void (async () => {
      try {
        const status = await (await api()).skinFontStatus();
        setFont(status);
        setFontChoice(status.active ?? "");
      } catch {
        // The card stays hidden when the engine cannot answer.
      }
    })();
  }, []);

  const applyFont = async () => {
    setFontBusy(true);
    try {
      // "auto" follows the interface language; the others let the user try
      // the Greek/Cyrillic fallback without changing the system language.
      const language =
        alphabet === "auto"
          ? navigator.language
          : alphabet === "greek"
            ? "el-GR"
            : alphabet === "cyrillic"
              ? "ru-RU"
              : "tr";
      const status = await (await api()).setSkinFont(fontChoice || null, language);
      setFont(status);
      setFontChoice(status.active ?? "");
    } finally {
      setFontBusy(false);
    }
  };

  const copyMacCmd = () => {
    void navigator.clipboard?.writeText(BRAND.macXattrCommand).then(() => {
      setCopiedMac(true);
      setTimeout(() => setCopiedMac(false), 2000);
    });
  };

  return (
    <div className="scroll-area min-h-0 flex-1 px-5 py-6 sm:px-8 md:px-10 md:py-8">
      <div className="mx-auto max-w-[760px]">
        <h1 className="title">{t.settings.title}</h1>

        <div className="mt-6 space-y-3">
          <Card>
            <h2 className="card-title">{t.settings.folders}</h2>
            <Row
              title={t.settings.gameFolder}
              detail={
                snapshot?.game
                  ? t.settings.gameDetail(t.stores[snapshot.game.store], snapshot.gameVersion)
                  : undefined
              }
              value={snapshot?.game?.root ?? t.common.notFound}
              actions={
                <>
                  {snapshot?.game && <OpenButton label={t.settings.openGameFolder} onClick={() => props.onOpenFolder("game")} />}
                  <Button size="sm" onClick={props.onChangeGame}>
                    {t.common.change}
                  </Button>
                </>
              }
            />
            <Row
              title={t.settings.userFolder}
              detail={t.settings.userDetail}
              value={snapshot?.userDir ?? t.common.notFound}
              actions={
                <>
                  {snapshot?.userDir && <OpenButton label={t.settings.openUserFolder} onClick={() => props.onOpenFolder("user")} />}
                  <Button size="sm" onClick={props.onChangeUser}>
                    {t.common.change}
                  </Button>
                </>
              }
            />
          </Card>

          <Card>
            <h2 className="card-title">{t.settings.backups}</h2>
            <Row
              title={t.settings.originalBundles}
              detail={
                snapshot && snapshot.backup.files > 0
                  ? t.settings.backupSize(snapshot.backup.files, formatBytes(snapshot.backup.bytes, lang))
                  : t.settings.nothingBackedUp
              }
              value={snapshot?.backup.path ?? ""}
              actions={<OpenButton label={t.settings.openBackupFolder} onClick={() => props.onOpenFolder("backups")} />}
            />
            <Action
              title={t.settings.restoreTitle}
              body={t.settings.restoreBody}
              button={
                <Button size="sm" disabled={!hasSkinFiles || busyGame} onClick={props.onRestore}>
                  {t.settings.restore}
                </Button>
              }
            />
            {snapshot?.game?.steamAppId && (
              <Action
                title={t.settings.verifyTitle}
                body={t.settings.verifyBody}
                button={
                  <Button size="sm" disabled={busyGame} onClick={props.onVerify}>
                    {t.settings.verify}
                  </Button>
                }
              />
            )}
            <Action
              title={t.settings.uninstallTitle}
              body={t.settings.uninstallBody}
              button={
                <Button size="sm" variant="danger" disabled={!hasSkinFiles || busyGame} onClick={props.onUninstall}>
                  {t.settings.uninstall}
                </Button>
              }
            />
            {busyGame && <p className="mt-3 text-[13px] text-warning">{t.settings.closeGame}</p>}
          </Card>

          {font && (
            <Card>
              <h2 className="card-title">{t.settings.fontTitle}</h2>
              <p className="mt-1 text-text-soft">{t.settings.fontIntro}</p>
              <div className="mt-3 flex flex-wrap items-center gap-3">
                <Select
                  label={t.settings.fontTitle}
                  value={fontChoice}
                  onChange={setFontChoice}
                  options={[
                    { value: "", label: t.settings.fontDefault },
                    ...font.available.map((option) => ({ value: option.file, label: option.label })),
                  ]}
                />
                <Select
                  label={t.settings.fontAlphabet}
                  value={alphabet}
                  onChange={setAlphabet}
                  options={[
                    { value: "auto", label: t.settings.fontAuto },
                    { value: "latin", label: t.settings.fontLatin },
                    { value: "greek", label: t.settings.fontGreek },
                    { value: "cyrillic", label: t.settings.fontCyrillic },
                  ]}
                />
                <Button
                  size="sm"
                  variant="primary"
                  disabled={fontBusy || fontChoice === (font.active ?? "")}
                  onClick={() => void applyFont()}
                >
                  {t.settings.fontApply}
                </Button>
              </div>
              <p className="mt-2 text-[12px] text-text-faint">
                {font.active
                  ? t.settings.fontActive(font.available.find((f) => f.file === font.active)?.label ?? font.active)
                  : t.settings.fontDefaultHint}
              </p>
            </Card>
          )}

          <Card>
            <h2 className="card-title">{t.settings.app}</h2>
            <Action
              title={t.settings.appTitle(snapshot?.appVersion ?? "")}
              body={
                props.appUpdate
                  ? t.settings.appAvailable(props.appUpdate.version)
                  : props.appUpdateNote === "latest"
                    ? t.settings.latestVersion
                    : props.appUpdateNote === "failed"
                      ? t.settings.checkFailed
                      : t.settings.appChecks
              }
              button={
                props.appUpdate ? (
                  <Button size="sm" variant="primary" onClick={props.onAppUpdate}>
                    {t.common.updateTheApp}
                  </Button>
                ) : (
                  <Button size="sm" disabled={props.checkingAppUpdate} onClick={props.onCheckAppUpdate}>
                    {props.checkingAppUpdate ? t.settings.checking : t.settings.checkForUpdates}
                  </Button>
                )
              }
            />
            <Action
              title={t.settings.language}
              body={t.settings.languageBody}
              button={
                <Select
                  label={t.settings.language}
                  value={locale}
                  onChange={setLocale}
                  options={localeCodes.map((code) => ({ value: code, label: locales[code].name, lang: locales[code].lang }))}
                />
              }
            />
            <Action
              title={t.settings.logs}
              body={t.settings.logsBody}
              button={
                <Button size="sm" onClick={() => props.onOpenFolder("logs")}>
                  {t.settings.openLogFolder}
                </Button>
              }
            />
            {snapshot?.platform === "mac" && (
              <Action
                title="macOS Gatekeeper"
                body={BRAND.macXattrCommand}
                button={
                  <Button size="sm" onClick={copyMacCmd}>
                    {copiedMac ? "Copied!" : "Copy"}
                  </Button>
                }
              />
            )}
            <p className="mt-4 border-t border-line pt-3 text-[12px] text-text-faint">
              {t.settings.privacy}
            </p>
          </Card>
        </div>
      </div>
    </div>
  );
}
