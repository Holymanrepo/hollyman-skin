import type { Strings } from "./en";

const n = (value: number) => value.toLocaleString("it");

const it: Strings = {
  nav: {
    sections: "Sezioni",
    home: "Home",
    themes: "Temi",
    changelog: "Modifiche",
    extras: "Extra",
    guide: "Guida",
    settings: "Impostazioni",
    minimise: "Riduci a icona",
    maximise: "Ingrandisci",
    restore: "Ripristina",
    close: "Chiudi",
  },

  common: {
    cancel: "Annulla",
    done: "Fine",
    checkAgain: "Controlla di nuovo",
    tryAgain: "Riprova",
    change: "Cambia",
    chooseFolder: "Scegli cartella",
    notFound: "Non trovato",
    unknown: "Sconosciuto",
    none: "Nessuno",
    dismiss: "Ignora",
    verifyGameFiles: "Verifica i file del gioco",
    updateTheApp: "Aggiorna l’app",
    openManualSteps: "Apri i passaggi manuali",
    or: (items: string[]) => items.join(" o "),
  },

  stores: {
    steam: "Steam",
    epic: "Epic Games",
    gamePass: "Game Pass",
    manual: "Scelto da te",
  },

  tasks: {
    install: "Installazione di Hollyman Skin",
    restore: "Ripristino dei bundle originali",
    uninstall: "Disinstallazione di Hollyman Skin",
    appUpdate: "Aggiornamento di Hollyman Skin Companion",
    trophies: "Configurazione dei trofei",
    trophyUndo: "Annullamento della configurazione dei trofei",
  },

  progress: {
    gettingReady: "Preparazione",
    cancelling: "Annullamento",
    details: "Dettagli",
    hideDetails: "Nascondi dettagli",
    almostDone: "Quasi fatto. Tieni l’app aperta.",
    nothingLogged: "Il log è ancora vuoto.",
    downloadingApp: "Download dell’app",
    restarting: "Riavvio",
    steps: {
      checking: "Controllo dei file del gioco",
      downloading: "Download",
      backingUp: "Backup dei bundle originali",
      staging: "Preparazione dei file",
      swapping: "Installazione",
      finishing: "Completamento",
      restoring: "Ripristino dei bundle originali",
      copying: "Copia delle immagini dei trofei",
      configuring: "Configurazione dei trofei",
    },
  },

  home: {
    checking: "Controllo dei file del gioco",
    yourLauncher: "il tuo launcher",
    installAnyway: "Installa comunque",
    viewChangelog: "Vedi le modifiche",
    failed: "Non ha funzionato",
    restartAsAdmin: "Riavvia come amministratore",
    howToVerify: "Come verificare i file del gioco",

    installFromZip: "Installa da ZIP",
    facts: {
      installed: "Installata",
      latest: "Ultima",
      gameVersion: "Versione del gioco",
      game: "Gioco",
      gameFrom: (store: string) => `Gioco, ${store}`,
      latestOn: (version: string, date: string) => `${version}, ${date}`,
    },

    notInstalled: {
      status: "Non installata",
      headline: (version: string) => `Installa Hollyman Skin ${version}`,
      body: (size: string) =>
        `Da scaricare: ${size}. Prima viene fatto un backup dei bundle originali del gioco, e con un clic li ripristini.`,
      button: "Installa",
    },
    updateAvailable: {
      status: "Aggiornamento disponibile",
      headline: (version: string) => `Hollyman Skin ${version} è pronta`,
      body: (size: string) => `Da scaricare: ${size}. Vengono sostituiti solo i file modificati.`,
      button: (version: string) => `Aggiorna alla ${version}`,
    },
    repair: {
      status: "Da riparare",
      headline: "Alcuni file sono cambiati",
      body: (count: number, version: string, size: string) =>
        count === 1
          ? `${n(count)} elemento non corrisponde più a Hollyman Skin ${version}. La riparazione scarica ${size} e lo sistema.`
          : `${n(count)} elementi non corrispondono più a Hollyman Skin ${version}. La riparazione scarica ${size} e li sistema.`,
      button: "Ripara",
    },
    upToDate: {
      status: "Aggiornata",
      headline: (version: string) => `Hollyman Skin ${version} è installata`,
      body: "Apri Football Manager 27, vai nelle Preferenze e scegli Hollyman Skin come skin.",
      button: "Aggiornata",
    },
    missingFiles: {
      status: "File del gioco mancanti",
      headline: "Mancano alcuni file del gioco",
      body: (count: number, fix: string) =>
        `${n(count)} ${count === 1 ? "bundle non è stato trovato" : "bundle non sono stati trovati"} nella cartella del gioco. ${fix}, poi controlla di nuovo.`,
      fixSteam: "Verifica i file del gioco con Steam",
      fixLauncher: (launcher: string) => `Verifica o ripara il gioco con ${launcher}`,
    },
    filesChanged: {
      status: "File del gioco modificati",
      headline: "Alcuni file del gioco non corrispondono",
      body: (gameVersion: string, version: string, count: number, launcher: string) =>
        `Il tuo gioco è alla versione ${gameVersion}, supportata da Hollyman Skin ${version}, ma ${n(count)} ${count === 1 ? "bundle non è l’originale del gioco. Un’altra mod potrebbe averlo modificato" : "bundle non sono gli originali del gioco. Un’altra mod potrebbe averli modificati"}. Verifica i file del gioco con ${launcher}, poi controlla di nuovo.`,
    },
    waiting: {
      status: "In attesa di un aggiornamento di Hollyman",
      headline: (gameVersion: string) => `Football Manager ora è alla ${gameVersion}`,
      body: (version: string, builds: string, gameVersion: string) =>
        `Hollyman Skin ${version} è stata creata per la ${builds}, e i suoi bundle hanno bisogno di una nuova versione per la ${gameVersion}. Nel frattempo la cartella della skin continua a funzionare, e questa app ti proporrà l’aggiornamento appena sarà pubblicato.`,
      headlineUnknown: "Il gioco si è aggiornato",
      bodyUnknown:
        "I bundle di Hollyman Skin hanno bisogno di una nuova versione per questa build del gioco. Nel frattempo la cartella della skin continua a funzionare, e questa app ti proporrà l’aggiornamento appena sarà pubblicato.",
    },
    gameTooOld: {
      status: "Serve aggiornare il gioco",
      headline: (builds: string) => `Aggiorna Football Manager alla ${builds}`,
      body: (gameVersion: string, version: string, builds: string, launcher: string) =>
        `Il tuo gioco è alla ${gameVersion}. Hollyman Skin ${version} richiede la ${builds} e non funziona sulle versioni precedenti, quindi non si può ancora installare. Aggiorna il gioco con ${launcher}, poi controlla di nuovo.`,
    },
    noManifest: {
      status: "Offline",
      headline: "Informazioni sulla versione non disponibili",
      body: "Controlla la connessione e riprova.",
    },
    appUpdateRequired: {
      status: "Serve aggiornare l’app",
      headline: "Prima aggiorna Hollyman Skin Companion",
      body: (version: string, minApp: string, running: string) =>
        `Hollyman Skin ${version} richiede Hollyman Skin Companion ${minApp} o successiva. Tu hai la ${running}.`,
      button: (version: string) => `Aggiorna l’app alla ${version}`,
    },
    platformNotReleased: {
      status: "Non ancora disponibile",
      headlineMac: "Ancora nessun bundle per macOS",
      headlineWin: "Ancora nessun bundle per Windows",
      body: (version: string) =>
        `Hollyman Skin ${version} non è stata pubblicata per questa piattaforma. Controlla di nuovo dopo la prossima versione.`,
    },

    gameRunning: {
      title: "Football Manager 27 è aperto",
      body: "Chiudi il gioco prima di installare. I file non si possono sostituire mentre è aperto.",
    },
    recovered: {
      title: "Un’installazione precedente non è stata completata",
      body: "I file originali sono stati rimessi al loro posto, quindi il gioco è com’era. Puoi ricominciare.",
    },
    gamePass: {
      title: "Sembra un’installazione Game Pass",
      body: "Game Pass spesso tiene bloccata la cartella del gioco. Se l’installazione non riesce a scriverci, usa i passaggi manuali.",
    },
    devCopy: "La cartella della skin è una copia di lavoro git, quindi l’app non la tocca e gestisce solo i bundle.",
    stale: "Sei offline. Queste sono le ultime informazioni sulla versione salvate dall’app.",
    appUpdate: (version: string) => `È disponibile Hollyman Skin Companion ${version}`,

    untested: {
      title: (gameVersion: string) => `Non testata con Football Manager ${gameVersion}`,
      release: (version: string, builds: string) => `Hollyman Skin ${version} è stata creata per Football Manager ${builds}.`,
      installed:
        "I file installati corrispondono ancora, quindi la skin potrebbe funzionare così com’è. Se le schermate non appaiono corrette, ripristina i file originali nelle Impostazioni e aspetta la prossima versione di Hollyman.",
      notInstalled:
        "I file del gioco che sostituisce sono uguali nella tua versione, quindi si può installare, ma non è stata testata lì. Se le schermate non appaiono corrette, un clic nelle Impostazioni ripristina gli originali.",
    },
  },

  firstRun: {
    title: "Trova il gioco",
    several: "Sono state trovate più installazioni di Football Manager 27. Scegli quella in cui installare Hollyman Skin.",
    notFound: "Football Manager 27 non è stato trovato nei soliti posti. Scegli la cartella in cui è installato.",
    oneMore: "Il gioco è stato trovato. Serve ancora una cartella.",
    gameFolder: "Cartella del gioco",
    useThis: "Usa questa",
    pickMac: "Scegli l’app Football Manager 27, o la cartella che la contiene.",
    pickWin: "Scegli la cartella che contiene fm.exe. In Steam: Gestisci, poi Sfoglia i file locali.",
    userFolder: "Cartella dei dati utente",
    userHelp:
      "È la cartella che contiene i tuoi salvataggi, le skin e la grafica. Se non hai ancora avviato il gioco, avvialo una volta per creare la cartella.",
  },

  changelog: {
    title: "Registro delle modifiche",
    openOnGitHub: "Apri la versione su GitHub",
    emptyTitle: "Ancora nessuna nota di rilascio",
    emptyBody: "Le note di rilascio compaiono qui quando l’app ha caricato le informazioni sull’ultima versione.",
    installed: "Installata",
    latest: "Ultima",
  },

  extras: {
    title: "Extra",
    slotsTitle: "Slot grafici",
    slotsIntro: "Scegli tu ogni cartella. Non viene analizzato nulla finché non scegli.",
    slots: {
      stadiumBg: { title: "Sfondi stadio", body: "Foto esterna dello stadio per FEA TV e la panoramica del club." },
      stadiumIn: { title: "Interni stadio", body: "Foto interna dello stadio, associata per club e stadio." },
      city: { title: "Immagini città", body: "Foto della città del club per la scheda città." },
      trophy: { title: "Trofei", body: "Pacchetto trofei con immagini delle competizioni." },
    },
    slotReady: "Pronto",
    slotWarning: "Da controllare",
    slotEmpty: "Non selezionato",
    slotNoPath: "Nessuna cartella selezionata.",
    slotMapped: (count: number) => `${n(count)} associati`,
    slotUnresolved: (count: number) => `${n(count)} non risolti`,
    slotConflicts: (count: number) => `pacchetti in conflitto: ${count}`,
    slotNativeBackgrounds: (count: number) => `${n(count)} sfondo/i nativo/i conservati`,
    slotChooseFolder: "Scegli cartella",
    slotChooseConfig: "Scegli config.xml",
    slotChooseRecovery: "Scegli config di recupero",
    slotRecoveryReady: "Config di recupero pronto - usato solo se manca un backup Hollyman.",
    slotClear: "Rimuovi",
    slotFallbackWarning: "I link intermedi sono tenuti in una cartella esterna. Per le foto in gioco, tieni il pacchetto dentro graphics.",
    slotDetails: "Dettagli",
    slotCopyPath: "Copia percorso",
    slotCopied: "Copiato",
    slotDuplicateConfig: "Questo config.xml è già selezionato nell'altro slot stadio.",
    slotUnresolvedKept: (count: number) =>
      `${n(count)} immagine/i non sono state associate a una competizione. I file non sono stati eliminati, solo segnalati.`,
    slotReloadHint: "Dopo una modifica, in FM27: Svuota cache → Ricarica skin.",
    cleanupTitle: "Residui delle versioni precedenti",
    cleanupIntro: "Rimuove vecchi backup del Companion, archivi di link e cartelle di link inutilizzate. I tuoi pacchetti grafici e la versione attuale restano.",
    cleanupButton: "Pulisci i vecchi residui",
    cleanupReport: (exe: number, archives: number, links: number, fields: number, entries: number, bytes: string, failed: number) =>
      `Rimossi ${exe} backup EXE, ${archives} archivio/i di link e ${links} cartella/e di link; puliti ${fields} campo/i di stato e ${entries} voce/i slot; ${bytes} liberati${failed ? `; ${failed} elemento/i non riusciti` : ""}.`,
    trophies: "Trofei",
    intro:
      "Hollyman Skin mostra il trofeo di ogni competizione quando hai un pacchetto trofei. Senza, mostra un trofeo incluso nella skin.",
    noUserDirTitle: "La cartella dei dati utente non è ancora nota",
    noUserDirBody: "I trofei vanno nella sua cartella graphics. Prima scegli la cartella dei dati utente nelle Impostazioni.",
    yourPack: "Il tuo pacchetto trofei",
    openFolder: "Apri la cartella dei trofei",
    undo: "Annulla",
    setUp: "Configura",
    noPack: "Ancora nessun pacchetto trofei. Segui i passaggi qui sotto per aggiungerne uno.",
    badNameTitle: "Una cartella chiamata trophies non funziona nel gioco",
    badNameBody:
      "Football Manager 27 non mostra i trofei di una cartella con quel nome. Chiudi il gioco, poi rinomina la cartella in trophy, oppure installa di nuovo il pacchetto qui sotto e rimuovi la vecchia cartella.",
    updatePack: "Aggiorna o sostituisci il pacchetto",
    addPack: "Aggiungi un pacchetto",
    downloadPack: "Scarica il Trophies Megapack di sortitoutsi",
    recommended: "Consigliato",
    otherPacks:
      "Funzionano anche altri pacchetti, se le loro immagini hanno come nome l’ID della competizione o sono associate in un config.xml.",
    getPack: "Scarica il pacchetto",
    installZip: "Installa lo ZIP",
    installZipBody: "Le sue immagini vengono copiate in graphics/trophy, rinominate e associate per Hollyman Skin.",
    chooseZip: "Scegli ZIP",
    ownFolder: "Hai estratto un pacchetto da solo, o hai già una cartella dei trofei in graphics?",
    useFolder: "Usa una cartella",
    states: {
      ready: "Pronto",
      needsSetup: "Da configurare",
      empty: "Vuoto",
      missing: "Non installato",
    },
    noImages: "Nessuna immagine di trofeo trovata",
    trophyCount: (count: number) => `${n(count)} ${count === 1 ? "trofeo" : "trofei"}`,
    unmatched: (count: number) => `${n(count)} non ${count === 1 ? "associato" : "associati"}`,
    stadiumsTitle: "Stadi FEA TV",
    stadiumsIntro:
      "Mostra lo stadio reale della partita all'interno di FEA TV nel Portale e nel Calendario. Configura automaticamente graphics/Stadium/config.xml.",
    stadiumsYourPack: "Il tuo pacchetto stadi",
    stadiumsNoPack:
      "Nessun pacchetto trovato in graphics/Stadium. Scarica il pacchetto qui sotto o scegli una cartella esistente.",
    stadiumsDownloadTitle: "Scarica il sortitoutsi Backgrounds Megapack",
    stadiumsDownloadBody:
      "Funziona automaticamente con sortitoutsi Backgrounds Megapack (ID club) e pacchetti per ID stadio (stadium_<ID>.jpg).",
    stadiumsOwnFolder: "Hai già un pacchetto stadi in un'altra cartella dentro graphics?",
    stadiumsOpenFolder: "Apri cartella stadi",
    stadiumsStats: (clubs: number, images: number) => `${n(clubs)} club associati · ${n(images)} immagini`,
    stadiumsDoneTitle: (clubs: number) => `${n(clubs)} stadi configurati`,
    stadiumsDoneBody: "config.xml è stato aggiornato per FEA TV. Riavvia FM27 per vedere gli stadi reali.",
    stadiumsUndoTitle: "Configurazione stadi ripristinata",
    stadiumsUndoBody: "Il file config.xml originale è stato ripristinato.",
    stadiumsPicker: "Scegli una cartella stadi",
    startupTitle: "Avvio più rapido",
    startupIntro:
      "Salta l'attesa del video iniziale e il ritardo dell'avviso di fotosensibilità. Il file originale del gioco viene salvato e può essere ripristinato con un clic.",
    startupEnable: "Attiva",
    startupRestore: "Ripristina",
    startupOn: "Attivo",
    startupOff: "Disattivato",
    gfxHubTitle: "Gestore Grafica Tutto-in-Uno",
    gfxHubIntro:
      "Scansiona automaticamente la cartella graphics di FM27 per Volti, Divise 2D, Stadi, Città e Trofei, configura config.xml per club e consente di scaricare e installare i pacchetti mancanti da sortitoutsi.net.",
    gfxHubAutoSetup: "Scansiona e configura tutto",
    gfxHubShowDetails: "Mostra dettagli",
    gfxHubHideDetails: "Nascondi dettagli",
    gfxHubSources: (n: number) => `${n} cartella/e di origine`,
    gfxHubConflicts: (n: number) => `${n} pacchetto/i in conflitto`,
    gfxHubUnresolved: (n: number) => `${n} immagine/i non risolta/e`,
    gfxHubCentralOwner: "Proprietario centrale",
    gfxHubMappedItems: (n: number) => `${n} associati`,
    gfxHubMoreSources: (n: number) => `+${n} cartella/e - usa Copia diagnostica per l'elenco completo`,
    layoutTitle: "Struttura cartelle e supporto",
    layoutIntro: "Controlla dove sono le cartelle grafiche e copia un report diagnostico completo quando qualcosa non appare nel gioco.",
    layoutFix: "Correggi struttura",
    copyFullDiagnostics: "Copia diagnostica completa",
    helpTitle: "Problemi comuni",
    helpDisk: "os error 112 / \"spazio esaurito\": libera spazio sull'unità della cartella grafica e rilancia la scansione automatica.",
    helpReload: "Foto mancanti nel gioco: chiudi FM, esegui Scansiona e configura, poi in FM Preferenze > Interfaccia ricarica lo skin.",
    helpConflicts: "Più pacchetti: solo il proprietario fornisce uno slot; gli altri compaiono come conflitti nei dettagli.",
    helpExternal:
      "Le cartelle di stadi e città scelte fuori da graphics vengono usate sul posto: config.xml decide i percorsi e solo le foto abbinate vengono collegate alla cartella centrale, così un pacchetto non viene mai copiato due volte.",
    gfxHubSourceStates: {
      ready: "Pronto",
      superseded: "Sostituito dal proprietario",
      needsSetup: "Configurazione necessaria",
      missing: "Assente",
      empty: "Vuoto",
      external: "Cartella esterna (usata sul posto)",
    },
    layoutIssues: {
      graphicsFolder: "Cartella grafica trovata",
      nestedGraphics: "Una cartella graphics è annidata dentro graphics",
      stadiumLinks: "La cartella dei link stadi è piatta",
      cityLinks: "La cartella dei link città è piatta",
      stadiumLinksConfig: "Il config dei link stadi è leggibile",
      cityLinksConfig: "Il config dei link città è leggibile",
    },
    gfxHubCopyDiagnostics: "Copia diagnostica",
    gfxHubDiagnosticsCopied: "Copiato",
    gfxHubAutoDoneTitle: "Scansione completata",
    gfxHubAutoDoneBody: (count: number) =>
      count > 0
        ? `Configurati ${n(count)} pacchetti automaticamente. Riavvia FM27.`
        : "Tutti i pacchetti grafici rilevati sono già pronti.",
    gfxHubInstallDoneTitle: "Pacchetto grafico installato",
    gfxHubInstallDoneBody: (files: number) => `Estratti ${n(files)} file e aggiornato config.xml.`,
    gfxHubItems: (items: number, folders: number) => `${n(items)} associati · ${n(folders)} cartelle`,
    gfxHubCategories: {
      faces: "Volti giocatori (Tattica e Profili)",
      kits: "Divise 2D (Casa / Trasferta / Terza)",
      stadiums: "Stadi",
      cities: "Foto delle città",
      trophies: "Trofei competizioni",
    },
  },

  guide: {
    title: "Guida all'aggiornamento e all'uso",
    intro: "Lo stesso opuscolo di docs/UPDATE-BOOKLET.md, dentro l'app. È tenuto sincronizzato con README.md e i due changelog.",
    version: "2.0.0-alpha.18",
    updated: "Aggiornato il 18 dicembre 2026",
    sections: {
      updates: {
        title: "1. Novità",
        items: [
          {
            title: "Pacchetti di stadi e città da qualsiasi cartella o disco",
            body: "Una cartella scelta fuori da graphics viene usata dove si trova. Companion configura il suo config.xml (l'originale resta come config.xml.hollyman-backup) e collega solo le foto abbinate nella cartella centrale, così il pacchetto non viene mai copiato due volte. Sullo stesso disco sono hard link; su un altro disco Windows non può crearli e vengono copiate solo le foto abbinate.",
          },
          {
            title: "config.xml è la fonte dei percorsi",
            body: "Vengono letti i config nella radice e annidati sotto graphics. from= corrisponde senza distinzione tra maiuscole e minuscole, con o senza estensione e con \\ o /. to= comprende pictures/team|club|stadium/<id>/... ; megapack e config personalizzati vengono associati per id FM27 senza rinominare le immagini.",
          },
          {
            title: "Un solo pacchetto resta semplice",
            body: "Con un solo pacchetto di stadi o città dentro graphics e nessuna cartella esterna, il suo config.xml è il proprietario e non viene creata alcuna cartella di link. Un secondo pacchetto o una cartella esterna riportano la cartella di link unificata.",
          },
          {
            title: "Niente più conflitti di nomi",
            body: "Le immagini collegate si chiamano hmstad_<id> / hmcity_<id>: non condividono più la radice tra loro né con pacchetti di loghi o volti. FM27 indicizza la grafica per radice e scarta quelle in conflitto; una scheda poteva quindi disegnare la maglia predefinita.",
          },
          {
            title: "Immagini delle schede",
            body: "Le schede stadio e città della Panoramica club, FEA TV e la schermata calendario/partite mostrano le foto reali. Verificato nella panoramica del Fenerbahçe.",
          },
          {
            title: "Avvisi di skin e aggiornamenti",
            body: "Un nuovo skin di club viene annunciato una volta nella tua lingua, e una nuova versione di Companion apre un popup chiudibile in Home. Chiuderlo non lo riporta per la stessa versione; la versione successiva si annuncia di nuovo.",
          },
          {
            title: "Sfondi Braga e Vitória ripristinati",
            body: "I due sfondi dei club tornano alle versioni alpha.11 già pubblicate dopo che Football Manager ha smesso di rispondere nella schermata di avvio. L'avviso e il popup di aggiornamento di Companion restano invariati.",
          },
          {
            title: "Canali stadio e città compatibili ASF",
            body: "Le config degli stadi che mappano continent/<club> e quelle delle città che mappano nation/<club> vengono ora tradotte nei canali hmstadium / hmcity di Hollyman. La vista alternativa dello stadio (person/<club>) usa anch'essa hmstadium, quindi i pacchetti volti non vengono mai toccati. I record originali sono conservati e salvati.",
          },
          {
            title: "Slot grafici manuali",
            body: "Le schede stadio e città ora accettano solo un config.xml. Scegli il config del tuo pacchetto, controlla mapped / unresolved / pacchetti in conflitto, poi in FM27: Svuota cache e Ricarica skin. I vecchi backup del Companion, gli archivi di link e le cartelle di link inutilizzate vengono puliti automaticamente, e la disinstallazione può ripristinare le tue config grafiche.",
          },
        ],
      },
      updating: {
        title: "2. Come aggiornare un'installazione esistente",
        steps: [
          "Salva la partita, poi chiudi FM27 e Hollyman Skin Companion.",
          "Scarica il Companion 2.0.0-alpha.18 (installer o portable) e il pacchetto skin attuale.",
          "Installa il nuovo Companion sopra il vecchio; conserva il vecchio EXE come .bak se vuoi tornare indietro.",
          "Apri Companion e premi Installa se lo skin è più vecchio dell'app.",
          "Esegui Extras → Auto-Scan & Configure All e attendi la fine.",
          "Apri FM27: Preferenze → Ripristina → Svuota cache.",
          "Preferenze → Interfaccia → Ricarica skin (anche in Dettagliato → Audio e video). Riavvia FM una volta se serve.",
          "Controlla le schede della Panoramica club, FEA TV e la schermata calendario/partite.",
        ],
        after: "Puoi riattivare la cache quando la grafica è visibile. Ripeti i passaggi di cache e ricarica ogni volta che aggiungi grafica.",
      },
      backups: {
        title: "3. Backup e ripristino",
        items: [
          {
            title: "config.xml.hollyman-backup",
            body: "Si trova accanto a ogni config modificato da Companion e contiene il testo originale.",
          },
          {
            title: "Hollyman Stadium Links / Hollyman City Links",
            body: "Cartelle centrali con config.xml, link team/, links.tsv (da quale pacchetto viene ogni foto) e hm-tv-fallback.jpg.",
          },
          {
            title: "File .bak di Companion",
            body: "hollyman-companion.exe.bak-... in %LOCALAPPDATA%\\Hollyman Skin Companion.",
          },
          {
            title: "Backup dei bundle di gioco",
            body: "In backups\\<platform>, con nome SHA-256 e registrati in state.json.",
          },
        ],
        steps: [
          "Chiudi FM27 e Companion.",
          "Copia config.xml.hollyman-backup su config.xml nei pacchetti di stadi e città.",
          "Per rendere di nuovo proprietaria una cartella di link, ripristina il suo config.xml.hollyman-backup.",
          "Per rimuovere una cartella esterna, elimina externalStadiumDirs / externalCityDirs da state.json.",
          "Copia il hollyman-companion.exe.bak-... desiderato su hollyman-companion.exe.",
          "Apri FM27 e ripeti Svuota cache → Ricarica skin.",
        ],
      },
    },
    future: {
      title: "Per le versioni future",
      body: "Ogni versione aggiorna queste tre sezioni in tutte le 7 lingue insieme a docs/UPDATE-BOOKLET.md, README.md e i due changelog. L'ordine delle sezioni non cambia mai.",
    },
  },

  settings: {
    title: "Impostazioni",
    fontTitle: "Carattere",
    fontAlphabet: "Alfabeto",
    fontAuto: "Automatico",
    fontLatin: "Latino",
    fontGreek: "Greco",
    fontCyrillic: "Cirillico",
    fontIntro: "Cambia il carattere delle schede e dei pannelli di Hollyman. Il testo del gioco resta uguale.",
    fontDefault: "Carattere del gioco",
    fontApply: "Applica",
    fontActive: (name: string) => `Attivo: ${name}`,
    fontDefaultHint: "È in uso il carattere del gioco.",
    folders: "Cartelle",
    gameFolder: "Cartella del gioco",
    gameDetail: (store: string, version: string | null) => (version ? `${store}, versione ${version}` : store),
    openGameFolder: "Apri la cartella del gioco",
    userFolder: "Cartella dei dati utente",
    userDetail: "Hollyman Skin va nella sua cartella skins",
    openUserFolder: "Apri la cartella dei dati utente",
    backups: "Backup",
    originalBundles: "Bundle originali",
    backupSize: (files: number, size: string) => `${n(files)} file, ${size}`,
    nothingBackedUp: "Ancora nessun backup",
    openBackupFolder: "Apri la cartella dei backup",
    restoreTitle: "Ripristina i bundle originali",
    restoreBody:
      "Rimette i bundle del gioco e conserva la cartella della skin. Un file che il gioco ha già sostituito non viene toccato.",
    restore: "Ripristina",
    verifyTitle: "Verifica i file del gioco con Steam",
    verifyBody:
      "Steam sostituisce ogni file del gioco mancante o modificato, compresi i bundle di Hollyman Skin. Usalo quando il gioco non si carica o i file risultano modificati.",
    verify: "Verifica",
    uninstallTitle: "Disinstalla Hollyman Skin",
    uninstallBody:
      "Ripristina i bundle originali e rimuove i file della skin installati da questa app. Nient’altro viene rimosso.",
    uninstall: "Disinstalla",
    closeGame: "Chiudi Football Manager 27 per ripristinare o disinstallare.",
    app: "App",
    appTitle: (version: string) => `Hollyman Skin Companion ${version}`,
    appAvailable: (version: string) => `È disponibile la versione ${version}.`,
    appChecks:
      "L’app cerca una nuova versione ogni volta che si apre. Non si installa nulla finché non premi un pulsante.",
    latestVersion: "Hai l’ultima versione.",
    checkFailed: "Impossibile cercare un aggiornamento dell’app. Controlla la connessione e riprova.",
    checking: "Controllo in corso",
    checkForUpdates: "Cerca aggiornamenti",
    language: "Lingua",
    languageBody: "La lingua in cui è mostrata l’app. Le note di rilascio e il log restano in inglese.",
    logs: "Log",
    logsBody:
      "Un registro in testo semplice di ciò che ha fatto l’app. Allegalo quando segnali un problema. Contiene i percorsi dei file e nient’altro su di te.",
    openLogFolder: "Apri la cartella dei log",
    privacy:
      "Hollyman Skin Companion si collega solo a GitHub, per leggere l’elenco delle versioni e scaricare i file. Non invia dati su di te. Font: Big Shoulders e Geist, con licenza SIL Open Font License.",
  },

  pickers: {
    gameFolder: "Scegli la cartella di Football Manager 27",
    userFolder: "Scegli la cartella dei dati utente di Football Manager 27",
    trophyPack: "Scegli un pacchetto trofei",
    trophyFolder: "Scegli una cartella dei trofei",
  },

  updatePrompt: {
    title: (version: string) => `Aggiornare a ${version}?`,
    intro: "Novità:",
    noNotes: "Nessuna nota di rilascio per questa versione.",
    confirm: "Scarica e installa",
  },

  /** Standard di annuncio permanente: i nuovi skin sono segnalati una volta nella lingua attiva. */
  notifications: {
    skinsTitle: "Nuovi skin aggiunti",
    skinsBody: (names: string) => `Nuovi skin dei club pronti all'uso: ${names}.`,
    skinsAction: "Apri temi",
  },
  updatePopup: {
    title: (version: string) => `Hollyman Skin Companion ${version} è disponibile`,
    body: "È disponibile una nuova versione. Le note di rilascio si leggono prima di qualsiasi download.",
    later: "Più tardi",
    updateNow: "Aggiorna ora",
  },
  dialogs: {
    installed: {
      title: (version: string) => `Hollyman Skin ${version} è installata`,
      replaced: (count: number) => `${n(count)} bundle ${count === 1 ? "sostituito" : "sostituiti"}`,
      noneReplaced: "Nessun bundle da sostituire",
      skinUpdated: ", e la cartella della skin è aggiornata.",
      end: ".",
      next: "Apri Football Manager 27, vai nelle Preferenze e scegli Hollyman Skin come skin.",
      devCopy: "La cartella della skin è una copia di lavoro git, quindi non è stata toccata.",
    },
    restored: {
      titleUninstalled: "Hollyman Skin è stata rimossa",
      titleRestored: "Bundle originali ripristinati",
      restored: (count: number) => `${n(count)} bundle ${count === 1 ? "ripristinato" : "ripristinati"} dal backup.`,
      noneRestored: "Nessun bundle da ripristinare.",
      skinFilesRemoved: (count: number) => `${n(count)} file della skin ${count === 1 ? "rimosso" : "rimossi"}.`,
      leftAlone: (count: number) =>
        count === 1
          ? "1 file era già stato sostituito dal gioco, quindi non è stato toccato."
          : `${n(count)} file erano già stati sostituiti dal gioco, quindi non sono stati toccati.`,
      missingBackup:
        "Non c’è un backup per i file qui sotto. Per ripristinarli, in Steam fai clic destro su Football Manager 27, poi scegli Proprietà, File installati, Verifica integrità dei file di gioco.",
      skinLeftAlone: "La cartella della skin non è stata installata da questa app, quindi è rimasta dov’è.",
      switchSkin: "Se Hollyman Skin è ancora selezionata nel gioco, passa alla skin predefinita nelle Preferenze.",
    },
    appUpdateFailed: (reason: string) =>
      `L’aggiornamento dell’app non è stato installato (${reason}). Riprova, oppure scarica l’ultima versione da GitHub.`,
    installAnyway: {
      title: "Installare comunque?",
      body: (version: string) =>
        `Questi file del gioco non corrispondono a nessuna build del gioco per cui è stata creata Hollyman Skin ${version}. Probabilmente il gioco si è aggiornato, oppure un’altra mod li ha modificati.`,
      risk: "Sostituirli con bundle creati per un’altra build del gioco può impedire al gioco di avviarsi. Prima viene fatto un backup di ogni file, e Ripristina i bundle originali nelle Impostazioni li rimette al loro posto.",
      safer: "È più sicuro aspettare la prossima versione di Hollyman Skin.",
      confirm: "Installa comunque",
    },
    restore: {
      title: "Ripristinare i bundle originali?",
      body: "I bundle del gioco vengono ricopiati dal backup. La cartella della skin resta, ma Hollyman Skin non si vedrà bene senza i suoi bundle. Puoi installarla di nuovo in qualsiasi momento.",
      confirm: "Ripristina",
    },
    uninstall: {
      restoreGraphics: "Ripristina anche le impostazioni grafiche",
      preserveHmChannels: "Mantieni i canali stadio/città di Hollyman",
      title: "Disinstallare Hollyman Skin?",
      body: "I bundle originali vengono ripristinati e i file della skin installati da questa app vengono rimossi. I tuoi salvataggi e le altre skin non vengono toccati.",
      switchFirst: "Se Hollyman Skin è selezionata, prima passa alla skin predefinita nelle Preferenze del gioco.",
      confirm: "Disinstalla",
    },
    verifying: {
      title: "Steam sta verificando i file del gioco",
      body: "Steam mostra il proprio avanzamento e scarica tutto ciò che manca o è cambiato. Può richiedere qualche minuto.",
      next: "Quando Steam ha finito, torna qui e scegli Controlla di nuovo nella Home.",
    },
    steamFailed: "Impossibile contattare Steam",
    verify: {
      title: "Verificare i file del gioco con Steam?",
      body: "Steam controlla ogni file di Football Manager 27 e scarica copie nuove di quelli mancanti o modificati.",
      withSkin:
        "Questo include i bundle di Hollyman Skin, che Steam sostituisce con gli originali del gioco. Dopo, installa di nuovo Hollyman Skin da qui.",
      withoutSkin: "Vengono annullate anche le modifiche fatte da altre mod ai file del gioco.",
      untouched: "I tuoi salvataggi, la cartella skins e i backup non vengono toccati.",
      confirm: "Verifica con Steam",
    },
    badFolder: "Questa cartella non va bene",
    badFile: "Questo file non va bene",
    openFailed: "Impossibile aprire la cartella",
    trophiesFailed: "I trofei non sono stati configurati",
    undoFailed: "La configurazione dei trofei non è stata annullata",
    trophiesDone: {
      title: (count: number) => `${n(count)} ${count === 1 ? "trofeo configurato" : "trofei configurati"}`,
      renamed: (count: number) =>
        count === 1
          ? `${n(count)} immagine rinominata in <id>_trophy.png, e config.xml la associa per Hollyman Skin.`
          : `${n(count)} immagini rinominate in <id>_trophy.png, e config.xml le associa per Hollyman Skin.`,
      alreadyNamed: "Le immagini avevano già i nomi giusti. config.xml le associa per Hollyman Skin.",
      unmatched: (count: number) =>
        count === 1
          ? "1 immagine non è stata associata a nessuna competizione, quindi non è stata toccata."
          : `${n(count)} immagini non sono state associate a nessuna competizione, quindi non sono state toccate.`,
      reload: "Se Football Manager 27 è aperto, usa Ricarica skin o riavvia il gioco per vederli.",
    },
    installPack: {
      title: "Installare questo pacchetto trofei?",
      found: (count: number) =>
        `${n(count)} ${count === 1 ? "trofeo trovato" : "trofei trovati"}. Le immagini vengono copiate in graphics/trophy nella cartella dei dati utente, rinominate in <id>_trophy.png e associate in config.xml per Hollyman Skin.`,
      body: "Le sue immagini vengono copiate in graphics/trophy nella cartella dei dati utente, rinominate in <id>_trophy.png e associate in config.xml per Hollyman Skin.",
      kept: "Le immagini già presenti vengono mantenute, a meno che il pacchetto non ne abbia una più recente per la stessa competizione.",
      confirm: "Installa",
    },
    setUp: {
      title: "Configurare questa cartella?",
      found: (count: number) => `${n(count)} ${count === 1 ? "trofeo trovato" : "trofei trovati"}.`,
      rename: (count: number) =>
        count === 1
          ? "1 immagine viene rinominata in <id>_trophy.png dove si trova, e config.xml viene riscritto con le associazioni per Hollyman Skin."
          : `${n(count)} immagini vengono rinominate in <id>_trophy.png dove si trovano, e config.xml viene riscritto con le associazioni per Hollyman Skin.`,
      rewrite: "config.xml viene riscritto con le associazioni per Hollyman Skin.",
      undoable: "Il config.xml originale resta accanto a quello nuovo, e Annulla rimette la cartella com’era.",
      badNameBody:
        "Football Manager 27 non mostra i trofei di una cartella con quel nome. Prima rinominala in trophy, poi sceglila di nuovo.",
      confirm: "Configura",
    },
    undo: {
      title: "Annullare la configurazione dei trofei?",
      body: "Le immagini riprendono i nomi originali e viene ripristinato il config.xml originale. Nessuna immagine viene rimossa. Hollyman Skin mostra il suo trofeo incluso finché la cartella non viene configurata di nuovo.",
      confirm: "Annulla",
      doneTitle: "La cartella dei trofei è tornata com’era",
      renamed: (count: number) =>
        `${n(count)} ${count === 1 ? "immagine riportata al nome originale" : "immagini riportate al nome originale"}`,
      configRestored: ", e il config.xml originale è stato ripristinato.",
      end: ".",
    },
    noTrophies: {
      title: "Nessun trofeo trovato qui",
      body: "Un pacchetto trofei ha immagini PNG con l’ID della competizione come nome, come 11.png, oppure un config.xml che le associa alle competizioni.",
    },
    alreadySetUp: {
      title: "Questa cartella è già configurata",
      body: (count: number) =>
        count === 1
          ? `${n(count)} trofeo ha già il nome giusto ed è associato per Hollyman Skin. Non c’è nulla da fare.`
          : `${n(count)} trofei hanno già il nome giusto e sono associati per Hollyman Skin. Non c’è nulla da fare.`,
      badNameBody:
        "Football Manager 27 non mostra i trofei di una cartella con quel nome. Chiudi il gioco, poi rinominala in trophy.",
    },
  },

  engine: {
    network: (reason: string) =>
      `Impossibile raggiungere il server delle versioni (${reason}). Controlla la connessione e riprova.`,
    signature: (reason: string) =>
      `Il manifest della versione non ha superato il controllo della firma (${reason}). Non è stato modificato nulla. Riprova più tardi.`,
    manifest: (reason: string) =>
      `Il manifest della versione non è valido (${reason}). Non è stato modificato nulla. Riprova più tardi.`,
    hashMismatch: (name: string) =>
      `${name} non corrisponde al checksum previsto. Non è stato modificato nulla. Riprova.`,
    gameRunning: "Football Manager 27 è aperto. Chiudi il gioco e riprova.",
    notWritable: (path: string, hint: string) => `Hollyman Skin Companion non può scrivere in ${path}. ${hint}`,
    hintGamePass:
      "Game Pass tiene bloccata questa cartella, quindi Hollyman Skin Companion non può modificarla. Usa invece i passaggi manuali nel README.",
    hintAdmin: "Riavvia Hollyman Skin Companion come amministratore e riprova.",
    hintMac: "Apri Impostazioni di Sistema > Privacy e sicurezza > Gestione app, consenti Hollyman Skin Companion, poi riprova.",
    hintFolder:
      "Controlla che la cartella esista e non sia di sola lettura, oppure scegli un’altra cartella nelle Impostazioni.",
    blocked: (count: number) =>
      count === 1
        ? "1 file del gioco non corrisponde a nessuna build del gioco supportata. Il gioco si è aggiornato, oppure un’altra mod l’ha modificato."
        : `${n(count)} file del gioco non corrispondono a nessuna build del gioco supportata. Il gioco si è aggiornato, oppure un’altra mod li ha modificati.`,
    missingGameFiles: (count: number) =>
      count === 1
        ? "Manca 1 file del gioco. In Steam, usa Verifica integrità dei file di gioco, poi riprova."
        : `Mancano ${n(count)} file del gioco. In Steam, usa Verifica integrità dei file di gioco, poi riprova.`,
    cancelled: "Annullato. Non è stato modificato nulla.",
    noGame: "Football Manager 27 non è stato trovato. Scegli la cartella del gioco nelle Impostazioni.",
    noUserDir: "La cartella dei dati utente di Football Manager 27 non è stata trovata. Sceglila nelle Impostazioni.",
    appTooOld: (required: string, running: string) =>
      `Questa versione richiede Hollyman Skin Companion ${required} o successiva. Tu hai la ${running}. Prima aggiorna l’app.`,
    gameTooOld: (game: string, required: string) =>
      `Football Manager 27 è alla ${game}, e questa versione richiede la ${required} o successiva. Non è stato modificato nulla. Aggiorna il gioco, poi riprova.`,
    platformNotReleased: (platform: string) => `Questa versione non ha ancora bundle per ${platform}.`,
    noRelease: "Non sono ancora state caricate informazioni sulla versione. Controlla la connessione e riprova.",
  },
  themes: {
    title: "Temi e Varianti Club",
    subtitle: "Cambia palette e varianti club di Hollyman Skin all'istante su Windows e macOS.",
    openThemes: "Temi e Varianti",
    filterLabel: "Categorie temi",
    searchPlaceholder: "Cerca club o tema...",
    filters: { all: "Tutti", signature: "Firma", club: "Campionati del mondo", special: "Speciali" },
    leagueLabel: "Cartelle campionati",
    backToLeagues: "Tutti i campionati",
    selectLeagueHint: "Seleziona una cartella del campionato per visualizzare i temi dei club.",
    clubCount: (count: number) => `${count} club`,
    leagues: {
      bundesliga: "Bundesliga",
      "premier-league": "Premier League",
      "serie-a": "Serie A",
      "la-liga": "La Liga",
      "super-lig": "Süper Lig",
      brasileirao: "Brasileirão Série A",
      "primeira-liga": "Liga Portugal",
    },
    active: "Attivo",
    apply: "Applica",
    applied: "Attivo",
    applying: "Applicazione...",
    notInstalledTitle: "Hollyman Skin non è ancora installato",
    notInstalledBody: "Installa prima Hollyman Skin per applicare la tua variante di colore o club in FM27.",
    installFirst: "Installa Hollyman Skin",
    reloadHint: "Dopo il cambio, ricarica la skin nelle Preferenze di FM27 o riavvia il gioco.",
  },
  fixtureArt: {
    title: "Grafiche Partita (25 Leghe)",
    intro: "Accenti competizione per 25 campionati e coppe inclusi Serie A, Süper Lig, Premier League, LaLiga e Bundesliga.",
    enabled: "Attivo",
    disabled: "Disattivato",
    enable: "Attiva",
    disable: "Disattiva",
    openFolder: "Apri cartella competizioni",
    customHint: "Opzionale: inserisci banner JPG/PNG con l'ID competizione (es. 130286.jpg) in assets/competitions.",
  },
  quickAdvance: {
    title: "Barra Avanzamento Rapido",
    intro: "Barra opzionale a sinistra nella sotto-navigazione superiore: avanza di 7 giorni, 30 giorni o fino alla prossima partita (si ferma automaticamente il giorno gara).",
    enabled: "Attivo",
    disabled: "Disattivato",
    enable: "Attiva Avanzamento Rapido",
    disable: "Disattiva e Ripristina",
    working: "Applicazione...",
    buttonsLabel: "Pulsanti visibili (scegli la combinazione)",
    btn7d: "7 giorni",
    btn30d: "30 giorni",
    btnMatch: "Torna alla prossima partita",
    safetyNote: "Viene creato un backup automatico prima dell'attivazione. Disattivando o disinstallando viene ripristinato il file originale di FM27. Chiudi FM27 prima di cambiare.",
    closeGameHint: "Chiudi Football Manager 27 prima di attivare o disattivare.",
  },
};

export default it;
