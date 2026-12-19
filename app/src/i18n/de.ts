import type { Strings } from "./en";

const n = (value: number) => value.toLocaleString("de");

const de: Strings = {
  nav: {
    sections: "Bereiche",
    home: "Start",
    themes: "Designs",
    changelog: "Änderungen",
    extras: "Extras",
    guide: "Anleitung",
    settings: "Einstellungen",
    minimise: "Minimieren",
    maximise: "Maximieren",
    restore: "Wiederherstellen",
    close: "Schließen",
  },

  common: {
    cancel: "Abbrechen",
    done: "Fertig",
    checkAgain: "Erneut prüfen",
    tryAgain: "Erneut versuchen",
    change: "Ändern",
    chooseFolder: "Ordner wählen",
    notFound: "Nicht gefunden",
    unknown: "Unbekannt",
    none: "Keine",
    dismiss: "Ausblenden",
    verifyGameFiles: "Spieldateien prüfen",
    updateTheApp: "App aktualisieren",
    openManualSteps: "Manuelle Schritte öffnen",
    or: (items: string[]) =>
      items.length < 2 ? items.join("") : `${items.slice(0, -1).join(", ")} oder ${items[items.length - 1]}`,
  },

  stores: {
    steam: "Steam",
    epic: "Epic Games",
    gamePass: "Game Pass",
    manual: "Von dir gewählt",
  },

  tasks: {
    install: "Hollyman Skin wird installiert",
    restore: "Original-Bundles werden wiederhergestellt",
    uninstall: "Hollyman Skin wird deinstalliert",
    appUpdate: "Hollyman Skin Companion wird aktualisiert",
    trophies: "Pokale werden eingerichtet",
    trophyUndo: "Pokal-Einrichtung wird rückgängig gemacht",
  },

  progress: {
    gettingReady: "Wird vorbereitet",
    cancelling: "Wird abgebrochen",
    details: "Details",
    hideDetails: "Details ausblenden",
    almostDone: "Fast fertig. Lass die App geöffnet.",
    nothingLogged: "Noch nichts protokolliert.",
    downloadingApp: "App wird heruntergeladen",
    restarting: "Wird neu gestartet",
    steps: {
      checking: "Spieldateien werden geprüft",
      downloading: "Wird heruntergeladen",
      backingUp: "Original-Bundles werden gesichert",
      staging: "Dateien werden vorbereitet",
      swapping: "Wird installiert",
      finishing: "Wird abgeschlossen",
      restoring: "Original-Bundles werden wiederhergestellt",
      copying: "Pokalbilder werden kopiert",
      configuring: "Pokale werden eingerichtet",
    },
  },

  home: {
    checking: "Deine Spieldateien werden geprüft",
    yourLauncher: "deinem Launcher",
    installAnyway: "Trotzdem installieren",
    viewChangelog: "Änderungsprotokoll ansehen",
    failed: "Das hat nicht geklappt",
    restartAsAdmin: "Als Administrator neu starten",
    howToVerify: "So prüfst du die Spieldateien",

    installFromZip: "Aus ZIP installieren",
    facts: {
      installed: "Installiert",
      latest: "Aktuell",
      gameVersion: "Spielversion",
      game: "Spiel",
      gameFrom: (store: string) => `Spiel, ${store}`,
      latestOn: (version: string, date: string) => `${version}, ${date}`,
    },

    notInstalled: {
      status: "Nicht installiert",
      headline: (version: string) => `Hollyman Skin ${version} installieren`,
      body: (size: string) =>
        `Lädt ${size} herunter. Die Original-Bundles deines Spiels werden vorher gesichert, und ein Klick stellt sie wieder her.`,
      button: "Installieren",
    },
    updateAvailable: {
      status: "Update verfügbar",
      headline: (version: string) => `Hollyman Skin ${version} ist bereit`,
      body: (size: string) => `Lädt ${size} herunter. Nur die geänderten Dateien werden ersetzt.`,
      button: (version: string) => `Auf ${version} aktualisieren`,
    },
    repair: {
      status: "Reparatur nötig",
      headline: "Einige Dateien haben sich geändert",
      body: (count: number, version: string, size: string) =>
        count === 1
          ? `${n(count)} Element passt nicht mehr zu Hollyman Skin ${version}. Die Reparatur lädt ${size} herunter und bringt es wieder in Ordnung.`
          : `${n(count)} Elemente passen nicht mehr zu Hollyman Skin ${version}. Die Reparatur lädt ${size} herunter und bringt sie wieder in Ordnung.`,
      button: "Reparieren",
    },
    upToDate: {
      status: "Aktuell",
      headline: (version: string) => `Hollyman Skin ${version} ist installiert`,
      body: "Öffne Football Manager 27, geh in die Einstellungen und wähle Hollyman Skin als Skin.",
      button: "Aktuell",
    },
    missingFiles: {
      status: "Spieldateien fehlen",
      headline: "Einige Spieldateien fehlen",
      body: (count: number, fix: string) =>
        count === 1
          ? `${n(count)} Bundle wurde im Spielordner nicht gefunden. ${fix} und wähle danach „Erneut prüfen“.`
          : `${n(count)} Bundles wurden im Spielordner nicht gefunden. ${fix} und wähle danach „Erneut prüfen“.`,
      fixSteam: "Prüfe die Spieldateien mit Steam",
      fixLauncher: (launcher: string) => `Prüfe oder repariere das Spiel in ${launcher}`,
    },
    filesChanged: {
      status: "Spieldateien geändert",
      headline: "Einige Spieldateien passen nicht",
      body: (gameVersion: string, version: string, count: number, launcher: string) =>
        count === 1
          ? `Dein Spiel ist auf ${gameVersion}, was Hollyman Skin ${version} unterstützt, aber ${n(count)} Bundle ist nicht das Original des Spiels. Vielleicht hat eine andere Mod es geändert. Prüfe die Spieldateien in ${launcher} und wähle danach „Erneut prüfen“.`
          : `Dein Spiel ist auf ${gameVersion}, was Hollyman Skin ${version} unterstützt, aber ${n(count)} Bundles sind nicht die Originale des Spiels. Vielleicht hat eine andere Mod sie geändert. Prüfe die Spieldateien in ${launcher} und wähle danach „Erneut prüfen“.`,
    },
    waiting: {
      status: "Warte auf ein Hollyman-Update",
      headline: (gameVersion: string) => `Football Manager ist jetzt auf ${gameVersion}`,
      body: (version: string, builds: string, gameVersion: string) =>
        `Hollyman Skin ${version} wurde für ${builds} gebaut, und seine Bundles brauchen eine neue Version für ${gameVersion}. Der Skin-Ordner funktioniert in der Zwischenzeit weiter, und diese App bietet dir das Update an, sobald es erscheint.`,
      headlineUnknown: "Das Spiel wurde aktualisiert",
      bodyUnknown:
        "Die Bundles von Hollyman Skin brauchen eine neue Version für diese Spielversion. Der Skin-Ordner funktioniert in der Zwischenzeit weiter, und diese App bietet dir das Update an, sobald es erscheint.",
    },
    gameTooOld: {
      status: "Spielupdate nötig",
      headline: (builds: string) => `Aktualisiere Football Manager auf ${builds}`,
      body: (gameVersion: string, version: string, builds: string, launcher: string) =>
        `Dein Spiel ist auf ${gameVersion}. Hollyman Skin ${version} braucht ${builds} und funktioniert nicht mit älteren Versionen, deshalb kann es noch nicht installiert werden. Aktualisiere das Spiel in ${launcher} und wähle danach „Erneut prüfen“.`,
    },
    noManifest: {
      status: "Offline",
      headline: "Versionsinformationen nicht verfügbar",
      body: "Prüfe deine Verbindung und versuche es erneut.",
    },
    appUpdateRequired: {
      status: "App-Update nötig",
      headline: "Aktualisiere zuerst Hollyman Skin Companion",
      body: (version: string, minApp: string, running: string) =>
        `Hollyman Skin ${version} braucht Hollyman Skin Companion ${minApp} oder neuer. Du hast ${running}.`,
      button: (version: string) => `App auf ${version} aktualisieren`,
    },
    platformNotReleased: {
      status: "Noch nicht verfügbar",
      headlineMac: "Noch keine macOS-Bundles",
      headlineWin: "Noch keine Windows-Bundles",
      body: (version: string) =>
        `Hollyman Skin ${version} wurde für diese Plattform noch nicht veröffentlicht. Prüfe nach der nächsten Version erneut.`,
    },

    gameRunning: {
      title: "Football Manager 27 läuft",
      body: "Schließe das Spiel vor der Installation. Dateien können nicht ersetzt werden, solange es geöffnet ist.",
    },
    recovered: {
      title: "Eine frühere Installation wurde nicht abgeschlossen",
      body: "Die Originaldateien wurden zurückgelegt, das Spiel ist also wie vorher. Du kannst neu beginnen.",
    },
    gamePass: {
      title: "Das sieht nach einer Game-Pass-Installation aus",
      body: "Der Game Pass sperrt den Spielordner oft. Wenn die Installation nicht hineinschreiben kann, nimm die manuellen Schritte.",
    },
    devCopy:
      "Der Skin-Ordner ist eine Git-Arbeitskopie. Die App lässt ihn deshalb in Ruhe und verwaltet nur die Bundles.",
    stale: "Du bist offline. Das sind die letzten Versionsinformationen, die die App gespeichert hat.",
    appUpdate: (version: string) => `Hollyman Skin Companion ${version} ist verfügbar`,

    untested: {
      title: (gameVersion: string) => `Nicht mit Football Manager ${gameVersion} getestet`,
      release: (version: string, builds: string) =>
        `Hollyman Skin ${version} wurde für Football Manager ${builds} gebaut.`,
      installed:
        "Die installierten Dateien passen noch, der Skin funktioniert also vielleicht so, wie er ist. Wenn Bildschirme falsch aussehen, stelle in den Einstellungen die Originaldateien wieder her und warte auf die nächste Hollyman-Version.",
      notInstalled:
        "Die Spieldateien, die es ersetzt, sind in deiner Version gleich. Es lässt sich also installieren, wurde damit aber nicht getestet. Wenn Bildschirme falsch aussehen, stellt ein Klick in den Einstellungen die Originale wieder her.",
    },
  },

  firstRun: {
    title: "Finde dein Spiel",
    several:
      "Es wurde mehr als eine Installation von Football Manager 27 gefunden. Wähle die, in die Hollyman Skin installiert werden soll.",
    notFound:
      "Football Manager 27 wurde an den üblichen Orten nicht gefunden. Wähle den Ordner, in dem es installiert ist.",
    oneMore: "Das Spiel wurde gefunden. Ein Ordner fehlt noch.",
    gameFolder: "Spielordner",
    useThis: "Diesen nehmen",
    pickMac: "Wähle die App Football Manager 27 oder den Ordner, in dem sie liegt.",
    pickWin:
      "Wähle den Ordner, in dem fm.exe liegt. In Steam: Verwalten, dann Lokale Dateien durchsuchen.",
    userFolder: "Benutzerdatenordner",
    userHelp:
      "Das ist der Ordner mit deinen Spielständen, Skins und Grafiken. Wenn du das Spiel noch nicht gestartet hast, starte es einmal, damit der Ordner angelegt wird.",
  },

  changelog: {
    title: "Änderungsprotokoll",
    openOnGitHub: "Version auf GitHub öffnen",
    emptyTitle: "Noch keine Versionshinweise",
    emptyBody:
      "Versionshinweise erscheinen hier, sobald die App die Informationen zur neuesten Version geladen hat.",
    installed: "Installiert",
    latest: "Aktuell",
  },

  extras: {
    title: "Extras",
    slotsTitle: "Grafik-Slots",
    slotsIntro: "Wähle jeden Ordner selbst. Ohne Auswahl wird nichts gescannt.",
    slots: {
      stadiumBg: { title: "Stadion-Hintergründe", body: "Außenansicht des Stadions für FEA TV und die Club-Übersicht." },
      stadiumIn: { title: "Stadion-Innenansicht", body: "Innenaufnahme des Stadions, nach Verein und Stadion-ID zugeordnet." },
      city: { title: "Stadtbilder", body: "Stadtfoto des Vereins für die Stadtkarte der Übersicht." },
      trophy: { title: "Pokale", body: "Pokalpaket mit Wettbewerbsbildern." },
    },
    slotReady: "Bereit",
    slotWarning: "Aufmerksamkeit nötig",
    slotEmpty: "Nicht gewählt",
    slotNoPath: "Noch kein Ordner gewählt.",
    slotMapped: (count: number) => `${n(count)} zugeordnet`,
    slotUnresolved: (count: number) => `${n(count)} unaufgelöst`,
    slotConflicts: (count: number) => `konkurrierende Pakete: ${count}`,
    slotNativeBackgrounds: (count: number) => `${n(count)} native Hintergrund-Einträge behalten`,
    slotChooseFolder: "Ordner wählen",
    slotChooseConfig: "config.xml wählen",
    slotChooseRecovery: "Wiederherstellungs-Config wählen",
    slotRecoveryReady: "Wiederherstellungs-Config bereit - wird nur ohne Hollyman-Sicherung verwendet.",
    slotClear: "Entfernen",
    slotFallbackWarning: "Zwischenlinks liegen in einem externen Ordner. Für Fotos im Spiel das Paket in graphics behalten.",
    slotDetails: "Details",
    slotCopyPath: "Pfad kopieren",
    slotCopied: "Kopiert",
    slotDuplicateConfig: "Diese config.xml ist bereits im anderen Stadion-Slot ausgewählt.",
    slotUnresolvedKept: (count: number) =>
      `${n(count)} Bild(er) konnten keinem Wettbewerb zugeordnet werden. Die Dateien wurden nicht gelöscht, nur gemeldet.`,
    slotReloadHint: "Nach einer Änderung in FM27: Cache leeren → Skin neu laden.",
    cleanupTitle: "Reste alter Versionen",
    cleanupIntro: "Entfernt alte Companion-Sicherungen, Link-Archive und nicht mehr genutzte Link-Ordner. Grafikpakete und die aktuelle Version bleiben.",
    cleanupButton: "Alte Reste bereinigen",
    cleanupReport: (exe: number, archives: number, links: number, fields: number, entries: number, bytes: string, failed: number) =>
      `${exe} EXE-Sicherung(en), ${archives} Link-Archiv(e) und ${links} Link-Ordner entfernt; ${fields} State-Feld(er) und ${entries} Slot-Eintrag/Einträge bereinigt; ${bytes} freigegeben${failed ? `; ${failed} Element(e) fehlgeschlagen` : ""}.`,
    trophies: "Pokale",
    intro:
      "Mit einem Pokalpaket zeigt Hollyman Skin bei jedem Wettbewerb dessen eigenen Pokal. Ohne Paket zeigt es einen mitgelieferten Pokal.",
    noUserDirTitle: "Der Benutzerdatenordner ist noch nicht bekannt",
    noUserDirBody:
      "Pokale kommen in seinen Ordner graphics. Wähle zuerst den Benutzerdatenordner in den Einstellungen.",
    yourPack: "Dein Pokalpaket",
    openFolder: "Pokalordner öffnen",
    undo: "Rückgängig",
    setUp: "Einrichten",
    noPack: "Noch kein Pokalpaket. Folge den Schritten unten, um eines hinzuzufügen.",
    badNameTitle: "Ein Ordner namens trophies funktioniert im Spiel nicht",
    badNameBody:
      "Football Manager 27 zeigt keine Pokale aus einem Ordner mit diesem Namen. Schließe das Spiel und benenne den Ordner in trophy um, oder installiere das Paket unten erneut und entferne den alten Ordner.",
    updatePack: "Paket aktualisieren oder ersetzen",
    addPack: "Paket hinzufügen",
    downloadPack: "Das Trophies Megapack von sortitoutsi herunterladen",
    recommended: "Empfohlen",
    otherPacks:
      "Andere Pakete funktionieren auch, wenn ihre Bilder nach Wettbewerbs-ID benannt oder in einer config.xml zugeordnet sind.",
    getPack: "Paket holen",
    installZip: "ZIP installieren",
    installZipBody: "Die Bilder werden nach graphics/trophy kopiert, umbenannt und für Hollyman Skin zugeordnet.",
    chooseZip: "ZIP wählen",
    ownFolder: "Hast du ein Paket selbst entpackt oder schon einen Pokalordner in graphics?",
    useFolder: "Ordner verwenden",
    states: {
      ready: "Bereit",
      needsSetup: "Einrichtung nötig",
      empty: "Leer",
      missing: "Nicht installiert",
    },
    noImages: "Keine Pokalbilder gefunden",
    trophyCount: (count: number) => `${n(count)} ${count === 1 ? "Pokal" : "Pokale"}`,
    unmatched: (count: number) => `${n(count)} nicht zugeordnet`,
    stadiumsTitle: "FEA TV Stadion-Hintergründe",
    stadiumsIntro:
      "Zeigt das echte Stadion des jeweiligen Spielorts im FEA TV auf Portal- und Kalenderseiten. Konfiguriert graphics/Stadium/config.xml automatisch.",
    stadiumsYourPack: "Dein Stadionpaket",
    stadiumsNoPack:
      "Noch kein Stadionpaket in graphics/Stadium gefunden. Lade unten ein Paket herunter oder wähle einen vorhandenen Ordner.",
    stadiumsDownloadTitle: "Das sortitoutsi Backgrounds Megapack herunterladen",
    stadiumsDownloadBody:
      "Funktioniert automatisch mit sortitoutsi Backgrounds Megapack (Club-IDs) und Stadion-ID-Paketen (stadium_<ID>.jpg).",
    stadiumsOwnFolder: "Hast du dein Stadionpaket bereits in einem anderen Ordner in graphics?",
    stadiumsOpenFolder: "Stadionordner öffnen",
    stadiumsStats: (clubs: number, images: number) => `${n(clubs)} Vereine zugeordnet · ${n(images)} Bilder`,
    stadiumsDoneTitle: (clubs: number) => `${n(clubs)} Vereinsstadien eingerichtet`,
    stadiumsDoneBody: "config.xml wurde für FEA TV aktualisiert. Starte FM27 neu, um die Stadien zu sehen.",
    stadiumsUndoTitle: "Stadion-Konfiguration zurückgesetzt",
    stadiumsUndoBody: "Die ursprüngliche config.xml wurde wiederhergestellt.",
    stadiumsPicker: "Stadion-Ordner auswählen",
    startupTitle: "Schnellerer Start",
    startupIntro:
      "Überspringt das Warten auf das Startvideo und die Verzögerung des Fotosensibilitätshinweises. Die Originaldatei des Spiels wird gesichert und lässt sich mit einem Klick wiederherstellen.",
    startupEnable: "Aktivieren",
    startupRestore: "Wiederherstellen",
    startupOn: "An",
    startupOff: "Aus",
    gfxHubTitle: "All-in-One Grafik-Manager",
    gfxHubIntro:
      "Scannt deinen FM27-Ordner graphics automatisch nach Gesichtern, 2D-Trikots, Stadien, Städten und Pokalen, konfiguriert config.xml und bietet Direktlinks zu sortitoutsi.net.",
    gfxHubAutoSetup: "Alle scannen & einrichten",
    gfxHubShowDetails: "Details anzeigen",
    gfxHubHideDetails: "Details ausblenden",
    gfxHubSources: (n: number) => `${n} Quellordner`,
    gfxHubConflicts: (n: number) => `${n} Konfliktpaket(e)`,
    gfxHubUnresolved: (n: number) => `${n} nicht aufgelöste Bilder`,
    gfxHubCentralOwner: "Zentraler Besitzer",
    gfxHubMappedItems: (n: number) => `${n} zugeordnet`,
    gfxHubMoreSources: (n: number) => `+${n} weitere Ordner - vollständige Liste über „Diagnose kopieren“`,
    layoutTitle: "Ordnerstruktur & Support",
    layoutIntro: "Prüft, wo die Grafikordner liegen, und kopiert einen vollständigen Diagnosebericht, wenn im Spiel etwas fehlt.",
    layoutFix: "Struktur reparieren",
    copyFullDiagnostics: "Vollständige Diagnose kopieren",
    helpTitle: "Häufige Probleme",
    helpDisk: "os error 112 / \"kein Speicherplatz\": Platz auf dem Laufwerk der Grafikordner freigeben und erneut automatisch scannen.",
    helpReload: "Fotos fehlen im Spiel: FM schließen, Alles scannen & einrichten ausführen und dann unter FM Einstellungen > Oberfläche den Skin neu laden.",
    helpConflicts: "Mehrere Pakete: Nur der Besitzer liefert einen Slot; die übrigen erscheinen als Konflikte in den Details.",
    helpExternal:
      "Stadion- und Stadtordner außerhalb von graphics werden vor Ort verwendet: config.xml bestimmt die Pfade, und nur die zugeordneten Fotos werden in den zentralen Ordner verknüpft, sodass ein Paket nie doppelt kopiert wird.",
    gfxHubSourceStates: {
      ready: "Bereit",
      superseded: "Vom Besitzer ersetzt",
      needsSetup: "Einrichtung nötig",
      missing: "Fehlt",
      empty: "Leer",
      external: "Externer Ordner (wird vor Ort verwendet)",
    },
    layoutIssues: {
      graphicsFolder: "Grafikordner gefunden",
      nestedGraphics: "Ein graphics-Ordner liegt in graphics",
      stadiumLinks: "Stadion-Linkordner ist flach",
      cityLinks: "Stadt-Linkordner ist flach",
      stadiumLinksConfig: "Stadion-Link-Config ist lesbar",
      cityLinksConfig: "Stadt-Link-Config ist lesbar",
    },
    gfxHubCopyDiagnostics: "Diagnose kopieren",
    gfxHubDiagnosticsCopied: "Kopiert",
    gfxHubAutoDoneTitle: "Grafik-Scan abgeschlossen",
    gfxHubAutoDoneBody: (count: number) =>
      count > 0
        ? `${n(count)} Paket(e) automatisch eingerichtet. Starte FM27 neu.`
        : "Alle erkannten Grafikpakete sind bereits einsatzbereit.",
    gfxHubInstallDoneTitle: "Grafikpaket installiert",
    gfxHubInstallDoneBody: (files: number) => `${n(files)} Datei(en) entpackt und config.xml aktualisiert.`,
    gfxHubItems: (items: number, folders: number) => `${n(items)} zugeordnet · ${n(folders)} Ordner`,
    gfxHubCategories: {
      faces: "Spielergesichter (Taktik & Profile)",
      kits: "2D-Trikots (Heim / Auswärts / Ausweich)",
      stadiums: "Stadion-Hintergründe",
      cities: "Städtebilder",
      trophies: "Wettbewerbs-Pokale",
    },
  },

  guide: {
    title: "Update- und Bedienungsanleitung",
    intro: "Dieselbe Anleitung wie docs/UPDATE-BOOKLET.md, direkt in der App. Sie wird mit README.md und beiden Changelogs synchron gehalten.",
    version: "2.0.0-alpha.18",
    updated: "Aktualisiert am 18. Dezember 2026",
    sections: {
      updates: {
        title: "1. Neu in diesem Update",
        items: [
          {
            title: "Stadion- und Stadtpakete von jedem Ordner oder Laufwerk",
            body: "Ein außerhalb von graphics gewählter Ordner wird dort verwendet, wo er liegt. Companion richtet seine config.xml ein (das Original bleibt als config.xml.hollyman-backup) und verknüpft nur die zugeordneten Fotos in den zentralen Ordner; das Paket wird nie doppelt kopiert. Auf demselben Laufwerk sind das Hardlinks; auf einem anderen Laufwerk kann Windows keine Hardlinks anlegen, dann werden nur die zugeordneten Fotos kopiert.",
          },
          {
            title: "config.xml bestimmt die Pfade",
            body: "Stamm- und verschachtelte configs unter graphics werden gelesen. from= passt unabhängig von Groß-/Kleinschreibung, mit oder ohne Dateiendung und mit \\ oder /. to= versteht pictures/team|club|stadium/<id>/... ; Megapacks und eigene configs werden über die FM27-ID zugeordnet, ohne Bilder umzubenennen.",
          },
          {
            title: "Ein Paket bleibt einfach",
            body: "Gibt es nur ein Stadion- oder Stadtpaket in graphics und keinen externen Ordner, besitzt dessen eigene config.xml den Slot und es wird kein Link-Ordner angelegt. Ein zweites Paket oder ein externer Ordner bringt den zusammengeführten Link-Ordner zurück.",
          },
          {
            title: "Keine Dateinamen-Konflikte mehr",
            body: "Link-Bilder heißen hmstad_<id> / hmcity_<id> und teilen sich damit keinen Stamm mehr miteinander oder mit Logo-/Gesichtspaketen. FM27 indexiert Grafiken nach dem Stamm und verwirft kollidierende; dadurch konnte eine Karte das Standardtrikot zeichnen.",
          },
          {
            title: "Kartenbilder",
            body: "Die Stadion- und Stadtkarten der Club Overview, FEA TV sowie der Kalender-/Spielplan-Bildschirm zeigen die echten Fotos. In der Fenerbahçe-Übersicht geprüft.",
          },
          {
            title: "Neue Skin- und Update-Hinweise",
            body: "Ein neuer Vereins-Skin wird einmal in Ihrer Sprache gemeldet; eine neue Companion-Version öffnet ein schließbares Popup auf Home. Nach dem Schließen erscheint es für dieselbe Version nicht wieder; die nächste Version meldet sich erneut.",
          },
          {
            title: "Braga- und Vitória-Hintergründe zurückgesetzt",
            body: "Die beiden Vereinshintergründe sind wieder auf dem zuvor veröffentlichten alpha.11-Stand, nachdem Football Manager auf dem Startbildschirm nicht mehr reagierte. Companion-Hinweis und Update-Popup bleiben unverändert.",
          },
          {
            title: "ASF-kompatible Stadion- und Stadtkanäle",
            body: "Stadion-Configs mit continent/<Club> und Stadt-Configs mit nation/<Club> werden jetzt auf Hollymans hmstadium / hmcity übertragen. Die alternative Stadionansicht (person/<Club>) nutzt ebenfalls hmstadium, sodass Gesichtspakete unberührt bleiben. Originale Config-Einträge werden behalten und gesichert.",
          },
          {
            title: "Manuelle Grafik-Slots",
            body: "Stadion- und Stadtkarten akzeptieren jetzt nur noch eine config.xml. Wähle die config deines Pakets, prüfe mapped / unresolved / konkurrierende Pakete und nutze dann in FM27 Cache leeren und Skin neu laden. Alte Companion-Sicherungen, Link-Archive und ungenutzte Link-Ordner werden automatisch bereinigt; beim Deinstallieren können deine Grafik-Configs wiederhergestellt werden.",
          },
        ],
      },
      updating: {
        title: "2. Aktualisierung einer älteren Version",
        steps: [
          "Spiel speichern, dann FM27 und Hollyman Skin Companion schließen.",
          "Den 2.0.0-alpha.18 Companion (Setup oder Portable) und das aktuelle Skin-Paket herunterladen.",
          "Den neuen Companion über den alten installieren; die alte EXE bei Bedarf als .bak behalten.",
          "Companion öffnen und Install klicken, wenn der Skin älter als die App ist.",
          "Extras → Auto-Scan & Configure All ausführen und warten.",
          "FM27 öffnen: Einstellungen → Zurücksetzen → Cache leeren.",
          "Einstellungen → Oberfläche → Skin neu laden (auch unter Detailliert → Audio & Visuals). FM bei Bedarf einmal neu starten.",
          "Club-Overview-Karten, FEA TV und Kalender/Spielplan prüfen.",
        ],
        after: "Nachdem die Grafiken sichtbar sind, kann der Cache wieder aktiviert werden. Bei neuen Grafiken die Schritte Cache leeren und Skin neu laden wiederholen.",
      },
      backups: {
        title: "3. Sicherungen und Zurücksetzen",
        items: [
          {
            title: "config.xml.hollyman-backup",
            body: "Liegt neben jeder von Companion geänderten config und enthält den Originaltext.",
          },
          {
            title: "Hollyman Stadium Links / Hollyman City Links",
            body: "Zentrale Ordner mit config.xml, team/-Links, links.tsv (Herkunftspaket jedes Fotos) und hm-tv-fallback.jpg.",
          },
          {
            title: "Companion-.bak-Dateien",
            body: "hollyman-companion.exe.bak-... unter %LOCALAPPDATA%\\Hollyman Skin Companion.",
          },
          {
            title: "Spiel-Bundle-Sicherungen",
            body: "Unter backups\\<platform>, nach SHA-256 benannt und in state.json erfasst.",
          },
        ],
        steps: [
          "FM27 und Companion schließen.",
          "config.xml.hollyman-backup in den Stadion- und Stadtpaketen über config.xml kopieren.",
          "Um einen Link-Ordner wieder zum Besitzer zu machen, seine eigene config.xml.hollyman-backup wiederherstellen.",
          "Um einen externen Ordner zu entfernen, externalStadiumDirs / externalCityDirs aus state.json löschen.",
          "Die gewünschte hollyman-companion.exe.bak-... über hollyman-companion.exe kopieren.",
          "FM27 öffnen und Cache leeren → Skin neu laden wiederholen.",
        ],
      },
    },
    future: {
      title: "Für künftige Versionen",
      body: "Jede Version aktualisiert diese drei Abschnitte in allen 7 Sprachen zusammen mit docs/UPDATE-BOOKLET.md, README.md und beiden Changelogs. Die Reihenfolge der Abschnitte ändert sich nie.",
    },
  },

  settings: {
    title: "Einstellungen",
    fontTitle: "Schrift",
    fontAlphabet: "Alphabet",
    fontAuto: "Automatisch",
    fontLatin: "Lateinisch",
    fontGreek: "Griechisch",
    fontCyrillic: "Kyrillisch",
    fontIntro: "Ändert die Schrift von Hollymans eigenen Karten und Panels. Der Text des Spiels bleibt gleich.",
    fontDefault: "Spielschrift",
    fontApply: "Anwenden",
    fontActive: (name: string) => `Aktiv: ${name}`,
    fontDefaultHint: "Die Schrift des Spiels wird verwendet.",
    folders: "Ordner",
    gameFolder: "Spielordner",
    gameDetail: (store: string, version: string | null) => (version ? `${store}, Version ${version}` : store),
    openGameFolder: "Spielordner öffnen",
    userFolder: "Benutzerdatenordner",
    userDetail: "Hollyman Skin kommt in seinen Ordner skins",
    openUserFolder: "Benutzerdatenordner öffnen",
    backups: "Sicherungen",
    originalBundles: "Original-Bundles",
    backupSize: (files: number, size: string) => `${n(files)} ${files === 1 ? "Datei" : "Dateien"}, ${size}`,
    nothingBackedUp: "Noch nichts gesichert",
    openBackupFolder: "Sicherungsordner öffnen",
    restoreTitle: "Original-Bundles wiederherstellen",
    restoreBody:
      "Legt die eigenen Bundles des Spiels zurück und behält den Skin-Ordner. Eine Datei, die das Spiel schon ersetzt hat, bleibt unberührt.",
    restore: "Wiederherstellen",
    verifyTitle: "Spieldateien mit Steam prüfen",
    verifyBody:
      "Steam ersetzt jede fehlende oder geänderte Spieldatei, auch die Bundles von Hollyman Skin. Nutze das, wenn das Spiel nicht lädt oder Dateien als geändert gemeldet werden.",
    verify: "Prüfen",
    uninstallTitle: "Hollyman Skin deinstallieren",
    uninstallBody:
      "Stellt die Original-Bundles wieder her und entfernt die Skin-Dateien, die diese App installiert hat. Sonst wird nichts entfernt.",
    uninstall: "Deinstallieren",
    closeGame: "Schließe Football Manager 27, um wiederherzustellen oder zu deinstallieren.",
    app: "App",
    appTitle: (version: string) => `Hollyman Skin Companion ${version}`,
    appAvailable: (version: string) => `Version ${version} ist verfügbar.`,
    appChecks:
      "Die App sucht bei jedem Start nach einer neuen Version. Nichts wird installiert, ohne dass du auf einen Button drückst.",
    latestVersion: "Du hast die neueste Version.",
    checkFailed:
      "Die Suche nach einem App-Update ist fehlgeschlagen. Prüfe deine Verbindung und versuche es erneut.",
    checking: "Wird geprüft",
    checkForUpdates: "Nach Updates suchen",
    language: "Sprache",
    languageBody: "Die Sprache der App. Versionshinweise und das Protokoll bleiben auf Englisch.",
    logs: "Protokolle",
    logsBody:
      "Ein Textprotokoll dessen, was die App getan hat. Häng es an, wenn du ein Problem meldest. Es enthält Dateipfade und sonst nichts über dich.",
    openLogFolder: "Protokollordner öffnen",
    privacy:
      "Hollyman Skin Companion verbindet sich nur mit GitHub, um die Liste der Versionen zu lesen und Dateien herunterzuladen. Es sendet keine Daten über dich. Schriften: Big Shoulders und Geist, unter der SIL Open Font License.",
  },

  pickers: {
    gameFolder: "Ordner von Football Manager 27 wählen",
    userFolder: "Benutzerdatenordner von Football Manager 27 wählen",
    trophyPack: "Pokalpaket wählen",
    trophyFolder: "Pokalordner wählen",
  },

  updatePrompt: {
    title: (version: string) => `Auf ${version} aktualisieren?`,
    intro: "Was ist neu:",
    noNotes: "Für diese Version wurden keine Versionshinweise veröffentlicht.",
    confirm: "Herunterladen und installieren",
  },

  /** Dauerhafter Ankündigungsstandard: neue Skins werden einmal in der aktiven Sprache gemeldet. */
  notifications: {
    skinsTitle: "Neue Skins hinzugefügt",
    skinsBody: (names: string) => `Neue Vereins-Skins sind bereit: ${names}.`,
    skinsAction: "Themes öffnen",
  },
  updatePopup: {
    title: (version: string) => `Hollyman Skin Companion ${version} ist verfügbar`,
    body: "Eine neue Version ist verfügbar. Die Versionshinweise lassen sich vor dem Download lesen.",
    later: "Später",
    updateNow: "Jetzt aktualisieren",
  },
  dialogs: {
    installed: {
      title: (version: string) => `Hollyman Skin ${version} ist installiert`,
      replaced: (count: number) => `${n(count)} ${count === 1 ? "Bundle" : "Bundles"} ersetzt`,
      noneReplaced: "Keine Bundles mussten ersetzt werden",
      skinUpdated: ", und der Skin-Ordner ist aktuell.",
      end: ".",
      next: "Öffne Football Manager 27, geh in die Einstellungen und wähle Hollyman Skin als Skin.",
      devCopy: "Der Skin-Ordner ist eine Git-Arbeitskopie und wurde deshalb nicht angefasst.",
    },
    restored: {
      titleUninstalled: "Hollyman Skin ist entfernt",
      titleRestored: "Original-Bundles wiederhergestellt",
      restored: (count: number) =>
        `${n(count)} ${count === 1 ? "Bundle" : "Bundles"} aus der Sicherung wiederhergestellt.`,
      noneRestored: "Keine Bundles mussten wiederhergestellt werden.",
      skinFilesRemoved: (count: number) => `${n(count)} ${count === 1 ? "Skin-Datei" : "Skin-Dateien"} entfernt.`,
      leftAlone: (count: number) =>
        count === 1
          ? "1 Datei wurde schon vom Spiel ersetzt und blieb deshalb unberührt."
          : `${n(count)} Dateien wurden schon vom Spiel ersetzt und blieben deshalb unberührt.`,
      missingBackup:
        "Für die Dateien unten gibt es keine Sicherung. Klicke in Steam mit der rechten Maustaste auf Football Manager 27 und wähle „Eigenschaften“, „Installierte Dateien“, „Spieldateien auf Fehler überprüfen“, um sie wiederherzustellen.",
      skinLeftAlone: "Der Skin-Ordner wurde nicht von dieser App installiert und bleibt deshalb, wo er ist.",
      switchSkin: "Wenn Hollyman Skin im Spiel noch ausgewählt ist, wechsle in den Spieleinstellungen zum Standard-Skin.",
    },
    appUpdateFailed: (reason: string) =>
      `Das App-Update wurde nicht installiert (${reason}). Versuche es erneut oder lade die neueste Version von GitHub herunter.`,
    installAnyway: {
      title: "Trotzdem installieren?",
      body: (version: string) =>
        `Diese Spieldateien passen zu keiner Spielversion, für die Hollyman Skin ${version} gebaut wurde. Wahrscheinlich wurde das Spiel aktualisiert oder eine andere Mod hat sie geändert.`,
      risk: "Wenn du sie durch Bundles für eine andere Spielversion ersetzt, lädt das Spiel womöglich nicht mehr. Jede Datei wird vorher gesichert, und „Original-Bundles wiederherstellen“ in den Einstellungen legt sie zurück.",
      safer: "Sicherer ist es, auf die nächste Version von Hollyman Skin zu warten.",
      confirm: "Trotzdem installieren",
    },
    restore: {
      title: "Original-Bundles wiederherstellen?",
      body: "Die eigenen Bundles des Spiels werden aus der Sicherung zurückkopiert. Der Skin-Ordner bleibt, aber ohne seine Bundles sieht Hollyman Skin nicht richtig aus. Du kannst es jederzeit wieder installieren.",
      confirm: "Wiederherstellen",
    },
    uninstall: {
      restoreGraphics: "Grafik-Einstellungen ebenfalls zurücksetzen",
      preserveHmChannels: "Hollyman-Stadion-/Stadtkanäle behalten",
      title: "Hollyman Skin deinstallieren?",
      body: "Die Original-Bundles werden wiederhergestellt und die Skin-Dateien, die diese App installiert hat, entfernt. Deine Spielstände und anderen Skins bleiben unberührt.",
      switchFirst: "Wenn Hollyman Skin ausgewählt ist, wechsle vorher in den Spieleinstellungen zum Standard-Skin.",
      confirm: "Deinstallieren",
    },
    verifying: {
      title: "Steam prüft die Spieldateien",
      body: "Steam zeigt seinen eigenen Fortschritt und lädt alles herunter, was fehlt oder geändert wurde. Das kann ein paar Minuten dauern.",
      next: "Wenn Steam meldet, dass es fertig ist, komm hierher zurück und wähle auf Start „Erneut prüfen“.",
    },
    steamFailed: "Steam konnte nicht angesprochen werden",
    verify: {
      title: "Spieldateien mit Steam prüfen?",
      body: "Steam prüft jede Datei von Football Manager 27 und lädt frische Kopien von allem herunter, was fehlt oder geändert wurde.",
      withSkin:
        "Dazu gehören auch die Bundles von Hollyman Skin, die Steam gegen die Originale des Spiels tauscht. Installiere Hollyman Skin danach hier erneut.",
      withoutSkin: "Änderungen, die andere Mods an den Dateien des Spiels gemacht haben, werden ebenfalls rückgängig gemacht.",
      untouched: "Deine Spielstände, dein Skins-Ordner und deine Sicherungen bleiben unberührt.",
      confirm: "Mit Steam prüfen",
    },
    badFolder: "Dieser Ordner funktioniert nicht",
    badFile: "Diese Datei funktioniert nicht",
    openFailed: "Der Ordner konnte nicht geöffnet werden",
    trophiesFailed: "Die Pokale wurden nicht eingerichtet",
    undoFailed: "Die Pokal-Einrichtung wurde nicht rückgängig gemacht",
    trophiesDone: {
      title: (count: number) =>
        count === 1 ? `${n(count)} Pokal ist eingerichtet` : `${n(count)} Pokale sind eingerichtet`,
      renamed: (count: number) =>
        count === 1
          ? `${n(count)} Bild wurde in <id>_trophy.png umbenannt, und config.xml ordnet es für Hollyman Skin zu.`
          : `${n(count)} Bilder wurden in <id>_trophy.png umbenannt, und config.xml ordnet sie für Hollyman Skin zu.`,
      alreadyNamed: "Die Bilder hatten schon die richtigen Namen. config.xml ordnet sie für Hollyman Skin zu.",
      unmatched: (count: number) =>
        count === 1
          ? "1 Bild konnte keinem Wettbewerb zugeordnet werden und blieb deshalb unberührt."
          : `${n(count)} Bilder konnten keinem Wettbewerb zugeordnet werden und blieben deshalb unberührt.`,
      reload: "Wenn Football Manager 27 geöffnet ist, nutze „Skin neu laden“ oder starte das Spiel neu, um sie zu sehen.",
    },
    installPack: {
      title: "Dieses Pokalpaket installieren?",
      found: (count: number) =>
        `${n(count)} ${count === 1 ? "Pokal" : "Pokale"} gefunden. Die Bilder werden nach graphics/trophy in deinem Benutzerdatenordner kopiert, in <id>_trophy.png umbenannt und in config.xml für Hollyman Skin zugeordnet.`,
      body: "Die Bilder werden nach graphics/trophy in deinem Benutzerdatenordner kopiert, in <id>_trophy.png umbenannt und in config.xml für Hollyman Skin zugeordnet.",
      kept: "Vorhandene Bilder bleiben erhalten, außer das Paket hat ein neueres für denselben Wettbewerb.",
      confirm: "Installieren",
    },
    setUp: {
      title: "Diesen Ordner einrichten?",
      found: (count: number) => `${n(count)} ${count === 1 ? "Pokal" : "Pokale"} gefunden.`,
      rename: (count: number) =>
        count === 1
          ? "1 Bild wird an Ort und Stelle in <id>_trophy.png umbenannt, und config.xml wird neu geschrieben, um die Bilder für Hollyman Skin zuzuordnen."
          : `${n(count)} Bilder werden an Ort und Stelle in <id>_trophy.png umbenannt, und config.xml wird neu geschrieben, um sie für Hollyman Skin zuzuordnen.`,
      rewrite: "config.xml wird neu geschrieben, um die Bilder für Hollyman Skin zuzuordnen.",
      undoable:
        "Die ursprüngliche config.xml wird neben der neuen aufbewahrt, und „Rückgängig“ stellt den Ordner wieder so her, wie er war.",
      badNameBody:
        "Football Manager 27 zeigt keine Pokale aus einem Ordner mit diesem Namen. Benenne ihn zuerst in trophy um und wähle ihn dann erneut.",
      confirm: "Einrichten",
    },
    undo: {
      title: "Pokal-Einrichtung rückgängig machen?",
      body: "Die Bilder bekommen ihre ursprünglichen Namen zurück, und die ursprüngliche config.xml wird wiederhergestellt. Es werden keine Bilder entfernt. Hollyman Skin zeigt seinen mitgelieferten Pokal, bis der Ordner wieder eingerichtet ist.",
      confirm: "Rückgängig machen",
      doneTitle: "Der Pokalordner ist wieder wie vorher",
      renamed: (count: number) =>
        count === 1 ? `${n(count)} Bild zurückbenannt` : `${n(count)} Bilder zurückbenannt`,
      configRestored: ", und die ursprüngliche config.xml wiederhergestellt.",
      end: ".",
    },
    noTrophies: {
      title: "Dort wurden keine Pokale gefunden",
      body: "Ein Pokalpaket enthält PNG-Bilder, die nach Wettbewerbs-ID benannt sind, etwa 11.png, oder eine config.xml, die sie Wettbewerben zuordnet.",
    },
    alreadySetUp: {
      title: "Dieser Ordner ist schon eingerichtet",
      body: (count: number) =>
        count === 1
          ? `${n(count)} Pokal ist für Hollyman Skin benannt und zugeordnet. Es gibt nichts zu tun.`
          : `${n(count)} Pokale sind für Hollyman Skin benannt und zugeordnet. Es gibt nichts zu tun.`,
      badNameBody:
        "Football Manager 27 zeigt keine Pokale aus einem Ordner mit diesem Namen. Schließe das Spiel und benenne ihn dann in trophy um.",
    },
  },

  engine: {
    network: (reason: string) =>
      `Der Update-Server war nicht erreichbar (${reason}). Prüfe deine Verbindung und versuche es erneut.`,
    signature: (reason: string) =>
      `Das Versionsmanifest hat die Signaturprüfung nicht bestanden (${reason}). Es wurde nichts geändert. Versuche es später erneut.`,
    manifest: (reason: string) =>
      `Das Versionsmanifest ist ungültig (${reason}). Es wurde nichts geändert. Versuche es später erneut.`,
    hashMismatch: (name: string) =>
      `${name} passt nicht zur erwarteten Prüfsumme. Es wurde nichts geändert. Versuche es erneut.`,
    gameRunning: "Football Manager 27 läuft. Schließe das Spiel und versuche es erneut.",
    notWritable: (path: string, hint: string) => `Hollyman Skin Companion kann nicht in ${path} schreiben. ${hint}`,
    hintGamePass:
      "Der Game Pass sperrt diesen Ordner, deshalb kann Hollyman Skin Companion ihn nicht ändern. Folge stattdessen den manuellen Schritten in der README.",
    hintAdmin: "Starte Hollyman Skin Companion als Administrator neu und versuche es erneut.",
    hintMac:
      "Öffne Systemeinstellungen > Datenschutz & Sicherheit > App-Verwaltung, erlaube Hollyman Skin Companion und versuche es erneut.",
    hintFolder:
      "Prüfe, ob der Ordner existiert und nicht schreibgeschützt ist, oder wähle in den Einstellungen einen anderen Ordner.",
    blocked: (count: number) =>
      count === 1
        ? "1 Spieldatei passt zu keiner unterstützten Spielversion. Das Spiel wurde aktualisiert oder eine andere Mod hat sie geändert."
        : `${n(count)} Spieldateien passen zu keiner unterstützten Spielversion. Das Spiel wurde aktualisiert oder eine andere Mod hat sie geändert.`,
    missingGameFiles: (count: number) =>
      count === 1
        ? "1 Spieldatei fehlt. Nutze in Steam „Spieldateien auf Fehler überprüfen“ und versuche es dann erneut."
        : `${n(count)} Spieldateien fehlen. Nutze in Steam „Spieldateien auf Fehler überprüfen“ und versuche es dann erneut.`,
    cancelled: "Abgebrochen. Es wurde nichts geändert.",
    noGame: "Football Manager 27 wurde nicht gefunden. Wähle den Spielordner in den Einstellungen.",
    noUserDir: "Der Benutzerdatenordner von Football Manager 27 wurde nicht gefunden. Wähle ihn in den Einstellungen.",
    appTooOld: (required: string, running: string) =>
      `Diese Version braucht Hollyman Skin Companion ${required} oder neuer. Du hast ${running}. Aktualisiere zuerst die App.`,
    gameTooOld: (game: string, required: string) =>
      `Football Manager 27 ist auf ${game}, und diese Version braucht ${required} oder neuer. Es wurde nichts geändert. Aktualisiere das Spiel und versuche es dann erneut.`,
    platformNotReleased: (platform: string) => `Diese Version hat noch keine Bundles für ${platform}.`,
    noRelease: "Es sind noch keine Versionsinformationen geladen. Prüfe deine Verbindung und versuche es erneut.",
  },
  themes: {
    title: "Designs & Vereinsvarianten",
    subtitle: "Wechsle Farbpaletten und Vereinseditionen von Hollyman Skin direkt unter Windows & macOS.",
    openThemes: "Designs & Varianten",
    filterLabel: "Designkategorien",
    searchPlaceholder: "Verein oder Design suchen...",
    filters: { all: "Alle", signature: "Signatur", club: "Weltligen", special: "Spezial" },
    leagueLabel: "Liga-Ordner",
    backToLeagues: "Alle Ligen",
    selectLeagueHint: "Wähle einen Liga-Ordner, um die Vereinsdesigns anzuzeigen.",
    clubCount: (count: number) => `${count} ${count === 1 ? "Verein" : "Vereine"}`,
    leagues: {
      bundesliga: "Bundesliga",
      "premier-league": "Premier League",
      "serie-a": "Serie A",
      "la-liga": "La Liga",
      "super-lig": "Süper Lig",
      brasileirao: "Brasileirão Série A",
      "primeira-liga": "Liga Portugal",
    },
    active: "Aktiv",
    apply: "Anwenden",
    applied: "Aktiv",
    applying: "Wird angewendet...",
    notInstalledTitle: "Hollyman Skin ist noch nicht installiert",
    notInstalledBody: "Installiere zuerst Hollyman Skin, damit deine gewählte Variante direkt in FM27 übernommen wird.",
    installFirst: "Hollyman Skin installieren",
    reloadHint: "Nach dem Wechsel in FM27 Skin neu laden oder das Spiel neu starten.",
  },
  fixtureArt: {
    title: "25-Ligen Spieltag-Art",
    intro: "Eigene Wettbewerbs-Akzente für 25 große Ligen und Pokale inklusive Süper Lig, Bundesliga, Premier League, LaLiga und Serie A.",
    enabled: "Aktiv",
    disabled: "Deaktiviert",
    enable: "Aktivieren",
    disable: "Deaktivieren",
    openFolder: "Wettbewerbsordner öffnen",
    customHint: "Optional: Lege eigene JPG/PNG-Banner nach Wettbewerbs-ID (z. B. 130286.jpg) in assets/competitions ab.",
  },
  quickAdvance: {
    title: "Schnellvorlauf-Leiste",
    intro: "Optionale Schnellvorlauf-Leiste links in der oberen Unter-Navigation: 7 Tage, 30 Tage oder direkt zum nächsten Spiel (stoppt automatisch am Spieltag).",
    enabled: "Aktiv",
    disabled: "Deaktiviert",
    enable: "Schnellvorlauf aktivieren",
    disable: "Deaktivieren & Wiederherstellen",
    working: "Wird angewendet...",
    buttonsLabel: "Sichtbare Schaltflächen (beliebig kombinierbar)",
    btn7d: "7 Tage",
    btn30d: "30 Tage",
    btnMatch: "Zum nächsten Spiel",
    safetyNote: "Vor der Aktivierung wird automatisch ein Backup erstellt. Beim Deaktivieren oder Deinstallieren wird die exakte Originaldatei wiederhergestellt. Schließe FM27 vor dem Umschalten.",
    closeGameHint: "Schließe Football Manager 27 vor dem Aktivieren oder Deaktivieren.",
  },
};

export default de;
