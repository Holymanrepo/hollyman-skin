import type { Strings } from "./en";

const n = (value: number) => value.toLocaleString("es");

const es: Strings = {
  nav: {
    sections: "Secciones",
    home: "Inicio",
    themes: "Temas",
    changelog: "Cambios",
    extras: "Extras",
    guide: "Guía",
    settings: "Ajustes",
    minimise: "Minimizar",
    maximise: "Maximizar",
    restore: "Restaurar",
    close: "Cerrar",
  },

  common: {
    cancel: "Cancelar",
    done: "Hecho",
    checkAgain: "Comprobar de nuevo",
    tryAgain: "Reintentar",
    change: "Cambiar",
    chooseFolder: "Elegir carpeta",
    notFound: "No encontrado",
    unknown: "Desconocido",
    none: "Ninguno",
    dismiss: "Descartar",
    verifyGameFiles: "Verificar archivos del juego",
    updateTheApp: "Actualizar la aplicación",
    openManualSteps: "Abrir los pasos manuales",
    or: (items: string[]) =>
      items.length < 2 ? items.join("") : `${items.slice(0, -1).join(", ")} o ${items[items.length - 1]}`,
  },

  stores: {
    steam: "Steam",
    epic: "Epic Games",
    gamePass: "Game Pass",
    manual: "Elegido por ti",
  },

  tasks: {
    install: "Instalando Hollyman Skin",
    restore: "Restaurando los bundles originales",
    uninstall: "Desinstalando Hollyman Skin",
    appUpdate: "Actualizando Hollyman Skin Companion",
    trophies: "Configurando los trofeos",
    trophyUndo: "Deshaciendo la configuración de trofeos",
  },

  progress: {
    gettingReady: "Preparando",
    cancelling: "Cancelando",
    details: "Detalles",
    hideDetails: "Ocultar detalles",
    almostDone: "Casi listo. No cierres la aplicación.",
    nothingLogged: "Aún no hay nada en el registro.",
    downloadingApp: "Descargando la aplicación",
    restarting: "Reiniciando",
    steps: {
      checking: "Comprobando los archivos del juego",
      downloading: "Descargando",
      backingUp: "Copiando los bundles originales",
      staging: "Preparando los archivos",
      swapping: "Instalando",
      finishing: "Terminando",
      restoring: "Restaurando los bundles originales",
      copying: "Copiando las imágenes de trofeos",
      configuring: "Configurando los trofeos",
    },
  },

  home: {
    checking: "Comprobando los archivos del juego",
    yourLauncher: "tu launcher",
    installAnyway: "Instalar de todos modos",
    viewChangelog: "Ver registro de cambios",
    failed: "No ha funcionado",
    restartAsAdmin: "Reiniciar como administrador",
    howToVerify: "Cómo verificar los archivos del juego",

    installFromZip: "Instalar desde ZIP",
    facts: {
      installed: "Instalada",
      latest: "Última",
      gameVersion: "Versión del juego",
      game: "Juego",
      gameFrom: (store: string) => `Juego, ${store}`,
      latestOn: (version: string, date: string) => `${version}, ${date}`,
    },

    notInstalled: {
      status: "No instalado",
      headline: (version: string) => `Instalar Hollyman Skin ${version}`,
      body: (size: string) =>
        `Descarga ${size}. Antes se hace una copia de seguridad de los bundles originales del juego, y un clic los restaura.`,
      button: "Instalar",
    },
    updateAvailable: {
      status: "Actualización disponible",
      headline: (version: string) => `Hollyman Skin ${version} está listo`,
      body: (size: string) => `Descarga ${size}. Solo se reemplazan los archivos que han cambiado.`,
      button: (version: string) => `Actualizar a ${version}`,
    },
    repair: {
      status: "Necesita reparación",
      headline: "Algunos archivos han cambiado",
      body: (count: number, version: string, size: string) =>
        count === 1
          ? `${n(count)} elemento ya no coincide con Hollyman Skin ${version}. Reparar descarga ${size} y lo arregla.`
          : `${n(count)} elementos ya no coinciden con Hollyman Skin ${version}. Reparar descarga ${size} y los arregla.`,
      button: "Reparar",
    },
    upToDate: {
      status: "Actualizado",
      headline: (version: string) => `Hollyman Skin ${version} está instalado`,
      body: "Abre Football Manager 27, ve a Preferencias y elige Hollyman Skin como skin.",
      button: "Actualizado",
    },
    missingFiles: {
      status: "Faltan archivos del juego",
      headline: "Faltan algunos archivos del juego",
      body: (count: number, fix: string) =>
        count === 1
          ? `No se encontró ${n(count)} bundle en la carpeta del juego. ${fix} y vuelve a comprobarlo.`
          : `No se encontraron ${n(count)} bundles en la carpeta del juego. ${fix} y vuelve a comprobarlo.`,
      fixSteam: "Verifica los archivos del juego con Steam",
      fixLauncher: (launcher: string) => `Verifica o repara el juego en ${launcher}`,
    },
    filesChanged: {
      status: "Archivos del juego modificados",
      headline: "Algunos archivos del juego no coinciden",
      body: (gameVersion: string, version: string, count: number, launcher: string) =>
        count === 1
          ? `Tu juego está en la versión ${gameVersion}, compatible con Hollyman Skin ${version}, pero ${n(count)} bundle no es el original del juego. Puede que otro mod lo haya cambiado. En ${launcher}, verifica los archivos del juego y vuelve a comprobarlo.`
          : `Tu juego está en la versión ${gameVersion}, compatible con Hollyman Skin ${version}, pero ${n(count)} bundles no son los originales del juego. Puede que otro mod los haya cambiado. En ${launcher}, verifica los archivos del juego y vuelve a comprobarlo.`,
    },
    waiting: {
      status: "Esperando una actualización de Hollyman",
      headline: (gameVersion: string) => `Football Manager ya está en la versión ${gameVersion}`,
      body: (version: string, builds: string, gameVersion: string) =>
        `Hollyman Skin ${version} se hizo para la versión ${builds}, y sus bundles necesitan una actualización para la ${gameVersion}. Mientras tanto, la carpeta del skin sigue funcionando, y esta aplicación te ofrecerá la actualización cuando se publique.`,
      headlineUnknown: "El juego se ha actualizado",
      bodyUnknown:
        "Los bundles de Hollyman Skin necesitan una versión nueva para esta versión del juego. Mientras tanto, la carpeta del skin sigue funcionando, y esta aplicación te ofrecerá la actualización cuando se publique.",
    },
    gameTooOld: {
      status: "Hay que actualizar el juego",
      headline: (builds: string) => `Actualiza Football Manager a la versión ${builds}`,
      body: (gameVersion: string, version: string, builds: string, launcher: string) =>
        `Tu juego está en la versión ${gameVersion}. Hollyman Skin ${version} necesita la versión ${builds} y no funciona en versiones anteriores, así que aún no se puede instalar. Actualiza el juego en ${launcher} y vuelve a comprobarlo.`,
    },
    noManifest: {
      status: "Sin conexión",
      headline: "La información de versiones no está disponible",
      body: "Comprueba tu conexión y vuelve a intentarlo.",
    },
    appUpdateRequired: {
      status: "Hay que actualizar la aplicación",
      headline: "Actualiza primero Hollyman Skin Companion",
      body: (version: string, minApp: string, running: string) =>
        `Hollyman Skin ${version} necesita Hollyman Skin Companion ${minApp} o posterior. Tienes la versión ${running}.`,
      button: (version: string) => `Actualizar la aplicación a ${version}`,
    },
    platformNotReleased: {
      status: "Aún no disponible",
      headlineMac: "Aún no hay bundles para macOS",
      headlineWin: "Aún no hay bundles para Windows",
      body: (version: string) =>
        `Hollyman Skin ${version} no se ha publicado para esta plataforma. Vuelve a comprobarlo tras la próxima versión.`,
    },

    gameRunning: {
      title: "Football Manager 27 está abierto",
      body: "Cierra el juego antes de instalar. Los archivos no se pueden reemplazar mientras está abierto.",
    },
    recovered: {
      title: "Una instalación anterior no terminó",
      body: "Se restauraron los archivos originales, así que el juego está como estaba. Puedes empezar de nuevo.",
    },
    gamePass: {
      title: "Parece una instalación de Game Pass",
      body: "Game Pass suele mantener bloqueada la carpeta del juego. Si la instalación no puede escribir en ella, sigue los pasos manuales.",
    },
    devCopy:
      "La carpeta del skin es una copia de trabajo de git, así que la aplicación no la toca y solo gestiona los bundles.",
    stale: "No tienes conexión. Esta es la última información de versiones que guardó la aplicación.",
    appUpdate: (version: string) => `Hollyman Skin Companion ${version} está disponible`,

    untested: {
      title: (gameVersion: string) => `No probado con Football Manager ${gameVersion}`,
      release: (version: string, builds: string) => `Hollyman Skin ${version} se hizo para Football Manager ${builds}.`,
      installed:
        "Los archivos instalados siguen coincidiendo, así que puede que el skin funcione tal cual. Si alguna pantalla se ve mal, restaura los archivos originales en Ajustes y espera a la próxima versión de Hollyman.",
      notInstalled:
        "Los archivos del juego que reemplaza son iguales en tu versión, así que se puede instalar, pero no se ha probado con ella. Si alguna pantalla se ve mal, un clic en Ajustes restaura los originales.",
    },
  },

  firstRun: {
    title: "Encuentra tu juego",
    several: "Se encontró más de una instalación de Football Manager 27. Elige en cuál instalar Hollyman Skin.",
    notFound: "No se encontró Football Manager 27 en los lugares habituales. Elige la carpeta donde está instalado.",
    oneMore: "Se encontró el juego. Falta una carpeta más.",
    gameFolder: "Carpeta del juego",
    useThis: "Usar esta",
    pickMac: "Elige la aplicación Football Manager 27 o la carpeta que la contiene.",
    pickWin: "Elige la carpeta que contiene fm.exe. En Steam: Administrar y después Ver archivos locales.",
    userFolder: "Carpeta de datos de usuario",
    userHelp:
      "Es la carpeta que guarda tus partidas, skins y gráficos. Si aún no has iniciado el juego, inícialo una vez para que se cree la carpeta.",
  },

  changelog: {
    title: "Registro de cambios",
    openOnGitHub: "Abrir la versión en GitHub",
    emptyTitle: "Aún no hay notas de versión",
    emptyBody: "Las notas de versión aparecen aquí cuando la aplicación ha cargado la información de la última versión.",
    installed: "Instalada",
    latest: "Última",
  },

  extras: {
    title: "Extras",
    slotsTitle: "Ranuras de gráficos",
    slotsIntro: "Elige cada carpeta tú mismo. No se escanea nada hasta que elijas una.",
    slots: {
      stadiumBg: { title: "Fondos de estadio", body: "Foto exterior del estadio para FEA TV y la visión general del club." },
      stadiumIn: { title: "Interiores de estadio", body: "Foto interior del estadio, asignada por club y estadio." },
      city: { title: "Imágenes de ciudad", body: "Foto de la ciudad del club para la tarjeta de ciudad." },
      trophy: { title: "Trofeos", body: "Pack de trofeos con imágenes de competiciones." },
    },
    slotReady: "Listo",
    slotWarning: "Requiere atención",
    slotEmpty: "Sin seleccionar",
    slotNoPath: "Aún no hay carpeta seleccionada.",
    slotMapped: (count: number) => `${n(count)} asignados`,
    slotUnresolved: (count: number) => `${n(count)} sin resolver`,
    slotConflicts: (count: number) => `paquetes en conflicto: ${count}`,
    slotNativeBackgrounds: (count: number) => `${n(count)} fondo(s) nativo(s) conservados`,
    slotChooseFolder: "Elegir carpeta",
    slotChooseConfig: "Elegir config.xml",
    slotChooseRecovery: "Elegir config de recuperación",
    slotRecoveryReady: "Config de recuperación listo: solo se usa si no hay copia de Hollyman.",
    slotClear: "Quitar",
    slotFallbackWarning: "Los enlaces intermedios se guardan en una carpeta externa. Para las fotos en el juego, mantén el paquete dentro de graphics.",
    slotDetails: "Detalles",
    slotCopyPath: "Copiar ruta",
    slotCopied: "Copiado",
    slotDuplicateConfig: "Este config.xml ya está seleccionado en la otra ranura de estadio.",
    slotUnresolvedKept: (count: number) =>
      `${n(count)} imagen(es) no se pudieron asignar a una competición. Los archivos no se borraron; solo se informaron.`,
    slotReloadHint: "Tras un cambio, en FM27: Borrar caché → Recargar skin.",
    cleanupTitle: "Restos de versiones antiguas",
    cleanupIntro: "Elimina copias antiguas del Companion, archivos de enlaces y carpetas de enlaces sin uso. Tus paquetes gráficos y la versión actual se conservan.",
    cleanupButton: "Limpiar restos antiguos",
    cleanupReport: (exe: number, archives: number, links: number, fields: number, entries: number, bytes: string, failed: number) =>
      `Se eliminaron ${exe} copia(s) del EXE, ${archives} archivo(s) de enlaces y ${links} carpeta(s) de enlaces; se limpiaron ${fields} campo(s) de estado y ${entries} entrada(s) de slot; ${bytes} liberados${failed ? `; ${failed} elemento(s) fallaron` : ""}.`,
    trophies: "Trofeos",
    intro:
      "Hollyman Skin muestra el trofeo propio de cada competición si tienes un pack de trofeos. Si no, muestra un trofeo incluido en el skin.",
    noUserDirTitle: "Aún no se conoce la carpeta de datos de usuario",
    noUserDirBody: "Los trofeos van en su carpeta graphics. Primero elige la carpeta de datos de usuario en Ajustes.",
    yourPack: "Tu pack de trofeos",
    openFolder: "Abrir la carpeta de trofeos",
    undo: "Deshacer",
    setUp: "Configurar",
    noPack: "Aún no tienes un pack de trofeos. Sigue los pasos de abajo para añadir uno.",
    badNameTitle: "Una carpeta llamada trophies no funciona en el juego",
    badNameBody:
      "Football Manager 27 no muestra los trofeos de una carpeta con ese nombre. Cierra el juego y cambia el nombre de la carpeta a trophy, o vuelve a instalar el pack abajo y elimina la carpeta antigua.",
    updatePack: "Actualizar o reemplazar el pack",
    addPack: "Añadir un pack",
    downloadPack: "Descargar el Trophies Megapack de sortitoutsi",
    recommended: "Recomendado",
    otherPacks:
      "Otros packs también funcionan si sus imágenes llevan como nombre el ID de la competición o están asignadas en un config.xml.",
    getPack: "Consigue el pack",
    installZip: "Instala el ZIP",
    installZipBody: "Sus imágenes se copian a graphics/trophy, se renombran y se asignan para Hollyman Skin.",
    chooseZip: "Elegir ZIP",
    ownFolder: "¿Has extraído un pack tú mismo o ya tienes una carpeta de trofeos en graphics?",
    useFolder: "Usar una carpeta",
    states: {
      ready: "Listo",
      needsSetup: "Falta configurar",
      empty: "Vacío",
      missing: "No instalado",
    },
    noImages: "No se encontraron imágenes de trofeos",
    trophyCount: (count: number) => `${n(count)} ${count === 1 ? "trofeo" : "trofeos"}`,
    unmatched: (count: number) => `${n(count)} sin asignar`,
    stadiumsTitle: "Estadios en FEA TV",
    stadiumsIntro:
      "Muestra el estadio real de cada partido dentro de FEA TV en Portal y Calendario. Configura automáticamente graphics/Stadium/config.xml.",
    stadiumsYourPack: "Tu pack de estadios",
    stadiumsNoPack:
      "Aún no se detectó ningún pack en graphics/Stadium. Descarga el pack abajo o selecciona una carpeta existente.",
    stadiumsDownloadTitle: "Descargar el sortitoutsi Backgrounds Megapack",
    stadiumsDownloadBody:
      "Compatible automáticamente con sortitoutsi Backgrounds Megapack (IDs de club) y packs por ID de estadio (stadium_<ID>.jpg).",
    stadiumsOwnFolder: "¿Ya tienes un pack de estadios en otra carpeta dentro de graphics?",
    stadiumsOpenFolder: "Abrir carpeta de estadios",
    stadiumsStats: (clubs: number, images: number) => `${n(clubs)} clubes asignados · ${n(images)} imágenes`,
    stadiumsDoneTitle: (clubs: number) => `${n(clubs)} estadios configurados`,
    stadiumsDoneBody: "config.xml se actualizó para FEA TV. Reinicia FM27 para ver los estadios reales.",
    stadiumsUndoTitle: "Configuración de estadios restaurada",
    stadiumsUndoBody: "Se restauró el archivo config.xml original.",
    stadiumsPicker: "Elegir carpeta de estadios",
    startupTitle: "Acelerar el inicio",
    startupIntro:
      "Omite la espera del vídeo de inicio y el retardo del aviso de fotosensibilidad. El archivo original del juego se respalda y se puede restaurar con un clic.",
    startupEnable: "Activar",
    startupRestore: "Restaurar",
    startupOn: "Activado",
    startupOff: "Desactivado",
    gfxHubTitle: "Gestor de Gráficos Todo en Uno",
    gfxHubIntro:
      "Escanea automáticamente tu carpeta graphics de FM27 en busca de Caras, Camisetas 2D, Estadios, Ciudades y Trofeos, configura config.xml y te permite descargar e instalar los packs faltantes desde sortitoutsi.net.",
    gfxHubAutoSetup: "Escanear y configurar todo",
    gfxHubShowDetails: "Mostrar detalles",
    gfxHubHideDetails: "Ocultar detalles",
    gfxHubSources: (n: number) => `${n} carpeta(s) de origen`,
    gfxHubConflicts: (n: number) => `${n} paquete(s) en conflicto`,
    gfxHubUnresolved: (n: number) => `${n} imagen(es) sin resolver`,
    gfxHubCentralOwner: "Propietario central",
    gfxHubMappedItems: (n: number) => `${n} asignado(s)`,
    gfxHubMoreSources: (n: number) => `+${n} carpeta(s) más: usa Copiar diagnóstico para la lista completa`,
    layoutTitle: "Estructura de carpetas y soporte",
    layoutIntro: "Comprueba dónde están las carpetas de gráficos y copia un informe de diagnóstico completo cuando algo no aparece en el juego.",
    layoutFix: "Corregir estructura",
    copyFullDiagnostics: "Copiar diagnóstico completo",
    helpTitle: "Problemas habituales",
    helpDisk: "os error 112 / \"sin espacio\": libera espacio en la unidad que contiene la carpeta de gráficos y vuelve a ejecutar el escaneo automático.",
    helpReload: "Faltan fotos en el juego: cierra FM, ejecuta Escanear y configurar y luego, en FM Preferencias > Interfaz, recarga el skin.",
    helpConflicts: "Varios paquetes: solo el propietario aporta cada hueco; los demás aparecen como conflictos en los detalles.",
    helpExternal:
      "Las carpetas de estadios y ciudades elegidas fuera de graphics se usan en su sitio: config.xml decide las rutas y solo se enlazan en la carpeta central las fotos que coinciden, así que un paquete nunca se copia dos veces.",
    gfxHubSourceStates: {
      ready: "Listo",
      superseded: "Reemplazado por el propietario",
      needsSetup: "Requiere configuración",
      missing: "No encontrado",
      empty: "Vacío",
      external: "Carpeta externa (se usa en su sitio)",
    },
    layoutIssues: {
      graphicsFolder: "Carpeta de gráficos encontrada",
      nestedGraphics: "Hay una carpeta graphics dentro de graphics",
      stadiumLinks: "La carpeta de enlaces de estadios es plana",
      cityLinks: "La carpeta de enlaces de ciudades es plana",
      stadiumLinksConfig: "El config de enlaces de estadios es legible",
      cityLinksConfig: "El config de enlaces de ciudades es legible",
    },
    gfxHubCopyDiagnostics: "Copiar diagnóstico",
    gfxHubDiagnosticsCopied: "Copiado",
    gfxHubAutoDoneTitle: "Escaneo completado",
    gfxHubAutoDoneBody: (count: number) =>
      count > 0
        ? `Se configuraron ${n(count)} pack(s) automáticamente. Reinicia FM27.`
        : "Todos los packs detectados ya están configurados y listos.",
    gfxHubInstallDoneTitle: "Pack gráfico instalado",
    gfxHubInstallDoneBody: (files: number) => `Se extrajeron ${n(files)} archivo(s) y se actualizó config.xml.`,
    gfxHubItems: (items: number, folders: number) => `${n(items)} asignados · ${n(folders)} carpeta(s)`,
    gfxHubCategories: {
      faces: "Caras de jugadores (Táctica y Perfiles)",
      kits: "Camisetas 2D (Local / Visitante / Tercera)",
      stadiums: "Estadios",
      cities: "Fotos de ciudades",
      trophies: "Trofeos de competición",
    },
  },

  guide: {
    title: "Guía de actualización y uso",
    intro: "El mismo folleto que docs/UPDATE-BOOKLET.md, dentro de la app. Se mantiene sincronizado con README.md y los dos changelogs.",
    version: "2.0.0-alpha.18",
    updated: "Actualizado el 18 de diciembre de 2026",
    sections: {
      updates: {
        title: "1. Novedades",
        items: [
          {
            title: "Paquetes de estadios y ciudades desde cualquier carpeta o unidad",
            body: "Una carpeta elegida fuera de graphics se usa donde está. Companion configura su config.xml (el original queda como config.xml.hollyman-backup) y enlaza solo las fotos coincidentes en la carpeta central, así el paquete nunca se copia dos veces. En la misma unidad son enlaces duros; en otra unidad Windows no puede crearlos y solo se copian las fotos coincidentes.",
          },
          {
            title: "config.xml es la fuente de las rutas",
            body: "Se leen los config de la raíz y anidados bajo graphics. from= coincide sin distinguir mayúsculas, con o sin extensión y con \\ o /. to= entiende pictures/team|club|stadium/<id>/... ; los megapacks y configs personalizados se asignan por id de FM27 sin renombrar imágenes.",
          },
          {
            title: "Un solo paquete se mantiene simple",
            body: "Con un único paquete de estadios o ciudades dentro de graphics y sin carpeta externa, su propio config.xml es el propietario y no se crea carpeta de enlaces. Un segundo paquete o una carpeta externa devuelven la carpeta de enlaces combinada.",
          },
          {
            title: "Sin choques de nombres",
            body: "Los enlaces se llaman hmstad_<id> / hmcity_<id>, así ya no comparten raíz entre sí ni con logos y caras. FM27 indexa los gráficos por raíz y descarta los que chocan; eso podía dejar una tarjeta dibujando el kit por defecto.",
          },
          {
            title: "Imágenes de las tarjetas",
            body: "Las tarjetas de estadio y ciudad de Visión general del club, FEA TV y la pantalla de calendario/partidos muestran las fotos reales. Verificado en la visión general del Fenerbahçe.",
          },
          {
            title: "Avisos de skins y actualizaciones",
            body: "Un nuevo skin de club se anuncia una vez en tu idioma, y una nueva versión de Companion abre un popup descartable en Inicio. Al cerrarlo no vuelve para la misma versión; la siguiente versión se anuncia de nuevo.",
          },
          {
            title: "Fondos de Braga y Vitória revertidos",
            body: "Los dos fondos de club vuelven a sus versiones alpha.11 ya publicadas después de que Football Manager dejara de responder en la pantalla de inicio. El aviso y el popup de actualización de Companion no cambian.",
          },
          {
            title: "Canales de estadio y ciudad compatibles con ASF",
            body: "Los configs de estadio que mapean continent/<club> y los de ciudad que mapean nation/<club> se traducen ahora a los canales hmstadium / hmcity de Hollyman. La vista alternativa de estadio (person/<club>) también usa hmstadium, así que los packs de caras nunca se tocan. Los registros originales se conservan y se respaldan.",
          },
          {
            title: "Ranuras de gráficos manuales",
            body: "Las tarjetas de estadio y ciudad ahora solo aceptan un config.xml. Elige el config de tu paquete, revisa mapped / unresolved / paquetes en conflicto y luego usa Borrar caché y Recargar skin en FM27. Las copias antiguas del Companion, los archivos de enlaces y las carpetas de enlaces sin uso se limpian automáticamente, y desinstalar puede restaurar tus configs de gráficos.",
          },
        ],
      },
      updating: {
        title: "2. Cómo actualizar si ya lo tenías instalado",
        steps: [
          "Guarda la partida y cierra FM27 y Hollyman Skin Companion.",
          "Descarga el Companion 2.0.0-alpha.18 (instalador o portable) y el paquete de skin actual.",
          "Instala el nuevo Companion sobre el anterior; guarda el EXE antiguo como .bak si quieres volver.",
          "Abre Companion y pulsa Instalar si el skin es más antiguo que la app.",
          "Ejecuta Extras → Auto-Scan & Configure All y espera a que termine.",
          "Abre FM27: Preferencias → Restablecer → Borrar caché.",
          "Preferencias → Interfaz → Recargar skin (también en Detallado → Audio y visuales). Reinicia FM una vez si hace falta.",
          "Comprueba las tarjetas de Visión general del club, FEA TV y la pantalla de calendario/partidos.",
        ],
        after: "Puedes reactivar la caché cuando los gráficos sean visibles. Repite los pasos de borrar caché y recargar skin cada vez que añadas gráficos.",
      },
      backups: {
        title: "3. Copias de seguridad y reversión",
        items: [
          {
            title: "config.xml.hollyman-backup",
            body: "Está junto a cada config que Companion cambió y contiene el texto original.",
          },
          {
            title: "Hollyman Stadium Links / Hollyman City Links",
            body: "Carpetas centrales con config.xml, enlaces team/, links.tsv (de qué paquete viene cada foto) y hm-tv-fallback.jpg.",
          },
          {
            title: "Archivos .bak de Companion",
            body: "hollyman-companion.exe.bak-... en %LOCALAPPDATA%\\Hollyman Skin Companion.",
          },
          {
            title: "Copias de bundles del juego",
            body: "En backups\\<platform>, con nombre SHA-256 y registradas en state.json.",
          },
        ],
        steps: [
          "Cierra FM27 y Companion.",
          "Copia config.xml.hollyman-backup sobre config.xml en los paquetes de estadios y ciudades.",
          "Para que una carpeta de enlaces vuelva a ser propietaria, restaura su propio config.xml.hollyman-backup.",
          "Para quitar una carpeta externa, borra externalStadiumDirs / externalCityDirs de state.json.",
          "Copia el hollyman-companion.exe.bak-... deseado sobre hollyman-companion.exe.",
          "Abre FM27 y repite Borrar caché → Recargar skin.",
        ],
      },
    },
    future: {
      title: "Para futuras versiones",
      body: "Cada versión actualiza estas tres secciones en los 7 idiomas junto con docs/UPDATE-BOOKLET.md, README.md y los dos changelogs. El orden de las secciones nunca cambia.",
    },
  },

  settings: {
    title: "Ajustes",
    fontTitle: "Fuente",
    fontAlphabet: "Alfabeto",
    fontAuto: "Automático",
    fontLatin: "Latino",
    fontGreek: "Griego",
    fontCyrillic: "Cirílico",
    fontIntro: "Cambia la fuente de las tarjetas y paneles de Hollyman. El texto del juego no cambia.",
    fontDefault: "Fuente del juego",
    fontApply: "Aplicar",
    fontActive: (name: string) => `Activa: ${name}`,
    fontDefaultHint: "Se usa la fuente del juego.",
    folders: "Carpetas",
    gameFolder: "Carpeta del juego",
    gameDetail: (store: string, version: string | null) => (version ? `${store}, versión ${version}` : store),
    openGameFolder: "Abrir la carpeta del juego",
    userFolder: "Carpeta de datos de usuario",
    userDetail: "Hollyman Skin va en su carpeta skins",
    openUserFolder: "Abrir la carpeta de datos de usuario",
    backups: "Copias de seguridad",
    originalBundles: "Bundles originales",
    backupSize: (files: number, size: string) => `${n(files)} ${files === 1 ? "archivo" : "archivos"}, ${size}`,
    nothingBackedUp: "Aún no hay copia de seguridad",
    openBackupFolder: "Abrir la carpeta de copias de seguridad",
    restoreTitle: "Restaurar los bundles originales",
    restoreBody:
      "Vuelve a poner los bundles propios del juego y conserva la carpeta del skin. Si el juego ya ha reemplazado un archivo, no se toca.",
    restore: "Restaurar",
    verifyTitle: "Verificar los archivos del juego con Steam",
    verifyBody:
      "Steam reemplaza cualquier archivo del juego que falte o haya cambiado, incluidos los bundles de Hollyman Skin. Úsalo cuando el juego no cargue o se indique que hay archivos cambiados.",
    verify: "Verificar",
    uninstallTitle: "Desinstalar Hollyman Skin",
    uninstallBody:
      "Restaura los bundles originales y elimina los archivos del skin que instaló esta aplicación. No se elimina nada más.",
    uninstall: "Desinstalar",
    closeGame: "Cierra Football Manager 27 para restaurar o desinstalar.",
    app: "Aplicación",
    appTitle: (version: string) => `Hollyman Skin Companion ${version}`,
    appAvailable: (version: string) => `La versión ${version} está disponible.`,
    appChecks:
      "La aplicación busca una versión nueva cada vez que se abre. No se instala nada hasta que pulses un botón.",
    latestVersion: "Tienes la última versión.",
    checkFailed: "No se pudo buscar una actualización de la aplicación. Comprueba tu conexión y vuelve a intentarlo.",
    checking: "Comprobando",
    checkForUpdates: "Buscar actualizaciones",
    language: "Idioma",
    languageBody: "El idioma de la aplicación. Las notas de versión y el registro siguen en inglés.",
    logs: "Registros",
    logsBody:
      "Un registro en texto plano de lo que ha hecho la aplicación. Adjúntalo cuando informes de un problema. Contiene rutas de archivos y nada más sobre ti.",
    openLogFolder: "Abrir la carpeta de registros",
    privacy:
      "Hollyman Skin Companion solo se conecta a GitHub, para leer la lista de versiones y descargar archivos. No envía datos sobre ti. Fuentes: Big Shoulders y Geist, con licencia SIL Open Font License.",
  },

  pickers: {
    gameFolder: "Elige la carpeta de Football Manager 27",
    userFolder: "Elige la carpeta de datos de usuario de Football Manager 27",
    trophyPack: "Elige un pack de trofeos",
    trophyFolder: "Elige una carpeta de trofeos",
  },

  updatePrompt: {
    title: (version: string) => `¿Actualizar a ${version}?`,
    intro: "Novedades:",
    noNotes: "Esta versión no incluye notas de la versión.",
    confirm: "Descargar e instalar",
  },

  /** Estándar permanente de avisos: los nuevos skins se anuncian una vez en el idioma activo. */
  notifications: {
    skinsTitle: "Nuevos skins añadidos",
    skinsBody: (names: string) => `Nuevos skins de club listos para usar: ${names}.`,
    skinsAction: "Abrir temas",
  },
  updatePopup: {
    title: (version: string) => `Hollyman Skin Companion ${version} está disponible`,
    body: "Hay una nueva versión disponible. Puedes leer las notas de la versión antes de descargar nada.",
    later: "Más tarde",
    updateNow: "Actualizar ahora",
  },
  dialogs: {
    installed: {
      title: (version: string) => `Hollyman Skin ${version} está instalado`,
      replaced: (count: number) =>
        count === 1 ? `${n(count)} bundle reemplazado` : `${n(count)} bundles reemplazados`,
      noneReplaced: "No hizo falta reemplazar ningún bundle",
      skinUpdated: ", y la carpeta del skin está al día.",
      end: ".",
      next: "Abre Football Manager 27, ve a Preferencias y elige Hollyman Skin como skin.",
      devCopy: "La carpeta del skin es una copia de trabajo de git, así que no se ha tocado.",
    },
    restored: {
      titleUninstalled: "Hollyman Skin se ha desinstalado",
      titleRestored: "Bundles originales restaurados",
      restored: (count: number) =>
        count === 1
          ? `${n(count)} bundle restaurado desde la copia de seguridad.`
          : `${n(count)} bundles restaurados desde la copia de seguridad.`,
      noneRestored: "No hizo falta restaurar ningún bundle.",
      skinFilesRemoved: (count: number) =>
        count === 1 ? `${n(count)} archivo del skin eliminado.` : `${n(count)} archivos del skin eliminados.`,
      leftAlone: (count: number) =>
        count === 1
          ? "El juego ya había reemplazado 1 archivo, así que no se ha tocado."
          : `El juego ya había reemplazado ${n(count)} archivos, así que no se han tocado.`,
      missingBackup:
        "No hay copia de seguridad de los archivos de abajo. En Steam, haz clic derecho en Football Manager 27 y elige Propiedades, Archivos instalados, Verificar integridad de los archivos del juego para restaurarlos.",
      skinLeftAlone: "Esta aplicación no instaló la carpeta del skin, así que se ha dejado donde está.",
      switchSkin: "Si Hollyman Skin sigue seleccionado en el juego, vuelve al skin predeterminado en Preferencias.",
    },
    appUpdateFailed: (reason: string) =>
      `La actualización de la aplicación no se instaló (${reason}). Vuelve a intentarlo o descarga la última versión desde GitHub.`,
    installAnyway: {
      title: "¿Instalar de todos modos?",
      body: (version: string) =>
        `Estos archivos del juego no coinciden con ninguna versión del juego para la que se hizo Hollyman Skin ${version}. Probablemente el juego se ha actualizado, u otro mod los ha cambiado.`,
      risk: "Reemplazarlos por bundles hechos para otra versión del juego puede impedir que el juego cargue. Antes se hace una copia de seguridad de cada archivo, y Restaurar los bundles originales en Ajustes los vuelve a poner.",
      safer: "Es más seguro esperar a la próxima versión de Hollyman Skin.",
      confirm: "Instalar de todos modos",
    },
    restore: {
      title: "¿Restaurar los bundles originales?",
      body: "Los bundles propios del juego se copian desde la copia de seguridad. La carpeta del skin se queda, pero Hollyman Skin no se verá bien sin sus bundles. Puedes volver a instalarlo cuando quieras.",
      confirm: "Restaurar",
    },
    uninstall: {
      restoreGraphics: "Restaurar también los ajustes de gráficos",
      preserveHmChannels: "Conservar los canales de estadio/ciudad de Hollyman",
      title: "¿Desinstalar Hollyman Skin?",
      body: "Se restauran los bundles originales y se eliminan los archivos del skin que instaló esta aplicación. Tus partidas guardadas y tus otros skins no se tocan.",
      switchFirst: "Si Hollyman Skin está seleccionado, vuelve antes al skin predeterminado en las Preferencias del juego.",
      confirm: "Desinstalar",
    },
    verifying: {
      title: "Steam está verificando los archivos del juego",
      body: "Steam muestra su propio progreso y descarga lo que falte o haya cambiado. Puede tardar unos minutos.",
      next: "Cuando Steam diga que ha terminado, vuelve aquí y elige Comprobar de nuevo en Inicio.",
    },
    steamFailed: "No se pudo contactar con Steam",
    verify: {
      title: "¿Verificar los archivos del juego con Steam?",
      body: "Steam comprueba todos los archivos de Football Manager 27 y descarga copias nuevas de los que falten o hayan cambiado.",
      withSkin:
        "Eso incluye los bundles de Hollyman Skin, que Steam cambia por los originales del juego. Después, vuelve a instalar Hollyman Skin aquí.",
      withoutSkin: "También se deshacen los cambios que otros mods hayan hecho en los archivos propios del juego.",
      untouched: "Tus partidas guardadas, tu carpeta de skins y tus copias de seguridad no se tocan.",
      confirm: "Verificar con Steam",
    },
    badFolder: "Esa carpeta no sirve",
    badFile: "Ese archivo no sirve",
    openFailed: "No se pudo abrir la carpeta",
    trophiesFailed: "No se configuraron los trofeos",
    undoFailed: "No se deshizo la configuración de trofeos",
    trophiesDone: {
      title: (count: number) =>
        count === 1 ? `${n(count)} trofeo configurado` : `${n(count)} trofeos configurados`,
      renamed: (count: number) =>
        count === 1
          ? `${n(count)} imagen renombrada a <id>_trophy.png, y config.xml la asigna para Hollyman Skin.`
          : `${n(count)} imágenes renombradas a <id>_trophy.png, y config.xml las asigna para Hollyman Skin.`,
      alreadyNamed: "Las imágenes ya tenían el nombre correcto. config.xml las asigna para Hollyman Skin.",
      unmatched: (count: number) =>
        count === 1
          ? "1 imagen no se pudo asignar a ninguna competición, así que no se ha tocado."
          : `${n(count)} imágenes no se pudieron asignar a ninguna competición, así que no se han tocado.`,
      reload: "Si Football Manager 27 está abierto, usa Recargar skin o reinicia el juego para verlos.",
    },
    installPack: {
      title: "¿Instalar este pack de trofeos?",
      found: (count: number) =>
        `${count === 1 ? `Se ha encontrado ${n(count)} trofeo` : `Se han encontrado ${n(count)} trofeos`}. Las imágenes se copian a graphics/trophy en tu carpeta de datos de usuario, se renombran a <id>_trophy.png y se asignan en config.xml para Hollyman Skin.`,
      body: "Sus imágenes se copian a graphics/trophy en tu carpeta de datos de usuario, se renombran a <id>_trophy.png y se asignan en config.xml para Hollyman Skin.",
      kept: "Las imágenes que ya están ahí se conservan, salvo que el pack tenga una más nueva para la misma competición.",
      confirm: "Instalar",
    },
    setUp: {
      title: "¿Configurar esta carpeta?",
      found: (count: number) =>
        count === 1 ? `Se ha encontrado ${n(count)} trofeo.` : `Se han encontrado ${n(count)} trofeos.`,
      rename: (count: number) =>
        count === 1
          ? "1 imagen se renombra a <id>_trophy.png donde está, y se reescribe config.xml para asignarlas para Hollyman Skin."
          : `${n(count)} imágenes se renombran a <id>_trophy.png donde están, y se reescribe config.xml para asignarlas para Hollyman Skin.`,
      rewrite: "Se reescribe config.xml para asignarlas para Hollyman Skin.",
      undoable: "El config.xml original se guarda junto al nuevo, y Deshacer deja la carpeta como estaba.",
      badNameBody:
        "Football Manager 27 no muestra los trofeos de una carpeta con ese nombre. Primero cámbiale el nombre a trophy y vuelve a elegirla.",
      confirm: "Configurar",
    },
    undo: {
      title: "¿Deshacer la configuración de trofeos?",
      body: "Las imágenes recuperan sus nombres originales y se restaura el config.xml original. No se elimina ninguna imagen. Hollyman Skin muestra su trofeo incluido hasta que se vuelva a configurar la carpeta.",
      confirm: "Deshacer",
      doneTitle: "La carpeta de trofeos está como estaba",
      renamed: (count: number) =>
        count === 1
          ? `${n(count)} imagen ha recuperado su nombre`
          : `${n(count)} imágenes han recuperado su nombre`,
      configRestored: ", y se ha restaurado el config.xml original.",
      end: ".",
    },
    noTrophies: {
      title: "No se encontraron trofeos ahí",
      body: "Un pack de trofeos tiene imágenes PNG con el ID de la competición como nombre, como 11.png, o un config.xml que las asigna a las competiciones.",
    },
    alreadySetUp: {
      title: "Esa carpeta ya está configurada",
      body: (count: number) =>
        count === 1
          ? `${n(count)} trofeo ya tiene nombre y está asignado para Hollyman Skin. No hay nada que hacer.`
          : `${n(count)} trofeos ya tienen nombre y están asignados para Hollyman Skin. No hay nada que hacer.`,
      badNameBody:
        "Football Manager 27 no muestra los trofeos de una carpeta con ese nombre. Cierra el juego y cámbiale el nombre a trophy.",
    },
  },

  engine: {
    network: (reason: string) =>
      `No se pudo conectar con el servidor de versiones (${reason}). Comprueba tu conexión y vuelve a intentarlo.`,
    signature: (reason: string) =>
      `El manifiesto de la versión no superó la comprobación de firma (${reason}). No se ha cambiado nada. Vuelve a intentarlo más tarde.`,
    manifest: (reason: string) =>
      `El manifiesto de la versión no es válido (${reason}). No se ha cambiado nada. Vuelve a intentarlo más tarde.`,
    hashMismatch: (name: string) =>
      `${name} no coincide con su suma de comprobación. No se ha cambiado nada. Vuelve a intentarlo.`,
    gameRunning: "Football Manager 27 está abierto. Cierra el juego y vuelve a intentarlo.",
    notWritable: (path: string, hint: string) => `Hollyman Skin Companion no puede escribir en ${path}. ${hint}`,
    hintGamePass:
      "Game Pass mantiene bloqueada esta carpeta, así que Hollyman Skin Companion no puede cambiarla. Sigue los pasos manuales del README.",
    hintAdmin: "Reinicia Hollyman Skin Companion como administrador y vuelve a intentarlo.",
    hintMac:
      "Abre Ajustes del Sistema > Privacidad y seguridad > Gestión de apps, permite Hollyman Skin Companion y vuelve a intentarlo.",
    hintFolder: "Comprueba que la carpeta existe y no es de solo lectura, o elige otra carpeta en Ajustes.",
    blocked: (count: number) =>
      count === 1
        ? "1 archivo del juego no coincide con ninguna versión compatible del juego. El juego se ha actualizado, u otro mod lo ha cambiado."
        : `${n(count)} archivos del juego no coinciden con ninguna versión compatible del juego. El juego se ha actualizado, u otro mod los ha cambiado.`,
    missingGameFiles: (count: number) =>
      count === 1
        ? "Falta 1 archivo del juego. En Steam, usa Verificar integridad de los archivos del juego y vuelve a intentarlo."
        : `Faltan ${n(count)} archivos del juego. En Steam, usa Verificar integridad de los archivos del juego y vuelve a intentarlo.`,
    cancelled: "Cancelado. No se ha cambiado nada.",
    noGame: "No se encontró Football Manager 27. Elige la carpeta del juego en Ajustes.",
    noUserDir: "No se encontró la carpeta de datos de usuario de Football Manager 27. Elígela en Ajustes.",
    appTooOld: (required: string, running: string) =>
      `Esta versión necesita Hollyman Skin Companion ${required} o posterior. Tienes la versión ${running}. Actualiza primero la aplicación.`,
    gameTooOld: (game: string, required: string) =>
      `Football Manager 27 está en la versión ${game}, y esta versión de Hollyman necesita la versión ${required} o posterior. No se ha cambiado nada. Actualiza el juego y vuelve a intentarlo.`,
    platformNotReleased: (platform: string) => `Esta versión aún no tiene bundles para ${platform}.`,
    noRelease: "Aún no se ha cargado la información de versiones. Comprueba tu conexión y vuelve a intentarlo.",
  },
  themes: {
    title: "Temas y Variantes de Club",
    subtitle: "Cambia la paleta de colores y ediciones de club de Hollyman Skin al instante en Windows y macOS.",
    openThemes: "Temas y Variantes",
    filterLabel: "Categorías de temas",
    searchPlaceholder: "Buscar club o tema...",
    filters: { all: "Todos", signature: "Firma", club: "Ligas del mundo", special: "Especial" },
    leagueLabel: "Carpetas de ligas",
    backToLeagues: "Todas las ligas",
    selectLeagueHint: "Elige una carpeta de liga para explorar los temas de sus clubes.",
    clubCount: (count: number) => `${count} ${count === 1 ? "club" : "clubes"}`,
    leagues: {
      bundesliga: "Bundesliga",
      "premier-league": "Premier League",
      "serie-a": "Serie A",
      "la-liga": "La Liga",
      "super-lig": "Süper Lig",
      brasileirao: "Brasileirão Série A",
      "primeira-liga": "Liga Portugal",
    },
    active: "Activo",
    apply: "Aplicar",
    applied: "Activo",
    applying: "Aplicando...",
    notInstalledTitle: "Hollyman Skin aún no está instalado",
    notInstalledBody: "Instala Hollyman Skin primero para aplicar tu variante de color o club en FM27.",
    installFirst: "Instalar Hollyman Skin",
    reloadHint: "Tras cambiar de tema, recarga el skin en las Preferencias de FM27 o reinicia el juego.",
  },
  fixtureArt: {
    title: "Arte de Partidos (25 Ligas)",
    intro: "Estilos de competición para 25 ligas y copas, incluyendo Süper Lig, LaLiga, Premier League, Serie A y Bundesliga.",
    enabled: "Activado",
    disabled: "Desactivado",
    enable: "Activar",
    disable: "Desactivar",
    openFolder: "Abrir carpeta de competiciones",
    customHint: "Opcional: añade imágenes JPG/PNG con el ID de la competición (ej. 130286.jpg) en assets/competitions.",
  },
  quickAdvance: {
    title: "Barra de Avance Rápido",
    intro: "Barra opcional a la izquierda en la sub-navegación superior: avanza 7 días, 30 días o directo al próximo partido (se detiene automáticamente en día de partido).",
    enabled: "Activo",
    disabled: "Desactivado",
    enable: "Activar Avance Rápido",
    disable: "Desactivar y Restaurar",
    working: "Aplicando...",
    buttonsLabel: "Botones visibles (elige los que quieras)",
    btn7d: "7 días",
    btn30d: "30 días",
    btnMatch: "Volver en el próximo partido",
    safetyNote: "Se crea una copia de seguridad automática antes de activar. Al desactivar o desinstalar se restaura el archivo original de FM27. Cierra FM27 antes de cambiar.",
    closeGameHint: "Cierra Football Manager 27 antes de activar o desactivar.",
  },
};

export default es;
