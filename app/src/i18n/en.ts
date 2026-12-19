// Every piece of text the app shows. Other languages copy this file and
// translate the values. Functions are for text that holds numbers or names,
// so each language can put them where its grammar needs them and handle its
// own plurals.
//
// Names stay as they are in every language: Hollyman Skin, Hollyman Skin Companion,
// Football Manager 27, Steam, Epic Games, Game Pass, GitHub, sortitoutsi.
// So do file and folder names: config.xml, graphics/trophy, fm.exe,
// <id>_trophy.png, and the folder names trophy and trophies.

const n = (value: number) => value.toLocaleString("en-GB");

const en = {
  /** Window and tab chrome. */
  nav: {
    sections: "Sections",
    home: "Home",
    themes: "Themes",
    changelog: "Changelog",
    extras: "Extras",
    guide: "Guide",
    settings: "Settings",
    minimise: "Minimise",
    maximise: "Maximise",
    restore: "Restore",
    close: "Close",
  },

  common: {
    cancel: "Cancel",
    done: "Done",
    checkAgain: "Check again",
    tryAgain: "Try again",
    change: "Change",
    chooseFolder: "Choose folder",
    notFound: "Not found",
    unknown: "Unknown",
    none: "None",
    dismiss: "Dismiss",
    verifyGameFiles: "Verify game files",
    updateTheApp: "Update the app",
    openManualSteps: "Open the manual steps",
    /** Joins a list of game versions: "27.1.1 or 27.1.3". */
    or: (items: string[]) => items.join(" or "),
  },

  stores: {
    steam: "Steam",
    epic: "Epic Games",
    gamePass: "Game Pass",
    manual: "Chosen by you",
  },

  /** The title above the progress bar while each job runs. */
  tasks: {
    install: "Installing Hollyman Skin",
    restore: "Restoring original bundles",
    uninstall: "Uninstalling Hollyman Skin",
    appUpdate: "Updating Hollyman Skin Companion",
    trophies: "Setting up trophies",
    trophyUndo: "Undoing trophy setup",
  },

  progress: {
    gettingReady: "Getting ready",
    cancelling: "Cancelling",
    details: "Details",
    hideDetails: "Hide details",
    almostDone: "Almost done. Keep the app open.",
    nothingLogged: "Nothing logged yet.",
    downloadingApp: "Downloading the app",
    restarting: "Restarting",
    steps: {
      checking: "Checking game files",
      downloading: "Downloading",
      backingUp: "Backing up original bundles",
      staging: "Preparing files",
      swapping: "Installing",
      finishing: "Finishing",
      restoring: "Restoring original bundles",
      copying: "Copying trophy images",
      configuring: "Setting up trophies",
    },
  },

  home: {
    checking: "Checking your game files",
    yourLauncher: "your game launcher",
    installAnyway: "Install anyway",
    viewChangelog: "View changelog",
    failed: "That did not work",
    restartAsAdmin: "Restart as administrator",
    howToVerify: "How to verify game files",

    installFromZip: "Install from ZIP",
    facts: {
      installed: "Installed",
      latest: "Latest",
      gameVersion: "Game version",
      game: "Game",
      gameFrom: (store: string) => `Game, ${store}`,
      latestOn: (version: string, date: string) => `${version}, ${date}`,
    },

    notInstalled: {
      status: "Not installed",
      headline: (version: string) => `Install Hollyman Skin ${version}`,
      body: (size: string) => `Downloads ${size}. Your original game bundles are backed up first, and one click restores them.`,
      button: "Install",
    },
    updateAvailable: {
      status: "Update available",
      headline: (version: string) => `Hollyman Skin ${version} is ready`,
      body: (size: string) => `Downloads ${size}. Only the files that changed are replaced.`,
      button: (version: string) => `Update to ${version}`,
    },
    repair: {
      status: "Needs repair",
      headline: "Some files have changed",
      body: (count: number, version: string, size: string) =>
        `${n(count)} ${count === 1 ? "item no longer matches" : "items no longer match"} Hollyman Skin ${version}. Repair downloads ${size} and puts ${count === 1 ? "it" : "them"} right.`,
      button: "Repair",
    },
    upToDate: {
      status: "Up to date",
      headline: (version: string) => `Hollyman Skin ${version} is installed`,
      body: "Open Football Manager 27, go to Preferences and choose Hollyman Skin as your skin.",
      button: "Up to date",
    },
    missingFiles: {
      status: "Game files missing",
      headline: "Some game files are missing",
      body: (count: number, fix: string) =>
        `${n(count)} ${count === 1 ? "bundle" : "bundles"} could not be found in the game folder. ${fix}, then check again.`,
      fixSteam: "Verify the game files with Steam",
      fixLauncher: (launcher: string) => `Verify or repair the game in ${launcher}`,
    },
    filesChanged: {
      status: "Game files changed",
      headline: "Some game files do not match",
      body: (gameVersion: string, version: string, count: number, launcher: string) =>
        `Your game is on ${gameVersion}, which Hollyman Skin ${version} supports, but ${n(count)} ${count === 1 ? "bundle is" : "bundles are"} not the game's original. Another mod may have changed ${count === 1 ? "it" : "them"}. In ${launcher}, verify the game files, then check again.`,
    },
    waiting: {
      status: "Waiting for a Hollyman update",
      headline: (gameVersion: string) => `Football Manager is now on ${gameVersion}`,
      body: (version: string, builds: string, gameVersion: string) =>
        `Hollyman Skin ${version} was built for ${builds}, and its bundles need a new release for ${gameVersion}. The skin folder keeps working in the meantime, and this app will offer the update when it is published.`,
      headlineUnknown: "The game has updated",
      bodyUnknown:
        "Hollyman Skin bundles need a new release for this game build. The skin folder keeps working in the meantime, and this app will offer the update when it is published.",
    },
    gameTooOld: {
      status: "Game update needed",
      headline: (builds: string) => `Update Football Manager to ${builds}`,
      body: (gameVersion: string, version: string, builds: string, launcher: string) =>
        `Your game is on ${gameVersion}. Hollyman Skin ${version} needs ${builds} and does not work on older versions, so it cannot be installed yet. Update the game in ${launcher}, then check again.`,
    },
    noManifest: {
      status: "Offline",
      headline: "Release information is unavailable",
      body: "Check your connection and try again.",
    },
    appUpdateRequired: {
      status: "App update needed",
      headline: "Update Hollyman Skin Companion first",
      body: (version: string, minApp: string, running: string) =>
        `Hollyman Skin ${version} needs Hollyman Skin Companion ${minApp} or newer. You have ${running}.`,
      button: (version: string) => `Update the app to ${version}`,
    },
    platformNotReleased: {
      status: "Not available yet",
      headlineMac: "No macOS bundles yet",
      headlineWin: "No Windows bundles yet",
      body: (version: string) => `Hollyman Skin ${version} has not been published for this platform. Check again after the next release.`,
    },

    gameRunning: {
      title: "Football Manager 27 is running",
      body: "Close the game before installing. Files cannot be replaced while it is open.",
    },
    recovered: {
      title: "An earlier install did not finish",
      body: "The original files were put back, so the game is as it was. You can start again.",
    },
    gamePass: {
      title: "This looks like a Game Pass install",
      body: "Game Pass often keeps the game folder locked. If the install cannot write to it, use the manual steps.",
    },
    devCopy: "The skin folder is a git working copy, so the app leaves it alone and manages bundles only.",
    stale: "You are offline. This is the last release information the app saved.",
    appUpdate: (version: string) => `Hollyman Skin Companion ${version} is available`,

    untested: {
      title: (gameVersion: string) => `Not tested with Football Manager ${gameVersion}`,
      release: (version: string, builds: string) => `Hollyman Skin ${version} was built for Football Manager ${builds}.`,
      installed:
        "The installed files still match, so the skin may work as it is. If screens look wrong, restore the original files in Settings and wait for the next Hollyman release.",
      notInstalled:
        "The game files it replaces are the same on your version, so it can be installed, but it has not been tested there. One click in Settings restores the originals if screens look wrong.",
    },
  },

  firstRun: {
    title: "Find your game",
    several: "More than one Football Manager 27 install was found. Choose the one to install Hollyman Skin into.",
    notFound: "Football Manager 27 was not found in the usual places. Choose the folder it is installed in.",
    oneMore: "The game was found. One more folder is needed.",
    gameFolder: "Game folder",
    useThis: "Use this",
    pickMac: "Pick the Football Manager 27 app, or the folder that holds it.",
    pickWin: "Pick the folder that holds fm.exe. In Steam: Manage, then Browse local files.",
    userFolder: "User folder",
    userHelp:
      "This is the folder that holds your saves, skins and graphics. If you have not started the game yet, start it once so the folder is created.",
  },

  changelog: {
    title: "Changelog",
    openOnGitHub: "Open the release on GitHub",
    emptyTitle: "No release notes yet",
    emptyBody: "Release notes appear here once the app has loaded the latest release information.",
    installed: "Installed",
    latest: "Latest",
  },

  extras: {
    title: "Extras",
    slotsTitle: "Graphics slots",
    slotsIntro: "Pick each folder yourself. Nothing is scanned until you choose one.",
    slots: {
      stadiumBg: { title: "Stadium Backgrounds", body: "Outside stadium photo used by FEA TV and the club overview." },
      stadiumIn: { title: "Stadium Insides", body: "Interior stadium photo, mapped by club and stadium id." },
      city: { title: "City Pictures", body: "Club city photo for the overview city card." },
      trophy: { title: "Trophies", body: "Trophy pack with competition images." },
    },
    slotReady: "Ready",
    slotWarning: "Needs attention",
    slotEmpty: "Not selected",
    slotNoPath: "No folder selected yet.",
    slotMapped: (count: number) => `${n(count)} mapped`,
    slotUnresolved: (count: number) => `${n(count)} unresolved`,
    slotConflicts: (count: number) => `conflicting pack(s): ${count}`,
    slotNativeBackgrounds: (count: number) => `${n(count)} native background(s) kept`,
    slotChooseFolder: "Choose folder",
    slotChooseConfig: "Choose config.xml",
    slotChooseRecovery: "Choose recovery config",
    slotRecoveryReady: "Recovery config ready - used only if no Hollyman backup exists.",
    slotClear: "Clear",
    slotFallbackWarning: "Intermediate links are kept in an external folder. For in-game photos, keep the pack inside graphics.",
    slotDetails: "Details",
    slotCopyPath: "Copy path",
    slotCopied: "Copied",
    slotDuplicateConfig: "This config.xml is already selected in the other stadium slot.",
    slotUnresolvedKept: (count: number) =>
      `${n(count)} image(s) could not be matched to a competition. The files were not deleted; they are only reported.`,
    slotReloadHint: "After a change, use Clear Cache → Reload Skin in FM27.",
    cleanupTitle: "Old version leftovers",
    cleanupIntro: "Removes old Companion backups, link archives and stale link folders. Your graphics packs and the current version stay.",
    cleanupButton: "Clean up old leftovers",
    cleanupReport: (exe: number, archives: number, links: number, fields: number, entries: number, bytes: string, failed: number) =>
      `Removed ${exe} EXE backup(s), ${archives} link archive(s) and ${links} link folder(s); cleared ${fields} state field(s) and ${entries} slot entr(ies); ${bytes} freed${failed ? `; ${failed} item(s) failed` : ""}.`,
    trophies: "Trophies",
    intro: "Hollyman Skin shows each competition's own trophy when you have a trophy pack. Without one, it shows a built-in trophy.",
    noUserDirTitle: "The user folder is not known yet",
    noUserDirBody: "Trophies go in its graphics folder. Choose the user folder in Settings first.",
    yourPack: "Your trophy pack",
    openFolder: "Open the trophy folder",
    undo: "Undo",
    setUp: "Set up",
    noPack: "No trophy pack yet. Follow the steps below to add one.",
    badNameTitle: "A folder named trophies does not work in the game",
    badNameBody:
      "Football Manager 27 does not show trophies from a folder with that name. Close the game, then rename the folder to trophy, or install the pack again below and remove the old folder.",
    updatePack: "Update or replace the pack",
    addPack: "Add a pack",
    downloadPack: "Download the sortitoutsi Trophies Megapack",
    recommended: "Recommended",
    otherPacks: "Other packs work too, when their images are named by competition ID or mapped in a config.xml.",
    getPack: "Get the pack",
    installZip: "Install the ZIP",
    installZipBody: "Its images are copied to graphics/trophy, renamed and mapped for Hollyman Skin.",
    chooseZip: "Choose ZIP",
    ownFolder: "Extracted a pack yourself, or already have a trophy folder in graphics?",
    useFolder: "Use a folder",
    states: {
      ready: "Ready",
      needsSetup: "Needs setup",
      empty: "Empty",
      missing: "Not installed",
    },
    noImages: "No trophy images found",
    trophyCount: (count: number) => `${n(count)} ${count === 1 ? "trophy" : "trophies"}`,
    unmatched: (count: number) => `${n(count)} unmatched`,
    stadiumsTitle: "FEA TV Stadium Backgrounds",
    stadiumsIntro:
      "Show the real match-venue stadium inside FEA TV on the Portal and Calendar screens. Automatically configures graphics/Stadium config.xml using FM27's club-to-stadium ID table.",
    stadiumsYourPack: "Your stadium pack",
    stadiumsNoPack:
      "No stadium pack detected in graphics/Stadium yet. Download a stadium pack below, extract it into graphics/Stadium, or choose an existing folder.",
    stadiumsDownloadTitle: "Download the sortitoutsi Backgrounds Megapack",
    stadiumsDownloadBody:
      "Works with sortitoutsi Backgrounds Megapack (club IDs) and Stadium ID packs (stadium_<ID>.jpg) automatically — image files are never renamed.",
    stadiumsOwnFolder: "Already extracted a stadium pack in another folder inside graphics?",
    stadiumsOpenFolder: "Open stadium folder",
    stadiumsStats: (clubs: number, images: number) => `${n(clubs)} clubs mapped · ${n(images)} images`,
    stadiumsDoneTitle: (clubs: number) => `${n(clubs)} club stadiums configured`,
    stadiumsDoneBody: "config.xml has been updated for FEA TV. Reload the skin or restart FM27 to see the real stadiums.",
    stadiumsUndoTitle: "Stadium config restored",
    stadiumsUndoBody: "The original config.xml has been put back.",
    stadiumsPicker: "Choose a stadium backgrounds folder",
    startupTitle: "Startup speed-up",
    startupIntro:
      "Skips the splash video wait and the photosensitivity warning delay. The original game file is backed up and can be restored in one click.",
    startupEnable: "Enable",
    startupRestore: "Restore",
    startupOn: "On",
    startupOff: "Off",
    gfxHubTitle: "All-in-One Graphics Manager",
    gfxHubIntro:
      "Automatically scans your FM27 graphics folder for Faces, 2D Kits, Stadiums, Cities and Trophies, configures config.xml per club, and lets you install missing packs from sortitoutsi.net.",
    gfxHubAutoSetup: "Auto-Scan & Configure All",
    gfxHubShowDetails: "Show details",
    gfxHubHideDetails: "Hide details",
    gfxHubSources: (n: number) => `${n} source folder(s)`,
    gfxHubConflicts: (n: number) => `${n} conflicting pack(s)`,
    gfxHubUnresolved: (n: number) => `${n} unresolved image(s)`,
    gfxHubCentralOwner: "Central owner",
    gfxHubMappedItems: (n: number) => `${n} mapped`,
    gfxHubMoreSources: (n: number) => `+${n} more folder(s) - use Copy diagnostics for the full list`,
    layoutTitle: "Folder layout & support",
    layoutIntro: "Checks where the graphics folders live and copies a full diagnostic report when something does not show up in game.",
    layoutFix: "Fix layout",
    copyFullDiagnostics: "Copy full diagnostics",
    helpTitle: "Common problems",
    helpDisk: "os error 112 / \"not enough space\": free space on the drive that holds the graphics folder, then run Auto-Scan again.",
    helpReload: "Photos missing in game: close FM, run Auto-Scan & Configure, then in FM Preferences > Interface reload the skin.",
    helpConflicts: "Several packs: only the owner supplies a slot; the others are listed as conflicts in the details.",
    helpExternal:
      "Stadium and city folders chosen outside graphics are used in place: config.xml decides the paths and only the matched photos are linked into the central folder, so a pack is never copied twice.",
    gfxHubSourceStates: {
      ready: "Ready",
      superseded: "Superseded by owner",
      needsSetup: "Needs setup",
      missing: "Missing",
      empty: "Empty",
      external: "External folder (used in place)",
    },
    layoutIssues: {
      graphicsFolder: "Graphics folder found",
      nestedGraphics: "A graphics folder is nested inside graphics",
      stadiumLinks: "Stadium link folder is flat",
      cityLinks: "City link folder is flat",
      stadiumLinksConfig: "Stadium link config is readable",
      cityLinksConfig: "City link config is readable",
    },
    gfxHubCopyDiagnostics: "Copy diagnostics",
    gfxHubDiagnosticsCopied: "Copied",
    gfxHubAutoDoneTitle: "Graphics scan complete",
    gfxHubAutoDoneBody: (count: number) =>
      count > 0
        ? `Configured ${n(count)} pack(s) automatically. Restart FM27 to load updated graphics.`
        : "All detected graphics packs are already configured and ready.",
    gfxHubInstallDoneTitle: "Graphics pack installed",
    gfxHubInstallDoneBody: (files: number) => `Extracted ${n(files)} file(s) and updated config.xml.`,
    gfxHubItems: (items: number, folders: number) => `${n(items)} mapped · ${n(folders)} folder(s)`,
    gfxHubCategories: {
      faces: "Player Faces (Tactics & Profiles)",
      kits: "2D Match Kits (Home / Away / Third)",
      stadiums: "Stadium Backgrounds",
      cities: "City Pictures",
      trophies: "Competition Trophies",
    },
  },

  guide: {
    title: "Update & Usage Guide",
    intro: "The same booklet as docs/UPDATE-BOOKLET.md, inside the app. It is kept in sync with README.md and both changelogs.",
    version: "2.0.0-alpha.18",
    updated: "Updated 18 December 2026",
    sections: {
      updates: {
        title: "1. What's new",
        items: [
          {
            title: "Stadium and city packs from any folder or drive",
            body: "A folder picked outside graphics is used where it is. Companion configures its config.xml (the original stays as config.xml.hollyman-backup) and links only the matched photos into the central folder, so the pack is never copied twice. On the same drive these are hard links; on another drive Windows cannot hard-link and only the matched photos are copied.",
          },
          {
            title: "config.xml is the source of truth",
            body: "Root and nested configs under graphics are read. from= matches regardless of case, with or without a file extension, and with \\ or /. to= understands pictures/team|club|stadium/<id>/... so megapacks and custom configs map by FM27 id without renaming images.",
          },
          {
            title: "One pack stays simple",
            body: "With a single stadium or city pack inside graphics and no external folder, that pack's own config.xml owns the slot and no link folder is created. A second pack or an external folder brings the merged link folder back.",
          },
          {
            title: "No more filename clashes",
            body: "Link images are named hmstad_<id> / hmcity_<id>, so they no longer share a stem with each other or with logo and face packs. FM27 indexes graphics by stem and dropped the clashing ones, which could leave a card drawing the default kit.",
          },
          {
            title: "Card images",
            body: "The Club Overview stadium and city cards, FEA TV and the calendar/fixtures screen show the real photos. Verified on the Fenerbahçe overview.",
          },
          {
            title: "New skin and update announcements",
            body: "A new club skin is announced once in your language, and a new Companion version opens one dismissible popup on Home. Closing it never brings it back for the same version; the next release announces itself again.",
          },
          {
            title: "Braga and Vitória wallpapers reverted",
            body: "The two club wallpapers are back to their previously shipped alpha.11 versions after Football Manager stopped responding on the opening screen. The Companion announcement and update popup are unchanged.",
          },
          {
            title: "ASF-compatible stadium and city channels",
            body: "Stadium configs that map continent/<club> and city configs that map nation/<club> are now translated into Hollyman's hmstadium / hmcity slots. The alternative stadium view (person/<club>) uses hmstadium too, so face packs are never touched. Original config records are kept and backed up.",
          },
          {
            title: "Manual graphics slots",
            body: "Stadium and city cards now take only a config.xml. Pick your pack's config, check mapped / unresolved / conflicting packs, then use Clear Cache and Reload Skin in FM27. Old Companion backups, link archives and stale link folders are cleaned automatically, and uninstall can restore your graphics configs.",
          },
        ],
      },
      updating: {
        title: "2. Updating from an earlier version",
        steps: [
          "Save your game, then close FM27 and Hollyman Skin Companion.",
          "Download the 2.0.0-alpha.18 Companion (setup or portable) and the current skin package.",
          "Install the new Companion over the old one; keep the old EXE as a .bak if you want to go back.",
          "Open Companion and click Install if the skin is older than the app.",
          "Run Extras → Auto-Scan & Configure All and wait until it finishes.",
          "Open FM27 and go to Preferences → Reset → Clear Cache.",
          "Go to Preferences → Interface → Reload Skin (also under Detailed → Audio & Visuals). Restart FM once if needed.",
          "Check the Club Overview cards, FEA TV and the calendar/fixtures screen.",
        ],
        after: "Caching can be turned back on once the graphics are visible. Repeat the cache and reload steps whenever you add new graphics.",
      },
      backups: {
        title: "3. Backups & rollback",
        items: [
          {
            title: "config.xml.hollyman-backup",
            body: "Sits next to every config Companion changed and holds the original text.",
          },
          {
            title: "Hollyman Stadium Links / Hollyman City Links",
            body: "Central folders with config.xml, team/ links, links.tsv (which pack each photo came from) and hm-tv-fallback.jpg.",
          },
          {
            title: "Companion .bak files",
            body: "hollyman-companion.exe.bak-... in %LOCALAPPDATA%\\Hollyman Skin Companion.",
          },
          {
            title: "Game bundle backups",
            body: "In backups\\<platform>, named by SHA-256 and recorded in state.json.",
          },
        ],
        steps: [
          "Close FM27 and Companion.",
          "Copy config.xml.hollyman-backup over config.xml in the stadium and city packs.",
          "To make a link folder the owner again, restore its own config.xml.hollyman-backup.",
          "To drop an external folder, remove externalStadiumDirs / externalCityDirs from state.json.",
          "Copy the wanted hollyman-companion.exe.bak-... over hollyman-companion.exe.",
          "Open FM27 and repeat Clear Cache → Reload Skin.",
        ],
      },
    },
    future: {
      title: "For future releases",
      body: "Every release updates these three sections in all 7 languages together with docs/UPDATE-BOOKLET.md, README.md and both changelogs. The section order never changes.",
    },
  },

  settings: {
    title: "Settings",
    fontTitle: "Font",
    fontAlphabet: "Alphabet",
    fontAuto: "Automatic",
    fontLatin: "Latin",
    fontGreek: "Greek",
    fontCyrillic: "Cyrillic",
    fontIntro: "Changes the font of Hollyman's own cards and panels. The game's own text stays as it is.",
    fontDefault: "Game default",
    fontApply: "Apply",
    fontActive: (name: string) => `Active: ${name}`,
    fontDefaultHint: "Using the game's own font.",
    folders: "Folders",
    gameFolder: "Game folder",
    gameDetail: (store: string, version: string | null) => (version ? `${store}, version ${version}` : store),
    openGameFolder: "Open the game folder",
    userFolder: "User folder",
    userDetail: "Hollyman Skin goes in its skins folder",
    openUserFolder: "Open the user folder",
    backups: "Backups",
    originalBundles: "Original bundles",
    backupSize: (files: number, size: string) => `${n(files)} ${files === 1 ? "file" : "files"}, ${size}`,
    nothingBackedUp: "Nothing backed up yet",
    openBackupFolder: "Open the backup folder",
    restoreTitle: "Restore original bundles",
    restoreBody: "Puts the game's own bundles back and keeps the skin folder. A file the game has already replaced is left alone.",
    restore: "Restore",
    verifyTitle: "Verify game files with Steam",
    verifyBody:
      "Steam replaces any game file that is missing or changed, Hollyman Skin bundles included. Use it when the game will not load or files are reported as changed.",
    verify: "Verify",
    uninstallTitle: "Uninstall Hollyman Skin",
    uninstallBody: "Restores the original bundles and removes the skin files this app installed. Nothing else is removed.",
    uninstall: "Uninstall",
    closeGame: "Close Football Manager 27 to restore or uninstall.",
    app: "App",
    appTitle: (version: string) => `Hollyman Skin Companion ${version}`,
    appAvailable: (version: string) => `Version ${version} is available.`,
    appChecks: "The app checks for a new version each time it opens. Nothing installs without you pressing a button.",
    latestVersion: "You have the latest version.",
    checkFailed: "Could not check for an app update. Check your connection and try again.",
    checking: "Checking",
    checkForUpdates: "Check for updates",
    language: "Language",
    languageBody: "The language the app is shown in. Release notes and the log stay in English.",
    logs: "Logs",
    logsBody: "A plain text record of what the app did. Attach it when you report a problem. It holds file paths and nothing else about you.",
    openLogFolder: "Open log folder",
    privacy:
      "Hollyman Skin Companion only connects to GitHub, to read the release list and download files. It sends no data about you. Fonts: Big Shoulders and Geist, under the SIL Open Font License.",
  },

  /** Titles of the system file pickers. */
  pickers: {
    gameFolder: "Choose the Football Manager 27 folder",
    userFolder: "Choose the Football Manager 27 user folder",
    trophyPack: "Choose a trophy pack",
    trophyFolder: "Choose a trophy folder",
  },

  updatePrompt: {
    title: (version: string) => `Update to ${version}?`,
    intro: "What's new:",
    noNotes: "No release notes were provided for this version.",
    confirm: "Download and install",
  },

  /**
   * Permanent announcement standard (every release):
   * - New club skins are announced once, in the active UI language.
   * - A new app version shows one dismissible popup on Home; dismissing it
   *   silences that version only, so the next release can announce itself.
   */
  notifications: {
    skinsTitle: "New skins added",
    skinsBody: (names: string) => `New club skins are ready to use: ${names}.`,
    skinsAction: "Open themes",
  },
  updatePopup: {
    title: (version: string) => `Hollyman Skin Companion ${version} is ready`,
    body: "A new version is available. You can read the release notes before anything is downloaded.",
    later: "Later",
    updateNow: "Update now",
  },
  dialogs: {
    installed: {
      title: (version: string) => `Hollyman Skin ${version} is installed`,
      replaced: (count: number) => `${n(count)} ${count === 1 ? "bundle" : "bundles"} replaced`,
      noneReplaced: "No bundles needed replacing",
      skinUpdated: ", and the skin folder is up to date.",
      end: ".",
      next: "Open Football Manager 27, go to Preferences and choose Hollyman Skin as your skin.",
      devCopy: "The skin folder is a git working copy, so it was left alone.",
    },
    restored: {
      titleUninstalled: "Hollyman Skin is removed",
      titleRestored: "Original bundles restored",
      restored: (count: number) => `${n(count)} ${count === 1 ? "bundle" : "bundles"} restored from backup.`,
      noneRestored: "No bundles needed restoring.",
      skinFilesRemoved: (count: number) => `${n(count)} ${count === 1 ? "skin file" : "skin files"} removed.`,
      leftAlone: (count: number) =>
        count === 1
          ? "1 file had already been replaced by the game, so it was left alone."
          : `${n(count)} files had already been replaced by the game, so they were left alone.`,
      missingBackup:
        "There is no backup for the files below. In Steam, right-click Football Manager 27, then choose Properties, Installed Files, Verify integrity of game files to restore them.",
      skinLeftAlone: "The skin folder was not installed by this app, so it was left where it is.",
      switchSkin: "If Hollyman Skin is still selected in the game, switch to the default skin in Preferences.",
    },
    appUpdateFailed: (reason: string) =>
      `The app update did not install (${reason}). Try again, or download the latest version from GitHub.`,
    installAnyway: {
      title: "Install anyway?",
      body: (version: string) =>
        `These game files do not match any game build Hollyman Skin ${version} was made for. The game has probably updated, or another mod has changed them.`,
      risk: "Replacing them with bundles built for a different game build can stop the game from loading. Each file is backed up first, and Restore original bundles in Settings puts them back.",
      safer: "It is safer to wait for the next Hollyman Skin release.",
      confirm: "Install anyway",
    },
    restore: {
      title: "Restore original bundles?",
      body: "The game's own bundles are copied back from backup. The skin folder stays, but Hollyman Skin will not look right without its bundles. You can install again at any time.",
      confirm: "Restore",
    },
    uninstall: {
      restoreGraphics: "Also restore graphics settings",
      preserveHmChannels: "Keep Hollyman stadium/city channels",
      title: "Uninstall Hollyman Skin?",
      body: "The original bundles are restored and the skin files this app installed are removed. Your saves and other skins are not touched.",
      switchFirst: "Switch to the default skin in the game's Preferences first, if Hollyman Skin is selected.",
      confirm: "Uninstall",
    },
    verifying: {
      title: "Steam is verifying the game files",
      body: "Steam shows its own progress and downloads anything that is missing or changed. This can take a few minutes.",
      next: "When Steam says it has finished, come back here and choose Check again on Home.",
    },
    steamFailed: "Steam could not be asked",
    verify: {
      title: "Verify game files with Steam?",
      body: "Steam checks every Football Manager 27 file and downloads fresh copies of any that are missing or changed.",
      withSkin:
        "That includes the Hollyman Skin bundles, which Steam swaps back for the game's originals. Install Hollyman Skin again here afterwards.",
      withoutSkin: "Changes other mods made to the game's own files are undone as well.",
      untouched: "Your saves, skins folder and backups are not touched.",
      confirm: "Verify with Steam",
    },
    badFolder: "That folder will not work",
    badFile: "That file will not work",
    openFailed: "Could not open the folder",
    trophiesFailed: "The trophies were not set up",
    undoFailed: "The trophy setup was not undone",
    trophiesDone: {
      title: (count: number) => `${n(count)} ${count === 1 ? "trophy is" : "trophies are"} set up`,
      renamed: (count: number) =>
        `${n(count)} ${count === 1 ? "image" : "images"} renamed to <id>_trophy.png, and config.xml maps them for Hollyman Skin.`,
      alreadyNamed: "The images already had the right names. config.xml maps them for Hollyman Skin.",
      unmatched: (count: number) =>
        count === 1
          ? "1 image could not be matched to a competition, so it was left alone."
          : `${n(count)} images could not be matched to a competition, so they were left alone.`,
      reload: "If Football Manager 27 is open, use Reload Skin or restart the game to see them.",
    },
    installPack: {
      title: "Install this trophy pack?",
      found: (count: number) =>
        `${n(count)} ${count === 1 ? "trophy" : "trophies"} found. The images are copied to graphics/trophy in your user folder, renamed to <id>_trophy.png and mapped in config.xml for Hollyman Skin.`,
      body: "Its images are copied to graphics/trophy in your user folder, renamed to <id>_trophy.png and mapped in config.xml for Hollyman Skin.",
      kept: "Images already there are kept, unless the pack has a newer one for the same competition.",
      confirm: "Install",
    },
    setUp: {
      title: "Set up this folder?",
      found: (count: number) => `${n(count)} ${count === 1 ? "trophy" : "trophies"} found.`,
      rename: (count: number) =>
        count === 1
          ? "1 image is renamed to <id>_trophy.png where it is, and config.xml is rewritten to map them for Hollyman Skin."
          : `${n(count)} images are renamed to <id>_trophy.png where they are, and config.xml is rewritten to map them for Hollyman Skin.`,
      rewrite: "config.xml is rewritten to map them for Hollyman Skin.",
      undoable: "The original config.xml is kept beside the new one, and Undo puts the folder back as it was.",
      badNameBody: "Football Manager 27 does not show trophies from a folder with that name. Rename it to trophy first, then choose it again.",
      confirm: "Set up",
    },
    undo: {
      title: "Undo the trophy setup?",
      body: "The images get their original names back and the original config.xml is restored. No images are removed. Hollyman Skin shows its built-in trophy until the folder is set up again.",
      confirm: "Undo",
      doneTitle: "The trophy folder is back as it was",
      renamed: (count: number) => `${n(count)} ${count === 1 ? "image" : "images"} renamed back`,
      configRestored: ", and the original config.xml restored.",
      end: ".",
    },
    noTrophies: {
      title: "No trophies were found there",
      body: "A trophy pack has PNG images named by competition ID, such as 11.png, or a config.xml that maps them to competitions.",
    },
    alreadySetUp: {
      title: "That folder is already set up",
      body: (count: number) =>
        `${n(count)} ${count === 1 ? "trophy is" : "trophies are"} named and mapped for Hollyman Skin. There is nothing to do.`,
      badNameBody:
        "Football Manager 27 does not show trophies from a folder with that name. Close the game, then rename it to trophy.",
    },
  },

  /**
   * Messages from the app's engine. The engine writes them in English (see
   * core/src/error.rs), and the app swaps in these when it recognises one.
   * Anything it does not recognise is shown as the engine wrote it.
   */
  engine: {
    network: (reason: string) => `Could not reach the release server (${reason}). Check your connection and try again.`,
    signature: (reason: string) =>
      `The release manifest failed its signature check (${reason}). Nothing was changed. Try again later.`,
    manifest: (reason: string) => `The release manifest is not valid (${reason}). Nothing was changed. Try again later.`,
    hashMismatch: (name: string) => `${name} did not match its expected checksum. Nothing was changed. Try again.`,
    gameRunning: "Football Manager 27 is running. Close the game and try again.",
    notWritable: (path: string, hint: string) => `Hollyman Skin Companion cannot write to ${path}. ${hint}`,
    hintGamePass:
      "Game Pass keeps this folder locked, so Hollyman Skin Companion cannot change it. Use the manual steps in the README instead.",
    hintAdmin: "Restart Hollyman Skin Companion as administrator and try again.",
    hintMac: "Open System Settings > Privacy & Security > App Management, allow Hollyman Skin Companion, then try again.",
    hintFolder: "Check the folder exists and is not read-only, or choose another folder in Settings.",
    blocked: (count: number) =>
      count === 1
        ? "1 game file does not match a supported game build. The game has updated, or another mod has changed it."
        : `${n(count)} game files do not match a supported game build. The game has updated, or another mod has changed them.`,
    missingGameFiles: (count: number) =>
      count === 1
        ? "1 game file is missing. In Steam, use Verify integrity of game files, then try again."
        : `${n(count)} game files are missing. In Steam, use Verify integrity of game files, then try again.`,
    cancelled: "Cancelled. Nothing was changed.",
    noGame: "Football Manager 27 was not found. Choose the game folder in Settings.",
    noUserDir: "The Football Manager 27 user folder was not found. Choose it in Settings.",
    appTooOld: (required: string, running: string) =>
      `This release needs Hollyman Skin Companion ${required} or newer. You have ${running}. Update the app first.`,
    gameTooOld: (game: string, required: string) =>
      `Football Manager 27 is on ${game}, and this release needs ${required} or newer. Nothing was changed. Update the game, then try again.`,
    platformNotReleased: (platform: string) => `This release has no bundles for ${platform} yet.`,
    noRelease: "No release information is loaded yet. Check your connection and try again.",
  },
  themes: {
    title: "Themes & Club Variants",
    subtitle: "Switch Hollyman Skin colour palettes and club editions instantly on Windows & macOS — zero game bundle edits.",
    openThemes: "Themes & Variants",
    filterLabel: "Theme categories",
    searchPlaceholder: "Search clubs or themes...",
    filters: { all: "All", signature: "Signature", club: "World Leagues", special: "Special" },
    leagueLabel: "League folders",
    backToLeagues: "All leagues",
    selectLeagueHint: "Select a league folder to browse its club skins.",
    clubCount: (count: number) => `${count} ${count === 1 ? "club" : "clubs"}`,
    leagues: {
      bundesliga: "Bundesliga",
      "premier-league": "Premier League",
      "serie-a": "Serie A",
      "la-liga": "La Liga",
      "super-lig": "Süper Lig",
      brasileirao: "Brazilian Série A",
      "primeira-liga": "Liga Portugal",
    },
    active: "Active",
    apply: "Apply",
    applied: "Active",
    applying: "Applying...",
    notInstalledTitle: "Hollyman Skin is not installed yet",
    notInstalledBody: "Install Hollyman Skin first so your chosen colour or club variant can be written directly into FM27.",
    installFirst: "Install Hollyman Skin",
    reloadHint: "After switching themes, click Reload Skin in Football Manager 27 Preferences (or restart the game) to see the new colours.",
  },
  fixtureArt: {
    title: "25-League Fixture Art",
    intro: "Custom competition accents and match-card header hooks for 25 major leagues & cups, including Turkish Super Lig, Premier League, LaLiga, Serie A, Bundesliga and Ligue 1.",
    enabled: "Enabled",
    disabled: "Disabled",
    enable: "Enable Fixture Art",
    disable: "Disable",
    openFolder: "Open competitions folder",
    customHint: "Optional: drop custom JPG/PNG banners named by competition ID (e.g. 130286.jpg for Turkish Super Lig) into assets/competitions.",
  },
  quickAdvance: {
    title: "Quick Advance Bar",
    intro: "Optional left-side quick-advance strip in the top sub-navigation bar: skip 7 Days, 30 Days, or advance straight to Next Match (stops automatically on matchday).",
    enabled: "Enabled",
    disabled: "Disabled",
    enable: "Enable Quick Advance",
    disable: "Disable & Restore",
    working: "Applying...",
    buttonsLabel: "Visible buttons (pick any combination)",
    btn7d: "7 Days",
    btn30d: "30 Days",
    btnMatch: "Return on Next Match",
    safetyNote: "Automatic backup is created before enabling. Disabling or uninstalling restores FM27's exact original game file. Close FM27 before toggling.",
    closeGameHint: "Close Football Manager 27 before enabling or disabling.",
  },
};

export type Strings = typeof en;

export default en;
