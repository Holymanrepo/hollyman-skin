import type { Strings } from "./en";

const n = (value: number) => value.toLocaleString("fr");

const fr: Strings = {
  nav: {
    sections: "Sections",
    home: "Accueil",
    themes: "Thèmes",
    changelog: "Journal",
    extras: "Extras",
    guide: "Guide",
    settings: "Paramètres",
    minimise: "Réduire",
    maximise: "Agrandir",
    restore: "Restaurer",
    close: "Fermer",
  },

  common: {
    cancel: "Annuler",
    done: "Terminé",
    checkAgain: "Vérifier à nouveau",
    tryAgain: "Réessayer",
    change: "Modifier",
    chooseFolder: "Choisir un dossier",
    notFound: "Introuvable",
    unknown: "Inconnu",
    none: "Aucun",
    dismiss: "Ignorer",
    verifyGameFiles: "Vérifier les fichiers du jeu",
    updateTheApp: "Mettre à jour l’application",
    openManualSteps: "Ouvrir les étapes manuelles",
    or: (items: string[]) =>
      items.length < 2 ? items.join("") : `${items.slice(0, -1).join(", ")} ou ${items[items.length - 1]}`,
  },

  stores: {
    steam: "Steam",
    epic: "Epic Games",
    gamePass: "Game Pass",
    manual: "Choisi par vous",
  },

  tasks: {
    install: "Installation de Hollyman Skin",
    restore: "Restauration des bundles d’origine",
    uninstall: "Désinstallation de Hollyman Skin",
    appUpdate: "Mise à jour de Hollyman Skin Companion",
    trophies: "Configuration des trophées",
    trophyUndo: "Annulation de la configuration des trophées",
  },

  progress: {
    gettingReady: "Préparation",
    cancelling: "Annulation",
    details: "Détails",
    hideDetails: "Masquer les détails",
    almostDone: "Presque terminé. Gardez l’application ouverte.",
    nothingLogged: "Rien dans le journal pour l’instant.",
    downloadingApp: "Téléchargement de l’application",
    restarting: "Redémarrage",
    steps: {
      checking: "Vérification des fichiers du jeu",
      downloading: "Téléchargement",
      backingUp: "Sauvegarde des bundles d’origine",
      staging: "Préparation des fichiers",
      swapping: "Installation",
      finishing: "Finalisation",
      restoring: "Restauration des bundles d’origine",
      copying: "Copie des images de trophées",
      configuring: "Configuration des trophées",
    },
  },

  home: {
    checking: "Vérification de vos fichiers du jeu",
    yourLauncher: "votre launcher",
    installAnyway: "Installer quand même",
    viewChangelog: "Voir le journal des modifications",
    failed: "Ça n’a pas fonctionné",
    restartAsAdmin: "Redémarrer en tant qu’administrateur",
    howToVerify: "Comment vérifier les fichiers du jeu",

    installFromZip: "Installer depuis un ZIP",
    facts: {
      installed: "Installée",
      latest: "Dernière",
      gameVersion: "Version du jeu",
      game: "Jeu",
      gameFrom: (store: string) => `Jeu, ${store}`,
      latestOn: (version: string, date: string) => `${version}, ${date}`,
    },

    notInstalled: {
      status: "Non installé",
      headline: (version: string) => `Installer Hollyman Skin ${version}`,
      body: (size: string) =>
        `Télécharge ${size}. Les bundles d’origine du jeu sont d’abord sauvegardés, et un clic suffit pour les remettre.`,
      button: "Installer",
    },
    updateAvailable: {
      status: "Mise à jour disponible",
      headline: (version: string) => `Hollyman Skin ${version} est prêt`,
      body: (size: string) => `Télécharge ${size}. Seuls les fichiers modifiés sont remplacés.`,
      button: (version: string) => `Mettre à jour vers ${version}`,
    },
    repair: {
      status: "Réparation nécessaire",
      headline: "Certains fichiers ont changé",
      body: (count: number, version: string, size: string) =>
        count <= 1
          ? `${n(count)} élément ne correspond plus à Hollyman Skin ${version}. La réparation télécharge ${size} et le remet en ordre.`
          : `${n(count)} éléments ne correspondent plus à Hollyman Skin ${version}. La réparation télécharge ${size} et les remet en ordre.`,
      button: "Réparer",
    },
    upToDate: {
      status: "À jour",
      headline: (version: string) => `Hollyman Skin ${version} est installé`,
      body: "Ouvrez Football Manager 27, allez dans les Préférences et choisissez Hollyman Skin comme skin.",
      button: "À jour",
    },
    missingFiles: {
      status: "Fichiers du jeu manquants",
      headline: "Des fichiers du jeu manquent",
      body: (count: number, fix: string) =>
        count <= 1
          ? `${n(count)} bundle est introuvable dans le dossier du jeu. ${fix}, puis vérifiez à nouveau.`
          : `${n(count)} bundles sont introuvables dans le dossier du jeu. ${fix}, puis vérifiez à nouveau.`,
      fixSteam: "Vérifiez les fichiers du jeu avec Steam",
      fixLauncher: (launcher: string) => `Vérifiez ou réparez le jeu dans ${launcher}`,
    },
    filesChanged: {
      status: "Fichiers du jeu modifiés",
      headline: "Des fichiers du jeu ne correspondent pas",
      body: (gameVersion: string, version: string, count: number, launcher: string) =>
        count <= 1
          ? `Votre jeu est en version ${gameVersion}, prise en charge par Hollyman Skin ${version}, mais ${n(count)} bundle n’est pas celui d’origine. Un autre mod l’a peut-être modifié. Dans ${launcher}, vérifiez les fichiers du jeu, puis vérifiez à nouveau ici.`
          : `Votre jeu est en version ${gameVersion}, prise en charge par Hollyman Skin ${version}, mais ${n(count)} bundles ne sont pas ceux d’origine. Un autre mod les a peut-être modifiés. Dans ${launcher}, vérifiez les fichiers du jeu, puis vérifiez à nouveau ici.`,
    },
    waiting: {
      status: "En attente d’une mise à jour de Hollyman",
      headline: (gameVersion: string) => `Football Manager est maintenant en version ${gameVersion}`,
      body: (version: string, builds: string, gameVersion: string) =>
        `Hollyman Skin ${version} a été conçu pour la version ${builds}, et ses bundles ont besoin d’une mise à jour pour la version ${gameVersion}. Le dossier du skin continue de fonctionner en attendant, et cette application proposera la mise à jour dès sa sortie.`,
      headlineUnknown: "Le jeu a été mis à jour",
      bodyUnknown:
        "Les bundles de Hollyman Skin ont besoin d’une nouvelle version pour cette version du jeu. Le dossier du skin continue de fonctionner en attendant, et cette application proposera la mise à jour dès sa sortie.",
    },
    gameTooOld: {
      status: "Mise à jour du jeu nécessaire",
      headline: (builds: string) => `Mettez Football Manager à jour vers la version ${builds}`,
      body: (gameVersion: string, version: string, builds: string, launcher: string) =>
        `Votre jeu est en version ${gameVersion}. Hollyman Skin ${version} a besoin de la version ${builds} et ne fonctionne pas sur les versions antérieures, il ne peut donc pas encore être installé. Mettez le jeu à jour dans ${launcher}, puis vérifiez à nouveau.`,
    },
    noManifest: {
      status: "Hors ligne",
      headline: "Les informations de version ne sont pas disponibles",
      body: "Vérifiez votre connexion et réessayez.",
    },
    appUpdateRequired: {
      status: "Mise à jour de l’application nécessaire",
      headline: "Mettez d’abord Hollyman Skin Companion à jour",
      body: (version: string, minApp: string, running: string) =>
        `Hollyman Skin ${version} nécessite Hollyman Skin Companion ${minApp} ou plus récent. Vous avez la version ${running}.`,
      button: (version: string) => `Mettre l’application à jour vers ${version}`,
    },
    platformNotReleased: {
      status: "Pas encore disponible",
      headlineMac: "Pas encore de bundles pour macOS",
      headlineWin: "Pas encore de bundles pour Windows",
      body: (version: string) =>
        `Hollyman Skin ${version} n’a pas été publié pour cette plateforme. Vérifiez à nouveau après la prochaine version.`,
    },

    gameRunning: {
      title: "Football Manager 27 est ouvert",
      body: "Fermez le jeu avant d’installer. Les fichiers ne peuvent pas être remplacés tant qu’il est ouvert.",
    },
    recovered: {
      title: "Une installation précédente n’a pas abouti",
      body: "Les fichiers d’origine ont été remis en place, le jeu est donc comme avant. Vous pouvez recommencer.",
    },
    gamePass: {
      title: "Cela ressemble à une installation Game Pass",
      body: "Game Pass verrouille souvent le dossier du jeu. Si l’installation ne peut pas y écrire, suivez les étapes manuelles.",
    },
    devCopy:
      "Le dossier du skin est une copie de travail git : l’application n’y touche pas et ne gère que les bundles.",
    stale: "Vous êtes hors ligne. Voici les dernières informations de version enregistrées par l’application.",
    appUpdate: (version: string) => `Hollyman Skin Companion ${version} est disponible`,

    untested: {
      title: (gameVersion: string) => `Non testé avec Football Manager ${gameVersion}`,
      release: (version: string, builds: string) =>
        `Hollyman Skin ${version} a été conçu pour Football Manager ${builds}.`,
      installed:
        "Les fichiers installés correspondent toujours, le skin peut donc fonctionner tel quel. Si des écrans s’affichent mal, restaurez les fichiers d’origine dans les Paramètres et attendez la prochaine version de Hollyman.",
      notInstalled:
        "Les fichiers du jeu qu’il remplace sont identiques dans votre version, il peut donc être installé, mais il n’a pas été testé dessus. Si des écrans s’affichent mal, un clic dans les Paramètres remet les originaux.",
    },
  },

  firstRun: {
    title: "Trouvez votre jeu",
    several:
      "Plusieurs installations de Football Manager 27 ont été trouvées. Choisissez celle où installer Hollyman Skin.",
    notFound:
      "Football Manager 27 est introuvable aux emplacements habituels. Choisissez le dossier où il est installé.",
    oneMore: "Le jeu a été trouvé. Il manque encore un dossier.",
    gameFolder: "Dossier du jeu",
    useThis: "Utiliser celui-ci",
    pickMac: "Choisissez l’application Football Manager 27, ou le dossier qui la contient.",
    pickWin: "Choisissez le dossier qui contient fm.exe. Dans Steam : Gérer, puis Parcourir les fichiers locaux.",
    userFolder: "Dossier de données utilisateur",
    userHelp:
      "C’est le dossier qui contient vos parties sauvegardées, vos skins et vos graphismes. Si vous n’avez pas encore lancé le jeu, lancez-le une fois pour que le dossier soit créé.",
  },

  changelog: {
    title: "Journal des modifications",
    openOnGitHub: "Ouvrir la version sur GitHub",
    emptyTitle: "Pas encore de notes de version",
    emptyBody:
      "Les notes de version s’affichent ici une fois que l’application a chargé les informations de la dernière version.",
    installed: "Installée",
    latest: "Dernière",
  },

  extras: {
    title: "Extras",
    slotsTitle: "Emplacements graphiques",
    slotsIntro: "Choisissez chaque dossier vous-même. Rien n'est analysé avant votre choix.",
    slots: {
      stadiumBg: { title: "Fonds de stade", body: "Photo extérieure du stade pour FEA TV et la vue d'ensemble du club." },
      stadiumIn: { title: "Intérieurs de stade", body: "Photo intérieure du stade, associée par club et par stade." },
      city: { title: "Images de ville", body: "Photo de la ville du club pour la carte de ville." },
      trophy: { title: "Trophées", body: "Pack de trophées avec les images des compétitions." },
    },
    slotReady: "Prêt",
    slotWarning: "À vérifier",
    slotEmpty: "Non sélectionné",
    slotNoPath: "Aucun dossier sélectionné.",
    slotMapped: (count: number) => `${n(count)} associés`,
    slotUnresolved: (count: number) => `${n(count)} non résolus`,
    slotConflicts: (count: number) => `packs en conflit : ${count}`,
    slotNativeBackgrounds: (count: number) => `${n(count)} fond(s) natif(s) conservés`,
    slotChooseFolder: "Choisir un dossier",
    slotChooseConfig: "Choisir config.xml",
    slotChooseRecovery: "Choisir le config de récupération",
    slotRecoveryReady: "Config de récupération prêt - utilisé seulement sans sauvegarde Hollyman.",
    slotClear: "Retirer",
    slotFallbackWarning: "Les liens intermédiaires sont conservés dans un dossier externe. Pour les photos en jeu, gardez le pack dans graphics.",
    slotDetails: "Détails",
    slotCopyPath: "Copier le chemin",
    slotCopied: "Copié",
    slotDuplicateConfig: "Ce config.xml est déjà sélectionné dans l'autre emplacement de stade.",
    slotUnresolvedKept: (count: number) =>
      `${n(count)} image(s) n'ont pas pu être associées à une compétition. Les fichiers n'ont pas été supprimés, seulement signalés.`,
    slotReloadHint: "Après un changement, dans FM27 : Vider le cache → Recharger le skin.",
    cleanupTitle: "Restes d'anciennes versions",
    cleanupIntro: "Supprime les anciennes sauvegardes du Companion, les archives de liens et les dossiers de liens inutilisés. Vos packs graphiques et la version actuelle sont conservés.",
    cleanupButton: "Nettoyer les anciens restes",
    cleanupReport: (exe: number, archives: number, links: number, fields: number, entries: number, bytes: string, failed: number) =>
      `${exe} sauvegarde(s) EXE, ${archives} archive(s) de liens et ${links} dossier(s) de liens supprimés ; ${fields} champ(s) d'état et ${entries} entrée(s) de slot nettoyés ; ${bytes} libérés${failed ? ` ; ${failed} élément(s) en échec` : ""}.`,
    trophies: "Trophées",
    intro:
      "Hollyman Skin affiche le trophée de chaque compétition si vous avez un pack de trophées. Sans pack, il affiche un trophée intégré.",
    noUserDirTitle: "Le dossier de données utilisateur n’est pas encore connu",
    noUserDirBody:
      "Les trophées vont dans son dossier graphics. Choisissez d’abord le dossier de données utilisateur dans les Paramètres.",
    yourPack: "Votre pack de trophées",
    openFolder: "Ouvrir le dossier des trophées",
    undo: "Annuler",
    setUp: "Configurer",
    noPack: "Pas encore de pack de trophées. Suivez les étapes ci-dessous pour en ajouter un.",
    badNameTitle: "Un dossier nommé trophies ne fonctionne pas dans le jeu",
    badNameBody:
      "Football Manager 27 n’affiche pas les trophées d’un dossier portant ce nom. Fermez le jeu, puis renommez le dossier en trophy, ou réinstallez le pack ci-dessous et supprimez l’ancien dossier.",
    updatePack: "Mettre à jour ou remplacer le pack",
    addPack: "Ajouter un pack",
    downloadPack: "Télécharger le Trophies Megapack de sortitoutsi",
    recommended: "Recommandé",
    otherPacks:
      "Les autres packs fonctionnent aussi si leurs images portent l’ID de la compétition ou sont associées dans un config.xml.",
    getPack: "Récupérez le pack",
    installZip: "Installez le ZIP",
    installZipBody: "Ses images sont copiées dans graphics/trophy, renommées et associées pour Hollyman Skin.",
    chooseZip: "Choisir le ZIP",
    ownFolder: "Vous avez extrait un pack vous-même, ou vous avez déjà un dossier trophy dans graphics ?",
    useFolder: "Utiliser un dossier",
    states: {
      ready: "Prêt",
      needsSetup: "À configurer",
      empty: "Vide",
      missing: "Non installé",
    },
    noImages: "Aucune image de trophée trouvée",
    trophyCount: (count: number) => `${n(count)} ${count <= 1 ? "trophée" : "trophées"}`,
    unmatched: (count: number) => `${n(count)} ${count <= 1 ? "non associé" : "non associés"}`,
    stadiumsTitle: "Stades FEA TV",
    stadiumsIntro:
      "Affiche le véritable stade de chaque match dans FEA TV sur le Portail et le Calendrier. Configure automatiquement graphics/Stadium/config.xml.",
    stadiumsYourPack: "Votre pack de stades",
    stadiumsNoPack:
      "Aucun pack détecté dans graphics/Stadium. Téléchargez le pack ci-dessous ou choisissez un dossier existant.",
    stadiumsDownloadTitle: "Télécharger le sortitoutsi Backgrounds Megapack",
    stadiumsDownloadBody:
      "Fonctionne automatiquement avec sortitoutsi Backgrounds Megapack (IDs de clubs) et les packs par ID de stade (stadium_<ID>.jpg).",
    stadiumsOwnFolder: "Vous avez déjà un pack de stades dans un autre dossier de graphics ?",
    stadiumsOpenFolder: "Ouvrir le dossier des stades",
    stadiumsStats: (clubs: number, images: number) => `${n(clubs)} clubs associés · ${n(images)} images`,
    stadiumsDoneTitle: (clubs: number) => `${n(clubs)} stades configurés`,
    stadiumsDoneBody: "config.xml a été mis à jour pour FEA TV. Redémarrez FM27 pour voir les stades.",
    stadiumsUndoTitle: "Configuration des stades annulée",
    stadiumsUndoBody: "Le fichier config.xml d’origine a été restauré.",
    stadiumsPicker: "Choisir un dossier de stades",
    startupTitle: "Démarrage plus rapide",
    startupIntro:
      "Saute l'attente de la vidéo d'introduction et le délai de l'avertissement de photosensibilité. Le fichier d'origine du jeu est sauvegardé et restaurable en un clic.",
    startupEnable: "Activer",
    startupRestore: "Restaurer",
    startupOn: "Activé",
    startupOff: "Désactivé",
    gfxHubTitle: "Gestionnaire Graphique Tout-en-Un",
    gfxHubIntro:
      "Analyse automatiquement votre dossier graphics FM27 (Visages, Maillots 2D, Stades, Villes et Trophées), configure config.xml par club et permet d’installer les packs manquants depuis sortitoutsi.net.",
    gfxHubAutoSetup: "Tout analyser et configurer",
    gfxHubShowDetails: "Afficher les détails",
    gfxHubHideDetails: "Masquer les détails",
    gfxHubSources: (n: number) => `${n} dossier(s) source`,
    gfxHubConflicts: (n: number) => `${n} pack(s) en conflit`,
    gfxHubUnresolved: (n: number) => `${n} image(s) non résolue(s)`,
    gfxHubCentralOwner: "Propriétaire central",
    gfxHubMappedItems: (n: number) => `${n} associé(s)`,
    gfxHubMoreSources: (n: number) => `+${n} dossier(s) - utilisez Copier le diagnostic pour la liste complète`,
    layoutTitle: "Arborescence et support",
    layoutIntro: "Vérifie où sont les dossiers graphiques et copie un rapport de diagnostic complet quand quelque chose ne s'affiche pas en jeu.",
    layoutFix: "Corriger l'arborescence",
    copyFullDiagnostics: "Copier le diagnostic complet",
    helpTitle: "Problèmes courants",
    helpDisk: "os error 112 / \"plus d'espace\" : libérez de l'espace sur le disque du dossier graphics, puis relancez l'analyse automatique.",
    helpReload: "Photos absentes en jeu : fermez FM, lancez Tout analyser et configurer, puis dans FM Préférences > Interface rechargez le skin.",
    helpConflicts: "Plusieurs packs : seul le propriétaire fournit un emplacement ; les autres sont listés comme conflits dans les détails.",
    helpExternal:
      "Les dossiers de stades et de villes choisis hors de graphics sont utilisés sur place : config.xml décide des chemins et seules les photos correspondantes sont liées dans le dossier central, donc un pack n'est jamais copié deux fois.",
    gfxHubSourceStates: {
      ready: "Prêt",
      superseded: "Remplacé par le propriétaire",
      needsSetup: "Configuration requise",
      missing: "Absent",
      empty: "Vide",
      external: "Dossier externe (utilisé sur place)",
    },
    layoutIssues: {
      graphicsFolder: "Dossier graphics trouvé",
      nestedGraphics: "Un dossier graphics est imbriqué dans graphics",
      stadiumLinks: "Le dossier de liens des stades est à plat",
      cityLinks: "Le dossier de liens des villes est à plat",
      stadiumLinksConfig: "Le config des liens de stades est lisible",
      cityLinksConfig: "Le config des liens de villes est lisible",
    },
    gfxHubCopyDiagnostics: "Copier le diagnostic",
    gfxHubDiagnosticsCopied: "Copié",
    gfxHubAutoDoneTitle: "Analyse terminée",
    gfxHubAutoDoneBody: (count: number) =>
      count > 0
        ? `${n(count)} pack(s) configuré(s) automatiquement. Redémarrez FM27.`
        : "Tous les packs graphiques détectés sont déjà prêts.",
    gfxHubInstallDoneTitle: "Pack graphique installé",
    gfxHubInstallDoneBody: (files: number) => `${n(files)} fichier(s) extrait(s) et config.xml mis à jour.`,
    gfxHubItems: (items: number, folders: number) => `${n(items)} associés · ${n(folders)} dossier(s)`,
    gfxHubCategories: {
      faces: "Visages des joueurs (Tactique & Profils)",
      kits: "Maillots 2D (Domicile / Extérieur / Third)",
      stadiums: "Stades",
      cities: "Photos des villes",
      trophies: "Trophées des compétitions",
    },
  },

  guide: {
    title: "Guide de mise à jour et d'utilisation",
    intro: "Le même livret que docs/UPDATE-BOOKLET.md, dans l'application. Il est tenu à jour avec README.md et les deux journaux de versions.",
    version: "2.0.0-alpha.18",
    updated: "Mis à jour le 18 décembre 2026",
    sections: {
      updates: {
        title: "1. Nouveautés",
        items: [
          {
            title: "Packs de stades et de villes depuis n'importe quel dossier ou disque",
            body: "Un dossier choisi hors de graphics est utilisé là où il se trouve. Companion configure son config.xml (l'original reste en config.xml.hollyman-backup) et ne lie que les photos correspondantes dans le dossier central : le pack n'est jamais copié deux fois. Sur le même disque ce sont des liens physiques ; sur un autre disque, Windows ne peut pas les créer et seules les photos correspondantes sont copiées.",
          },
          {
            title: "config.xml est la source des chemins",
            body: "Les config à la racine et imbriqués sous graphics sont lus. from= correspond sans tenir compte de la casse, avec ou sans extension, avec \\ ou /. to= comprend pictures/team|club|stadium/<id>/... ; les megapacks et configs personnalisés sont associés par id FM27 sans renommer les images.",
          },
          {
            title: "Un seul pack reste simple",
            body: "Avec un seul pack de stades ou de villes dans graphics et aucun dossier externe, son propre config.xml est propriétaire et aucun dossier de liens n'est créé. Un deuxième pack ou un dossier externe ramène le dossier de liens fusionné.",
          },
          {
            title: "Plus de conflits de noms",
            body: "Les images liées s'appellent hmstad_<id> / hmcity_<id> : elles ne partagent plus de racine entre elles ni avec les packs de logos ou de visages. FM27 indexe les graphiques par racine et écarte les doublons ; une carte pouvait alors dessiner le maillot par défaut.",
          },
          {
            title: "Images des cartes",
            body: "Les cartes stade et ville de la Vue d'ensemble du club, FEA TV et l'écran calendrier/matchs affichent les vraies photos. Vérifié sur la vue d'ensemble de Fenerbahçe.",
          },
          {
            title: "Annonces de skins et de mises à jour",
            body: "Un nouveau skin de club est annoncé une fois dans votre langue, et une nouvelle version de Companion ouvre une fenêtre fermable sur Accueil. La fermer ne la ramène pas pour la même version ; la version suivante s'annonce à nouveau.",
          },
          {
            title: "Fonds Braga et Vitória rétablis",
            body: "Les deux fonds de club reviennent à leurs versions alpha.11 déjà publiées après que Football Manager a cessé de répondre sur l'écran d'ouverture. L'annonce et la fenêtre de mise à jour de Companion restent inchangées.",
          },
          {
            title: "Canaux stade et ville compatibles ASF",
            body: "Les configs de stade qui mappent continent/<club> et de ville qui mappent nation/<club> sont désormais traduits vers les canaux hmstadium / hmcity de Hollyman. La vue alternative de stade (person/<club>) utilise aussi hmstadium, donc les packs de visages ne sont jamais touchés. Les enregistrements d'origine sont conservés et sauvegardés.",
          },
          {
            title: "Emplacements graphiques manuels",
            body: "Les cartes stade et ville n'acceptent plus qu'un config.xml. Choisissez le config de votre pack, vérifiez mapped / unresolved / packs en conflit, puis dans FM27 : Vider le cache et Recharger le skin. Les anciennes sauvegardes du Companion, les archives de liens et les dossiers de liens inutilisés sont nettoyés automatiquement, et la désinstallation peut restaurer vos configs graphiques.",
          },
        ],
      },
      updating: {
        title: "2. Comment mettre à jour une installation existante",
        steps: [
          "Enregistrez votre partie, puis fermez FM27 et Hollyman Skin Companion.",
          "Téléchargez le Companion 2.0.0-alpha.18 (installateur ou portable) et le pack de skin actuel.",
          "Installez le nouveau Companion par-dessus l'ancien ; gardez l'ancien EXE en .bak pour pouvoir revenir.",
          "Ouvrez Companion et cliquez sur Installer si le skin est plus ancien que l'application.",
          "Lancez Extras → Auto-Scan & Configure All et attendez la fin.",
          "Ouvrez FM27 : Préférences → Réinitialiser → Vider le cache.",
          "Préférences → Interface → Recharger le skin (aussi dans Détaillé → Audio et visuel). Redémarrez FM une fois si besoin.",
          "Vérifiez les cartes de la Vue d'ensemble du club, FEA TV et l'écran calendrier/matchs.",
        ],
        after: "Vous pouvez réactiver le cache une fois les graphiques visibles. Répétez les étapes de cache et de rechargement à chaque nouvel ajout de graphiques.",
      },
      backups: {
        title: "3. Sauvegardes et restauration",
        items: [
          {
            title: "config.xml.hollyman-backup",
            body: "Se trouve à côté de chaque config modifié par Companion et contient le texte d'origine.",
          },
          {
            title: "Hollyman Stadium Links / Hollyman City Links",
            body: "Dossiers centraux avec config.xml, liens team/, links.tsv (pack d'origine de chaque photo) et hm-tv-fallback.jpg.",
          },
          {
            title: "Fichiers .bak de Companion",
            body: "hollyman-companion.exe.bak-... dans %LOCALAPPDATA%\\Hollyman Skin Companion.",
          },
          {
            title: "Sauvegardes des bundles du jeu",
            body: "Dans backups\\<platform>, nommées par SHA-256 et enregistrées dans state.json.",
          },
        ],
        steps: [
          "Fermez FM27 et Companion.",
          "Copiez config.xml.hollyman-backup sur config.xml dans les packs de stades et de villes.",
          "Pour rendre un dossier de liens propriétaire, restaurez son propre config.xml.hollyman-backup.",
          "Pour retirer un dossier externe, supprimez externalStadiumDirs / externalCityDirs de state.json.",
          "Copiez le hollyman-companion.exe.bak-... voulu sur hollyman-companion.exe.",
          "Ouvrez FM27 et répétez Vider le cache → Recharger le skin.",
        ],
      },
    },
    future: {
      title: "Pour les prochaines versions",
      body: "Chaque version met à jour ces trois sections dans les 7 langues avec docs/UPDATE-BOOKLET.md, README.md et les deux journaux. L'ordre des sections ne change jamais.",
    },
  },

  settings: {
    title: "Paramètres",
    fontTitle: "Police",
    fontAlphabet: "Alphabet",
    fontAuto: "Automatique",
    fontLatin: "Latin",
    fontGreek: "Grec",
    fontCyrillic: "Cyrillique",
    fontIntro: "Change la police des cartes et panneaux de Hollyman. Le texte du jeu reste inchangé.",
    fontDefault: "Police du jeu",
    fontApply: "Appliquer",
    fontActive: (name: string) => `Active : ${name}`,
    fontDefaultHint: "La police du jeu est utilisée.",
    folders: "Dossiers",
    gameFolder: "Dossier du jeu",
    gameDetail: (store: string, version: string | null) => (version ? `${store}, version ${version}` : store),
    openGameFolder: "Ouvrir le dossier du jeu",
    userFolder: "Dossier de données utilisateur",
    userDetail: "Hollyman Skin va dans son dossier skins",
    openUserFolder: "Ouvrir le dossier de données utilisateur",
    backups: "Sauvegardes",
    originalBundles: "Bundles d’origine",
    backupSize: (files: number, size: string) => `${n(files)} ${files <= 1 ? "fichier" : "fichiers"}, ${size}`,
    nothingBackedUp: "Rien n’est encore sauvegardé",
    openBackupFolder: "Ouvrir le dossier de sauvegarde",
    restoreTitle: "Restaurer les bundles d’origine",
    restoreBody:
      "Remet les bundles du jeu en place et garde le dossier du skin. Un fichier que le jeu a déjà remplacé n’est pas touché.",
    restore: "Restaurer",
    verifyTitle: "Vérifier les fichiers du jeu avec Steam",
    verifyBody:
      "Steam remplace tout fichier du jeu manquant ou modifié, y compris les bundles de Hollyman Skin. Utilisez-le quand le jeu ne se charge plus ou que des fichiers sont signalés comme modifiés.",
    verify: "Vérifier",
    uninstallTitle: "Désinstaller Hollyman Skin",
    uninstallBody:
      "Restaure les bundles d’origine et supprime les fichiers du skin installés par cette application. Rien d’autre n’est supprimé.",
    uninstall: "Désinstaller",
    closeGame: "Fermez Football Manager 27 pour restaurer ou désinstaller.",
    app: "Application",
    appTitle: (version: string) => `Hollyman Skin Companion ${version}`,
    appAvailable: (version: string) => `La version ${version} est disponible.`,
    appChecks:
      "L’application recherche une nouvelle version à chaque ouverture. Rien ne s’installe sans que vous appuyiez sur un bouton.",
    latestVersion: "Vous avez la dernière version.",
    checkFailed:
      "Impossible de rechercher une mise à jour de l’application. Vérifiez votre connexion et réessayez.",
    checking: "Vérification",
    checkForUpdates: "Rechercher des mises à jour",
    language: "Langue",
    languageBody: "La langue de l’application. Les notes de version et le journal restent en anglais.",
    logs: "Journaux",
    logsBody:
      "Un fichier texte qui retrace ce que l’application a fait. Joignez-le quand vous signalez un problème. Il contient des chemins de fichiers et rien d’autre vous concernant.",
    openLogFolder: "Ouvrir le dossier des journaux",
    privacy:
      "Hollyman Skin Companion se connecte uniquement à GitHub, pour lire la liste des versions et télécharger les fichiers. Il n’envoie aucune donnée vous concernant. Polices : Big Shoulders et Geist, sous licence SIL Open Font License.",
  },

  pickers: {
    gameFolder: "Choisissez le dossier de Football Manager 27",
    userFolder: "Choisissez le dossier de données utilisateur de Football Manager 27",
    trophyPack: "Choisissez un pack de trophées",
    trophyFolder: "Choisissez un dossier de trophées",
  },

  updatePrompt: {
    title: (version: string) => `Mettre à jour vers ${version} ?`,
    intro: "Nouveautés :",
    noNotes: "Aucune note de version n'a été fournie pour cette version.",
    confirm: "Télécharger et installer",
  },

  /** Standard d'annonce permanent : les nouveaux skins sont signalés une fois dans la langue active. */
  notifications: {
    skinsTitle: "Nouveaux skins ajoutés",
    skinsBody: (names: string) => `De nouveaux skins de club sont prêts : ${names}.`,
    skinsAction: "Ouvrir les thèmes",
  },
  updatePopup: {
    title: (version: string) => `Hollyman Skin Companion ${version} est disponible`,
    body: "Une nouvelle version est disponible. Les notes de version s'affichent avant tout téléchargement.",
    later: "Plus tard",
    updateNow: "Mettre à jour",
  },
  dialogs: {
    installed: {
      title: (version: string) => `Hollyman Skin ${version} est installé`,
      replaced: (count: number) =>
        count <= 1 ? `${n(count)} bundle remplacé` : `${n(count)} bundles remplacés`,
      noneReplaced: "Aucun bundle n’avait besoin d’être remplacé",
      skinUpdated: ", et le dossier du skin est à jour.",
      end: ".",
      next: "Ouvrez Football Manager 27, allez dans les Préférences et choisissez Hollyman Skin comme skin.",
      devCopy: "Le dossier du skin est une copie de travail git, il n’a donc pas été touché.",
    },
    restored: {
      titleUninstalled: "Hollyman Skin est désinstallé",
      titleRestored: "Bundles d’origine restaurés",
      restored: (count: number) =>
        count <= 1
          ? `${n(count)} bundle restauré depuis la sauvegarde.`
          : `${n(count)} bundles restaurés depuis la sauvegarde.`,
      noneRestored: "Aucun bundle n’avait besoin d’être restauré.",
      skinFilesRemoved: (count: number) =>
        count <= 1 ? `${n(count)} fichier du skin supprimé.` : `${n(count)} fichiers du skin supprimés.`,
      leftAlone: (count: number) =>
        count <= 1
          ? `${n(count)} fichier avait déjà été remplacé par le jeu, il n’a donc pas été touché.`
          : `${n(count)} fichiers avaient déjà été remplacés par le jeu, ils n’ont donc pas été touchés.`,
      missingBackup:
        "Il n’y a pas de sauvegarde pour les fichiers ci-dessous. Dans Steam, faites un clic droit sur Football Manager 27, puis choisissez Propriétés, Fichiers installés, Vérifier l’intégrité des fichiers du jeu pour les restaurer.",
      skinLeftAlone: "Le dossier du skin n’a pas été installé par cette application, il a donc été laissé en place.",
      switchSkin:
        "Si Hollyman Skin est toujours sélectionné dans le jeu, revenez au skin par défaut dans les Préférences.",
    },
    appUpdateFailed: (reason: string) =>
      `La mise à jour de l’application ne s’est pas installée (${reason}). Réessayez, ou téléchargez la dernière version sur GitHub.`,
    installAnyway: {
      title: "Installer quand même ?",
      body: (version: string) =>
        `Ces fichiers du jeu ne correspondent à aucune version du jeu pour laquelle Hollyman Skin ${version} a été conçu. Le jeu a sans doute été mis à jour, ou un autre mod les a modifiés.`,
      risk: "Les remplacer par des bundles conçus pour une autre version du jeu peut empêcher le jeu de se charger. Chaque fichier est d’abord sauvegardé, et Restaurer les bundles d’origine dans les Paramètres les remet en place.",
      safer: "Il est plus sûr d’attendre la prochaine version de Hollyman Skin.",
      confirm: "Installer quand même",
    },
    restore: {
      title: "Restaurer les bundles d’origine ?",
      body: "Les bundles du jeu sont recopiés depuis la sauvegarde. Le dossier du skin reste, mais Hollyman Skin ne s’affichera pas correctement sans ses bundles. Vous pouvez le réinstaller à tout moment.",
      confirm: "Restaurer",
    },
    uninstall: {
      restoreGraphics: "Restaurer aussi les réglages graphiques",
      preserveHmChannels: "Conserver les canaux stade/ville de Hollyman",
      title: "Désinstaller Hollyman Skin ?",
      body: "Les bundles d’origine sont restaurés et les fichiers du skin installés par cette application sont supprimés. Vos parties sauvegardées et vos autres skins ne sont pas touchés.",
      switchFirst:
        "Si Hollyman Skin est sélectionné, revenez d’abord au skin par défaut dans les Préférences du jeu.",
      confirm: "Désinstaller",
    },
    verifying: {
      title: "Steam vérifie les fichiers du jeu",
      body: "Steam affiche sa propre progression et télécharge tout ce qui manque ou a été modifié. Cela peut prendre quelques minutes.",
      next: "Quand Steam a terminé, revenez ici et choisissez Vérifier à nouveau dans Accueil.",
    },
    steamFailed: "Impossible de contacter Steam",
    verify: {
      title: "Vérifier les fichiers du jeu avec Steam ?",
      body: "Steam vérifie chaque fichier de Football Manager 27 et télécharge une copie neuve de ceux qui manquent ou ont été modifiés.",
      withSkin:
        "Cela inclut les bundles de Hollyman Skin, que Steam remplace par les originaux du jeu. Réinstallez ensuite Hollyman Skin ici.",
      withoutSkin: "Les modifications apportées aux fichiers du jeu par d’autres mods sont aussi annulées.",
      untouched: "Vos parties sauvegardées, votre dossier skins et vos sauvegardes ne sont pas touchés.",
      confirm: "Vérifier avec Steam",
    },
    badFolder: "Ce dossier ne convient pas",
    badFile: "Ce fichier ne convient pas",
    openFailed: "Impossible d’ouvrir le dossier",
    trophiesFailed: "Les trophées n’ont pas été configurés",
    undoFailed: "La configuration des trophées n’a pas été annulée",
    trophiesDone: {
      title: (count: number) =>
        count <= 1 ? `${n(count)} trophée est configuré` : `${n(count)} trophées sont configurés`,
      renamed: (count: number) =>
        count <= 1
          ? `${n(count)} image renommée en <id>_trophy.png, et config.xml l’associe pour Hollyman Skin.`
          : `${n(count)} images renommées en <id>_trophy.png, et config.xml les associe pour Hollyman Skin.`,
      alreadyNamed: "Les images avaient déjà les bons noms. config.xml les associe pour Hollyman Skin.",
      unmatched: (count: number) =>
        count <= 1
          ? `${n(count)} image n’a pu être associée à aucune compétition, elle n’a donc pas été touchée.`
          : `${n(count)} images n’ont pu être associées à aucune compétition, elles n’ont donc pas été touchées.`,
      reload:
        "Si Football Manager 27 est ouvert, utilisez Recharger le skin ou redémarrez le jeu pour les voir.",
    },
    installPack: {
      title: "Installer ce pack de trophées ?",
      found: (count: number) =>
        `${n(count)} ${count <= 1 ? "trophée trouvé" : "trophées trouvés"}. Les images sont copiées dans graphics/trophy, dans votre dossier de données utilisateur, renommées en <id>_trophy.png et associées dans config.xml pour Hollyman Skin.`,
      body: "Ses images sont copiées dans graphics/trophy, dans votre dossier de données utilisateur, renommées en <id>_trophy.png et associées dans config.xml pour Hollyman Skin.",
      kept: "Les images déjà présentes sont conservées, sauf si le pack en contient une plus récente pour la même compétition.",
      confirm: "Installer",
    },
    setUp: {
      title: "Configurer ce dossier ?",
      found: (count: number) => `${n(count)} ${count <= 1 ? "trophée trouvé" : "trophées trouvés"}.`,
      rename: (count: number) =>
        count <= 1
          ? `${n(count)} image est renommée en <id>_trophy.png sur place, et config.xml est réécrit pour les associer pour Hollyman Skin.`
          : `${n(count)} images sont renommées en <id>_trophy.png sur place, et config.xml est réécrit pour les associer pour Hollyman Skin.`,
      rewrite: "config.xml est réécrit pour les associer pour Hollyman Skin.",
      undoable:
        "Le config.xml d’origine est gardé à côté du nouveau, et Annuler remet le dossier comme il était.",
      badNameBody:
        "Football Manager 27 n’affiche pas les trophées d’un dossier portant ce nom. Renommez-le d’abord en trophy, puis choisissez-le à nouveau.",
      confirm: "Configurer",
    },
    undo: {
      title: "Annuler la configuration des trophées ?",
      body: "Les images retrouvent leur nom d’origine et le config.xml d’origine est restauré. Aucune image n’est supprimée. Hollyman Skin affiche son trophée intégré jusqu’à ce que le dossier soit de nouveau configuré.",
      confirm: "Annuler la configuration",
      doneTitle: "Le dossier des trophées est revenu à son état d’origine",
      renamed: (count: number) =>
        count <= 1
          ? `${n(count)} image a retrouvé son nom`
          : `${n(count)} images ont retrouvé leur nom`,
      configRestored: ", et le config.xml d’origine a été restauré.",
      end: ".",
    },
    noTrophies: {
      title: "Aucun trophée trouvé à cet endroit",
      body: "Un pack de trophées contient des images PNG nommées d’après l’ID de la compétition, comme 11.png, ou un config.xml qui les associe aux compétitions.",
    },
    alreadySetUp: {
      title: "Ce dossier est déjà configuré",
      body: (count: number) =>
        count <= 1
          ? `${n(count)} trophée est déjà nommé et associé pour Hollyman Skin. Il n’y a rien à faire.`
          : `${n(count)} trophées sont déjà nommés et associés pour Hollyman Skin. Il n’y a rien à faire.`,
      badNameBody:
        "Football Manager 27 n’affiche pas les trophées d’un dossier portant ce nom. Fermez le jeu, puis renommez-le en trophy.",
    },
  },

  engine: {
    network: (reason: string) =>
      `Impossible de joindre le serveur des versions (${reason}). Vérifiez votre connexion et réessayez.`,
    signature: (reason: string) =>
      `Le manifeste de la version n’a pas passé la vérification de signature (${reason}). Rien n’a été modifié. Réessayez plus tard.`,
    manifest: (reason: string) =>
      `Le manifeste de la version n’est pas valide (${reason}). Rien n’a été modifié. Réessayez plus tard.`,
    hashMismatch: (name: string) =>
      `${name} ne correspond pas à la somme de contrôle attendue. Rien n’a été modifié. Réessayez.`,
    gameRunning: "Football Manager 27 est ouvert. Fermez le jeu et réessayez.",
    notWritable: (path: string, hint: string) => `Hollyman Skin Companion ne peut pas écrire dans ${path}. ${hint}`,
    hintGamePass:
      "Game Pass verrouille ce dossier, Hollyman Skin Companion ne peut donc pas le modifier. Suivez plutôt les étapes manuelles du README.",
    hintAdmin: "Redémarrez Hollyman Skin Companion en tant qu’administrateur et réessayez.",
    hintMac:
      "Ouvrez Réglages Système > Confidentialité et sécurité > Gestion des apps, autorisez Hollyman Skin Companion, puis réessayez.",
    hintFolder:
      "Vérifiez que le dossier existe et n’est pas en lecture seule, ou choisissez un autre dossier dans les Paramètres.",
    blocked: (count: number) =>
      count <= 1
        ? `${n(count)} fichier du jeu ne correspond à aucune version du jeu prise en charge. Le jeu a été mis à jour, ou un autre mod l’a modifié.`
        : `${n(count)} fichiers du jeu ne correspondent à aucune version du jeu prise en charge. Le jeu a été mis à jour, ou un autre mod les a modifiés.`,
    missingGameFiles: (count: number) =>
      count <= 1
        ? `${n(count)} fichier du jeu manque. Dans Steam, utilisez Vérifier l’intégrité des fichiers du jeu, puis réessayez.`
        : `${n(count)} fichiers du jeu manquent. Dans Steam, utilisez Vérifier l’intégrité des fichiers du jeu, puis réessayez.`,
    cancelled: "Annulé. Rien n’a été modifié.",
    noGame: "Football Manager 27 est introuvable. Choisissez le dossier du jeu dans les Paramètres.",
    noUserDir:
      "Le dossier de données utilisateur de Football Manager 27 est introuvable. Choisissez-le dans les Paramètres.",
    appTooOld: (required: string, running: string) =>
      `Cette version nécessite Hollyman Skin Companion ${required} ou plus récent. Vous avez la version ${running}. Mettez d’abord l’application à jour.`,
    gameTooOld: (game: string, required: string) =>
      `Football Manager 27 est en version ${game}, et cette version de Hollyman nécessite la version ${required} ou plus récente. Rien n’a été modifié. Mettez le jeu à jour, puis réessayez.`,
    platformNotReleased: (platform: string) => `Cette version n’a pas encore de bundles pour ${platform}.`,
    noRelease:
      "Aucune information de version n’est encore chargée. Vérifiez votre connexion et réessayez.",
  },
  themes: {
    title: "Thèmes et Variantes Club",
    subtitle: "Changez les palettes de couleurs et éditions club de Hollyman Skin instantanément sur Windows et macOS.",
    openThemes: "Thèmes et Variantes",
    filterLabel: "Catégories de thèmes",
    searchPlaceholder: "Rechercher un club ou thème...",
    filters: { all: "Tous", signature: "Signature", club: "Ligues du monde", special: "Spécial" },
    leagueLabel: "Dossiers de ligues",
    backToLeagues: "Toutes les ligues",
    selectLeagueHint: "Sélectionnez un dossier de ligue pour parcourir les thèmes des clubs.",
    clubCount: (count: number) => `${count} ${count === 1 ? "club" : "clubs"}`,
    leagues: {
      bundesliga: "Bundesliga",
      "premier-league": "Premier League",
      "serie-a": "Serie A",
      "la-liga": "La Liga",
      "super-lig": "Süper Lig",
      brasileirao: "Brasileirão Série A",
      "primeira-liga": "Liga Portugal",
    },
    active: "Actif",
    apply: "Appliquer",
    applied: "Actif",
    applying: "Application...",
    notInstalledTitle: "Hollyman Skin n'est pas encore installé",
    notInstalledBody: "Installez d'abord Hollyman Skin pour appliquer votre variante dans FM27.",
    installFirst: "Installer Hollyman Skin",
    reloadHint: "Après le changement, rechargez le thème dans les Préférences de FM27 ou redémarrez le jeu.",
  },
  fixtureArt: {
    title: "Visuels de Match (25 Ligues)",
    intro: "Habillages de compétition pour 25 ligues et coupes majeures dont Ligue 1, Süper Lig, Premier League, LaLiga et Serie A.",
    enabled: "Activé",
    disabled: "Désactivé",
    enable: "Activer",
    disable: "Désactiver",
    openFolder: "Ouvrir le dossier des compétitions",
    customHint: "Optionnel : ajoutez des bannières JPG/PNG nommées par ID (ex. 130286.jpg) dans assets/competitions.",
  },
  quickAdvance: {
    title: "Barre d'Avance Rapide",
    intro: "Barre optionnelle à gauche de la sous-navigation supérieure : avancez de 7 jours, 30 jours ou jusqu'au prochain match (s'arrête automatiquement le jour du match).",
    enabled: "Activé",
    disabled: "Désactivé",
    enable: "Activer l'Avance Rapide",
    disable: "Désactiver et Restaurer",
    working: "Application...",
    buttonsLabel: "Boutons visibles (combinaison au choix)",
    btn7d: "7 jours",
    btn30d: "30 jours",
    btnMatch: "Revenir au prochain match",
    safetyNote: "Une sauvegarde automatique est créée avant l'activation. La désactivation ou désinstallation restaure le fichier d'origine de FM27. Fermez FM27 avant de basculer.",
    closeGameHint: "Fermez Football Manager 27 avant d'activer ou de désactiver.",
  },
};

export default fr;
