// Brazilian Portuguese.
import type { Strings } from "./en";

const n = (value: number) => value.toLocaleString("pt-BR");

const pt: Strings = {
  nav: {
    sections: "Seções",
    home: "Início",
    themes: "Temas",
    changelog: "Alterações",
    extras: "Extras",
    guide: "Guia",
    settings: "Configurações",
    minimise: "Minimizar",
    maximise: "Maximizar",
    restore: "Restaurar",
    close: "Fechar",
  },

  common: {
    cancel: "Cancelar",
    done: "Pronto",
    checkAgain: "Verificar de novo",
    tryAgain: "Tentar de novo",
    change: "Alterar",
    chooseFolder: "Escolher pasta",
    notFound: "Não encontrado",
    unknown: "Desconhecido",
    none: "Nenhum",
    dismiss: "Dispensar",
    verifyGameFiles: "Verificar arquivos do jogo",
    updateTheApp: "Atualizar o aplicativo",
    openManualSteps: "Abrir os passos manuais",
    or: (items: string[]) => items.join(" ou "),
  },

  stores: {
    steam: "Steam",
    epic: "Epic Games",
    gamePass: "Game Pass",
    manual: "Escolhido por você",
  },

  tasks: {
    install: "Instalando a Hollyman Skin",
    restore: "Restaurando os bundles originais",
    uninstall: "Desinstalando a Hollyman Skin",
    appUpdate: "Atualizando o Hollyman Skin Companion",
    trophies: "Configurando os troféus",
    trophyUndo: "Desfazendo a configuração dos troféus",
  },

  progress: {
    gettingReady: "Preparando",
    cancelling: "Cancelando",
    details: "Detalhes",
    hideDetails: "Ocultar detalhes",
    almostDone: "Quase pronto. Mantenha o aplicativo aberto.",
    nothingLogged: "Nada registrado ainda.",
    downloadingApp: "Baixando o aplicativo",
    restarting: "Reiniciando",
    steps: {
      checking: "Verificando os arquivos do jogo",
      downloading: "Baixando",
      backingUp: "Fazendo backup dos bundles originais",
      staging: "Preparando os arquivos",
      swapping: "Instalando",
      finishing: "Finalizando",
      restoring: "Restaurando os bundles originais",
      copying: "Copiando as imagens dos troféus",
      configuring: "Configurando os troféus",
    },
  },

  home: {
    checking: "Verificando os arquivos do jogo",
    yourLauncher: "o seu launcher",
    installAnyway: "Instalar mesmo assim",
    viewChangelog: "Ver alterações",
    failed: "Não deu certo",
    restartAsAdmin: "Reiniciar como administrador",
    howToVerify: "Como verificar os arquivos do jogo",

    installFromZip: "Instalar a partir de ZIP",
    facts: {
      installed: "Instalada",
      latest: "Mais recente",
      gameVersion: "Versão do jogo",
      game: "Jogo",
      gameFrom: (store: string) => `Jogo, ${store}`,
      latestOn: (version: string, date: string) => `${version}, ${date}`,
    },

    notInstalled: {
      status: "Não instalada",
      headline: (version: string) => `Instalar a Hollyman Skin ${version}`,
      body: (size: string) =>
        `Download de ${size}. Antes, é feito um backup dos bundles originais do jogo, e um clique os restaura.`,
      button: "Instalar",
    },
    updateAvailable: {
      status: "Atualização disponível",
      headline: (version: string) => `A Hollyman Skin ${version} está pronta`,
      body: (size: string) => `Download de ${size}. Só os arquivos que mudaram são substituídos.`,
      button: (version: string) => `Atualizar para a ${version}`,
    },
    repair: {
      status: "Precisa de reparo",
      headline: "Alguns arquivos mudaram",
      body: (count: number, version: string, size: string) =>
        count === 1
          ? `${n(count)} item não corresponde mais à Hollyman Skin ${version}. O reparo baixa ${size} e o corrige.`
          : `${n(count)} itens não correspondem mais à Hollyman Skin ${version}. O reparo baixa ${size} e os corrige.`,
      button: "Reparar",
    },
    upToDate: {
      status: "Atualizada",
      headline: (version: string) => `A Hollyman Skin ${version} está instalada`,
      body: "Abra o Football Manager 27, vá em Preferências e escolha a Hollyman Skin como sua skin.",
      button: "Atualizada",
    },
    missingFiles: {
      status: "Arquivos do jogo ausentes",
      headline: "Faltam alguns arquivos do jogo",
      body: (count: number, fix: string) =>
        `${n(count)} ${count === 1 ? "bundle não foi encontrado" : "bundles não foram encontrados"} na pasta do jogo. ${fix} e confira de novo.`,
      fixSteam: "Verifique os arquivos do jogo com a Steam",
      fixLauncher: (launcher: string) => `Verifique ou repare o jogo usando ${launcher}`,
    },
    filesChanged: {
      status: "Arquivos do jogo alterados",
      headline: "Alguns arquivos do jogo não conferem",
      body: (gameVersion: string, version: string, count: number, launcher: string) =>
        `Seu jogo está na versão ${gameVersion}, que a Hollyman Skin ${version} suporta, mas ${n(count)} ${count === 1 ? "bundle não é o original do jogo. Outro mod pode tê-lo alterado" : "bundles não são os originais do jogo. Outro mod pode tê-los alterado"}. Verifique os arquivos do jogo usando ${launcher} e confira de novo.`,
    },
    waiting: {
      status: "Aguardando uma atualização da Hollyman",
      headline: (gameVersion: string) => `O Football Manager agora está na ${gameVersion}`,
      body: (version: string, builds: string, gameVersion: string) =>
        `A Hollyman Skin ${version} foi feita para a ${builds}, e os bundles dela precisam de uma nova versão para a ${gameVersion}. A pasta da skin continua funcionando enquanto isso, e este aplicativo vai oferecer a atualização quando ela for publicada.`,
      headlineUnknown: "O jogo foi atualizado",
      bodyUnknown:
        "Os bundles da Hollyman Skin precisam de uma nova versão para esta build do jogo. A pasta da skin continua funcionando enquanto isso, e este aplicativo vai oferecer a atualização quando ela for publicada.",
    },
    gameTooOld: {
      status: "Atualização do jogo necessária",
      headline: (builds: string) => `Atualize o Football Manager para a ${builds}`,
      body: (gameVersion: string, version: string, builds: string, launcher: string) =>
        `Seu jogo está na ${gameVersion}. A Hollyman Skin ${version} precisa da ${builds} e não funciona em versões anteriores, então ainda não pode ser instalada. Atualize o jogo usando ${launcher} e confira de novo.`,
    },
    noManifest: {
      status: "Offline",
      headline: "As informações da versão não estão disponíveis",
      body: "Verifique sua conexão e tente de novo.",
    },
    appUpdateRequired: {
      status: "Atualização do aplicativo necessária",
      headline: "Atualize o Hollyman Skin Companion primeiro",
      body: (version: string, minApp: string, running: string) =>
        `A Hollyman Skin ${version} precisa do Hollyman Skin Companion ${minApp} ou mais recente. Você tem a ${running}.`,
      button: (version: string) => `Atualizar o aplicativo para a ${version}`,
    },
    platformNotReleased: {
      status: "Ainda não disponível",
      headlineMac: "Ainda não há bundles para macOS",
      headlineWin: "Ainda não há bundles para Windows",
      body: (version: string) =>
        `A Hollyman Skin ${version} não foi publicada para esta plataforma. Confira de novo depois da próxima versão.`,
    },

    gameRunning: {
      title: "O Football Manager 27 está aberto",
      body: "Feche o jogo antes de instalar. Os arquivos não podem ser substituídos com ele aberto.",
    },
    recovered: {
      title: "Uma instalação anterior não terminou",
      body: "Os arquivos originais foram devolvidos, então o jogo está como estava. Você pode começar de novo.",
    },
    gamePass: {
      title: "Parece uma instalação do Game Pass",
      body: "O Game Pass costuma manter a pasta do jogo bloqueada. Se a instalação não conseguir gravar nela, use os passos manuais.",
    },
    devCopy:
      "A pasta da skin é uma cópia de trabalho do git, então o aplicativo não mexe nela e cuida apenas dos bundles.",
    stale: "Você está offline. Estas são as últimas informações de versão que o aplicativo salvou.",
    appUpdate: (version: string) => `O Hollyman Skin Companion ${version} está disponível`,

    untested: {
      title: (gameVersion: string) => `Não testada com o Football Manager ${gameVersion}`,
      release: (version: string, builds: string) => `A Hollyman Skin ${version} foi feita para o Football Manager ${builds}.`,
      installed:
        "Os arquivos instalados ainda conferem, então a skin pode funcionar como está. Se as telas parecerem erradas, restaure os arquivos originais em Configurações e aguarde a próxima versão da Hollyman.",
      notInstalled:
        "Os arquivos do jogo que ela substitui são iguais na sua versão, então ela pode ser instalada, mas não foi testada nessa versão. Se as telas parecerem erradas, um clique em Configurações restaura os originais.",
    },
  },

  firstRun: {
    title: "Encontre o seu jogo",
    several: "Mais de uma instalação do Football Manager 27 foi encontrada. Escolha em qual delas instalar a Hollyman Skin.",
    notFound: "O Football Manager 27 não foi encontrado nos lugares de costume. Escolha a pasta onde ele está instalado.",
    oneMore: "O jogo foi encontrado. Falta mais uma pasta.",
    gameFolder: "Pasta do jogo",
    useThis: "Usar esta",
    pickMac: "Escolha o aplicativo Football Manager 27 ou a pasta que o contém.",
    pickWin: "Escolha a pasta que contém fm.exe. Na Steam: Gerenciar, depois Explorar arquivos locais.",
    userFolder: "Pasta de dados do usuário",
    userHelp:
      "É a pasta que guarda seus jogos salvos, skins e gráficos. Se você ainda não abriu o jogo, abra uma vez para que a pasta seja criada.",
  },

  changelog: {
    title: "Registro de alterações",
    openOnGitHub: "Abrir a versão no GitHub",
    emptyTitle: "Ainda não há notas de versão",
    emptyBody: "As notas de versão aparecem aqui quando o aplicativo carregar as informações da versão mais recente.",
    installed: "Instalada",
    latest: "Mais recente",
  },

  extras: {
    title: "Extras",
    slotsTitle: "Slots de gráficos",
    slotsIntro: "Escolhe cada pasta tu mesmo. Nada é analisado até escolheres.",
    slots: {
      stadiumBg: { title: "Fundos de estádio", body: "Foto exterior do estádio para a FEA TV e a visão geral do clube." },
      stadiumIn: { title: "Interiores de estádio", body: "Foto interior do estádio, associada por clube e estádio." },
      city: { title: "Imagens de cidade", body: "Foto da cidade do clube para o cartão de cidade." },
      trophy: { title: "Troféus", body: "Pacote de troféus com imagens das competições." },
    },
    slotReady: "Pronto",
    slotWarning: "Requer atenção",
    slotEmpty: "Não selecionado",
    slotNoPath: "Ainda não há pasta selecionada.",
    slotMapped: (count: number) => `${n(count)} associados`,
    slotUnresolved: (count: number) => `${n(count)} por resolver`,
    slotConflicts: (count: number) => `pacotes em conflito: ${count}`,
    slotNativeBackgrounds: (count: number) => `${n(count)} fundo(s) nativo(s) mantidos`,
    slotChooseFolder: "Escolher pasta",
    slotChooseConfig: "Escolher config.xml",
    slotChooseRecovery: "Escolher config de recuperação",
    slotRecoveryReady: "Config de recuperação pronto - usado apenas se não houver cópia Hollyman.",
    slotClear: "Remover",
    slotFallbackWarning: "Os links intermédios ficam numa pasta externa. Para as fotos no jogo, mantém o pacote dentro de graphics.",
    slotDetails: "Detalhes",
    slotCopyPath: "Copiar caminho",
    slotCopied: "Copiado",
    slotDuplicateConfig: "Este config.xml já está selecionado no outro slot de estádio.",
    slotUnresolvedKept: (count: number) =>
      `${n(count)} imagem(ns) não foram associadas a uma competição. Os ficheiros não foram apagados; apenas reportados.`,
    slotReloadHint: "Após uma alteração, no FM27: Limpar cache → Recarregar skin.",
    cleanupTitle: "Restos de versões antigas",
    cleanupIntro: "Remove cópias antigas do Companion, arquivos de links e pastas de links sem uso. Os teus pacotes gráficos e a versão atual ficam.",
    cleanupButton: "Limpar restos antigos",
    cleanupReport: (exe: number, archives: number, links: number, fields: number, entries: number, bytes: string, failed: number) =>
      `Removidos ${exe} backup(s) do EXE, ${archives} arquivo(s) de links e ${links} pasta(s) de links; limpos ${fields} campo(s) de estado e ${entries} registo(s) de slot; ${bytes} libertados${failed ? `; ${failed} item(ns) falharam` : ""}.`,
    trophies: "Troféus",
    intro:
      "A Hollyman Skin mostra o troféu de cada competição quando você tem um pacote de troféus. Sem ele, mostra um troféu incluído na skin.",
    noUserDirTitle: "A pasta de dados do usuário ainda não é conhecida",
    noUserDirBody: "Os troféus ficam na pasta graphics dela. Escolha primeiro a pasta de dados do usuário em Configurações.",
    yourPack: "Seu pacote de troféus",
    openFolder: "Abrir a pasta de troféus",
    undo: "Desfazer",
    setUp: "Configurar",
    noPack: "Ainda não há pacote de troféus. Siga os passos abaixo para adicionar um.",
    badNameTitle: "Uma pasta chamada trophies não funciona no jogo",
    badNameBody:
      "O Football Manager 27 não mostra troféus de uma pasta com esse nome. Feche o jogo e renomeie a pasta para trophy, ou instale o pacote de novo abaixo e remova a pasta antiga.",
    updatePack: "Atualizar ou substituir o pacote",
    addPack: "Adicionar um pacote",
    downloadPack: "Baixar o Trophies Megapack do sortitoutsi",
    recommended: "Recomendado",
    otherPacks:
      "Outros pacotes também funcionam, desde que as imagens tenham o ID da competição como nome ou estejam associadas em um config.xml.",
    getPack: "Baixar o pacote",
    installZip: "Instalar o ZIP",
    installZipBody: "As imagens são copiadas para graphics/trophy, renomeadas e associadas para a Hollyman Skin.",
    chooseZip: "Escolher ZIP",
    ownFolder: "Extraiu um pacote por conta própria ou já tem uma pasta de troféus em graphics?",
    useFolder: "Usar uma pasta",
    states: {
      ready: "Pronto",
      needsSetup: "Precisa de configuração",
      empty: "Vazio",
      missing: "Não instalado",
    },
    noImages: "Nenhuma imagem de troféu encontrada",
    trophyCount: (count: number) => `${n(count)} ${count === 1 ? "troféu" : "troféus"}`,
    unmatched: (count: number) => `${n(count)} sem correspondência`,
    stadiumsTitle: "Estádios na FEA TV",
    stadiumsIntro:
      "Mostra o estádio real de cada partida dentro da FEA TV no Portal e Calendário. Configura automaticamente o graphics/Stadium/config.xml.",
    stadiumsYourPack: "Seu pacote de estádios",
    stadiumsNoPack:
      "Nenhum pacote encontrado em graphics/Stadium. Baixe o pacote abaixo ou escolha uma pasta existente.",
    stadiumsDownloadTitle: "Baixar o sortitoutsi Backgrounds Megapack",
    stadiumsDownloadBody:
      "Funciona automaticamente com o sortitoutsi Backgrounds Megapack (IDs de clubes) e pacotes por ID de estádio (stadium_<ID>.jpg).",
    stadiumsOwnFolder: "Já tem um pacote de estádios em outra pasta dentro de graphics?",
    stadiumsOpenFolder: "Abrir pasta de estádios",
    stadiumsStats: (clubs: number, images: number) => `${n(clubs)} clubes mapeados · ${n(images)} imagens`,
    stadiumsDoneTitle: (clubs: number) => `${n(clubs)} estádios configurados`,
    stadiumsDoneBody: "config.xml foi atualizado para a FEA TV. Reinicie o FM27 para ver os estádios reais.",
    stadiumsUndoTitle: "Configuração de estádios restaurada",
    stadiumsUndoBody: "O arquivo config.xml original foi restaurado.",
    stadiumsPicker: "Escolher pasta de estádios",
    startupTitle: "Início mais rápido",
    startupIntro:
      "Salta a espera do vídeo inicial e o atraso do aviso de fotossensibilidade. O ficheiro original do jogo é guardado e pode ser restaurado com um clique.",
    startupEnable: "Ativar",
    startupRestore: "Restaurar",
    startupOn: "Ativo",
    startupOff: "Desativado",
    gfxHubTitle: "Gerenciador Gráfico Tudo-em-Um",
    gfxHubIntro:
      "Escaneia automaticamente sua pasta graphics do FM27 (Faces, Uniformes 2D, Estádios, Cidades e Troféus), configura config.xml por clube e permite baixar e instalar pacotes faltantes pelo sortitoutsi.net.",
    gfxHubAutoSetup: "Escanear e configurar tudo",
    gfxHubShowDetails: "Mostrar detalhes",
    gfxHubHideDetails: "Ocultar detalhes",
    gfxHubSources: (n: number) => `${n} pasta(s) de origem`,
    gfxHubConflicts: (n: number) => `${n} pacote(s) em conflito`,
    gfxHubUnresolved: (n: number) => `${n} imagem(ns) não resolvida(s)`,
    gfxHubCentralOwner: "Proprietário central",
    gfxHubMappedItems: (n: number) => `${n} associado(s)`,
    gfxHubMoreSources: (n: number) => `+${n} pasta(s) - use Copiar diagnóstico para a lista completa`,
    layoutTitle: "Estrutura de pastas e suporte",
    layoutIntro: "Verifica onde estão as pastas de gráficos e copia um relatório de diagnóstico completo quando algo não aparece no jogo.",
    layoutFix: "Corrigir estrutura",
    copyFullDiagnostics: "Copiar diagnóstico completo",
    helpTitle: "Problemas comuns",
    helpDisk: "os error 112 / \"sem espaço\": libere espaço na unidade da pasta de gráficos e execute a verificação automática novamente.",
    helpReload: "Fotos ausentes no jogo: feche o FM, execute Verificar e configurar e depois, em FM Preferências > Interface, recarregue o skin.",
    helpConflicts: "Vários pacotes: apenas o proprietário fornece cada espaço; os outros aparecem como conflitos nos detalhes.",
    helpExternal:
      "As pastas de estádios e cidades escolhidas fora de graphics são usadas no local: o config.xml decide os caminhos e só as fotos correspondentes são ligadas à pasta central, portanto um pacote nunca é copiado duas vezes.",
    gfxHubSourceStates: {
      ready: "Pronto",
      superseded: "Substituído pelo proprietário",
      needsSetup: "Configuração necessária",
      missing: "Ausente",
      empty: "Vazio",
      external: "Pasta externa (usada no local)",
    },
    layoutIssues: {
      graphicsFolder: "Pasta de gráficos encontrada",
      nestedGraphics: "Há uma pasta graphics dentro de graphics",
      stadiumLinks: "A pasta de links de estádios é plana",
      cityLinks: "A pasta de links de cidades é plana",
      stadiumLinksConfig: "O config de links de estádios é legível",
      cityLinksConfig: "O config de links de cidades é legível",
    },
    gfxHubCopyDiagnostics: "Copiar diagnóstico",
    gfxHubDiagnosticsCopied: "Copiado",
    gfxHubAutoDoneTitle: "Escaneamento concluído",
    gfxHubAutoDoneBody: (count: number) =>
      count > 0
        ? `${n(count)} pacote(s) configurado(s) automaticamente. Reinicie o FM27.`
        : "Todos os pacotes gráficos detectados já estão prontos.",
    gfxHubInstallDoneTitle: "Pacote gráfico instalado",
    gfxHubInstallDoneBody: (files: number) => `${n(files)} arquivo(s) extraído(s) e config.xml atualizado.`,
    gfxHubItems: (items: number, folders: number) => `${n(items)} mapeados · ${n(folders)} pasta(s)`,
    gfxHubCategories: {
      faces: "Faces de jogadores (Tática e Perfis)",
      kits: "Uniformes 2D (Casa / Fora / Terceiro)",
      stadiums: "Estádios",
      cities: "Fotos de cidades",
      trophies: "Troféus de competições",
    },
  },

  guide: {
    title: "Guia de atualização e uso",
    intro: "O mesmo livreto de docs/UPDATE-BOOKLET.md, dentro do app. É mantido em sincronia com README.md e os dois changelogs.",
    version: "2.0.0-alpha.18",
    updated: "Atualizado em 18 de dezembro de 2026",
    sections: {
      updates: {
        title: "1. Novidades",
        items: [
          {
            title: "Pacotes de estádios e cidades de qualquer pasta ou unidade",
            body: "Uma pasta escolhida fora de graphics é usada onde está. O Companion configura o config.xml dela (o original fica como config.xml.hollyman-backup) e liga apenas as fotos correspondentes na pasta central, então o pacote nunca é copiado duas vezes. Na mesma unidade são hard links; em outra unidade o Windows não consegue criá-los e apenas as fotos correspondentes são copiadas.",
          },
          {
            title: "config.xml é a fonte dos caminhos",
            body: "Os config da raiz e aninhados em graphics são lidos. from= corresponde sem diferenciar maiúsculas, com ou sem extensão e com \\ ou /. to= entende pictures/team|club|stadium/<id>/... ; megapacks e configs personalizados são associados pelo id do FM27 sem renomear imagens.",
          },
          {
            title: "Um pacote continua simples",
            body: "Com apenas um pacote de estádios ou cidades em graphics e nenhuma pasta externa, o config.xml dele é o dono e nenhuma pasta de links é criada. Um segundo pacote ou uma pasta externa trazem de volta a pasta de links unificada.",
          },
          {
            title: "Sem mais conflitos de nomes",
            body: "As imagens dos links chamam-se hmstad_<id> / hmcity_<id>, por isso já não partilham a mesma raiz entre si nem com pacotes de logos ou caras. O FM27 indexa gráficos pela raiz e descarta os que colidem; isso podia deixar um cartão a desenhar o equipamento padrão.",
          },
          {
            title: "Imagens dos cartões",
            body: "Os cartões de estádio e cidade da Visão geral do clube, a FEA TV e o ecrã de calendário/jogos mostram as fotos reais. Verificado na visão geral do Fenerbahçe.",
          },
          {
            title: "Avisos de skins e atualizações",
            body: "Um novo skin de clube é anunciado uma vez no seu idioma, e uma nova versão do Companion abre um popup dispensável no Início. Fechá-lo não o traz de volta para a mesma versão; a versão seguinte anuncia-se de novo.",
          },
          {
            title: "Fundos de Braga e Vitória revertidos",
            body: "Os dois fundos de clube voltam às versões alpha.11 já publicadas depois de o Football Manager deixar de responder no ecrã de arranque. O aviso e o popup de atualização do Companion mantêm-se.",
          },
          {
            title: "Canais de estádio e cidade compatíveis com ASF",
            body: "Os configs de estádio que mapeiam continent/<clube> e os de cidade que mapeiam nation/<clube> passam agora para os canais hmstadium / hmcity da Hollyman. A vista alternativa de estádio (person/<clube>) também usa hmstadium, por isso os pacotes de caras nunca são tocados. Os registos originais são mantidos e copiados.",
          },
          {
            title: "Slots de gráficos manuais",
            body: "Os cartões de estádio e cidade agora só aceitam um config.xml. Escolhe o config do teu pacote, verifica mapped / unresolved / pacotes em conflito e depois no FM27: Limpar cache e Recarregar skin. As cópias antigas do Companion, os arquivos de links e as pastas de links sem uso são limpos automaticamente, e a desinstalação pode restaurar os teus configs de gráficos.",
          },
        ],
      },
      updating: {
        title: "2. Como atualizar de uma versão anterior",
        steps: [
          "Grave o jogo e feche o FM27 e o Hollyman Skin Companion.",
          "Descarregue o Companion 2.0.0-alpha.18 (instalador ou portátil) e o pacote de skin atual.",
          "Instale o novo Companion por cima do antigo; guarde o EXE antigo como .bak se quiser voltar.",
          "Abra o Companion e clique em Instalar se o skin for mais antigo que o app.",
          "Execute Extras → Auto-Scan & Configure All e aguarde o fim.",
          "Abra o FM27: Preferências → Redefinir → Limpar cache.",
          "Preferências → Interface → Recarregar skin (também em Detalhado → Áudio e visual). Reinicie o FM uma vez se necessário.",
          "Verifique os cartões da Visão geral do clube, a FEA TV e o ecrã de calendário/jogos.",
        ],
        after: "Pode reativar a cache depois de os gráficos aparecerem. Repita os passos de cache e recarregamento sempre que adicionar gráficos.",
      },
      backups: {
        title: "3. Cópias de segurança e reversão",
        items: [
          {
            title: "config.xml.hollyman-backup",
            body: "Fica ao lado de cada config alterado pelo Companion e contém o texto original.",
          },
          {
            title: "Hollyman Stadium Links / Hollyman City Links",
            body: "Pastas centrais com config.xml, links team/, links.tsv (de que pacote veio cada foto) e hm-tv-fallback.jpg.",
          },
          {
            title: "Ficheiros .bak do Companion",
            body: "hollyman-companion.exe.bak-... em %LOCALAPPDATA%\\Hollyman Skin Companion.",
          },
          {
            title: "Cópias dos bundles do jogo",
            body: "Em backups\\<platform>, com nome SHA-256 e registadas em state.json.",
          },
        ],
        steps: [
          "Feche o FM27 e o Companion.",
          "Copie config.xml.hollyman-backup sobre config.xml nos pacotes de estádios e cidades.",
          "Para tornar uma pasta de links dona outra vez, restaure o config.xml.hollyman-backup dela.",
          "Para remover uma pasta externa, apague externalStadiumDirs / externalCityDirs de state.json.",
          "Copie o hollyman-companion.exe.bak-... desejado sobre hollyman-companion.exe.",
          "Abra o FM27 e repita Limpar cache → Recarregar skin.",
        ],
      },
    },
    future: {
      title: "Para versões futuras",
      body: "Cada versão atualiza estas três secções nos 7 idiomas juntamente com docs/UPDATE-BOOKLET.md, README.md e os dois changelogs. A ordem das secções nunca muda.",
    },
  },

  settings: {
    title: "Configurações",
    fontTitle: "Fonte",
    fontAlphabet: "Alfabeto",
    fontAuto: "Automático",
    fontLatin: "Latino",
    fontGreek: "Grego",
    fontCyrillic: "Cirílico",
    fontIntro: "Muda a fonte dos cartões e painéis do Hollyman. O texto do jogo não muda.",
    fontDefault: "Fonte do jogo",
    fontApply: "Aplicar",
    fontActive: (name: string) => `Ativa: ${name}`,
    fontDefaultHint: "A usar a fonte do jogo.",
    folders: "Pastas",
    gameFolder: "Pasta do jogo",
    gameDetail: (store: string, version: string | null) => (version ? `${store}, versão ${version}` : store),
    openGameFolder: "Abrir a pasta do jogo",
    userFolder: "Pasta de dados do usuário",
    userDetail: "A Hollyman Skin fica na pasta skins dela",
    openUserFolder: "Abrir a pasta de dados do usuário",
    backups: "Backups",
    originalBundles: "Bundles originais",
    backupSize: (files: number, size: string) => `${n(files)} ${files === 1 ? "arquivo" : "arquivos"}, ${size}`,
    nothingBackedUp: "Nenhum backup ainda",
    openBackupFolder: "Abrir a pasta de backup",
    restoreTitle: "Restaurar os bundles originais",
    restoreBody:
      "Devolve os bundles do próprio jogo e mantém a pasta da skin. Um arquivo que o jogo já substituiu não é alterado.",
    restore: "Restaurar",
    verifyTitle: "Verificar os arquivos do jogo com a Steam",
    verifyBody:
      "A Steam substitui qualquer arquivo do jogo ausente ou alterado, incluindo os bundles da Hollyman Skin. Use quando o jogo não carregar ou quando arquivos aparecerem como alterados.",
    verify: "Verificar",
    uninstallTitle: "Desinstalar a Hollyman Skin",
    uninstallBody:
      "Restaura os bundles originais e remove os arquivos da skin que este aplicativo instalou. Nada mais é removido.",
    uninstall: "Desinstalar",
    closeGame: "Feche o Football Manager 27 para restaurar ou desinstalar.",
    app: "Aplicativo",
    appTitle: (version: string) => `Hollyman Skin Companion ${version}`,
    appAvailable: (version: string) => `A versão ${version} está disponível.`,
    appChecks:
      "O aplicativo procura uma nova versão sempre que é aberto. Nada é instalado sem você apertar um botão.",
    latestVersion: "Você tem a versão mais recente.",
    checkFailed: "Não foi possível procurar uma atualização do aplicativo. Verifique sua conexão e tente de novo.",
    checking: "Verificando",
    checkForUpdates: "Procurar atualizações",
    language: "Idioma",
    languageBody: "O idioma em que o aplicativo é exibido. As notas de versão e o log ficam em inglês.",
    logs: "Logs",
    logsBody:
      "Um registro em texto simples do que o aplicativo fez. Anexe-o quando relatar um problema. Ele contém caminhos de arquivos e nada mais sobre você.",
    openLogFolder: "Abrir a pasta de logs",
    privacy:
      "O Hollyman Skin Companion só se conecta ao GitHub, para ler a lista de versões e baixar arquivos. Ele não envia dados sobre você. Fontes: Big Shoulders e Geist, sob a SIL Open Font License.",
  },

  pickers: {
    gameFolder: "Escolha a pasta do Football Manager 27",
    userFolder: "Escolha a pasta de dados do usuário do Football Manager 27",
    trophyPack: "Escolha um pacote de troféus",
    trophyFolder: "Escolha uma pasta de troféus",
  },

  updatePrompt: {
    title: (version: string) => `Atualizar para ${version}?`,
    intro: "O que há de novo:",
    noNotes: "Esta versão não trouxe notas de atualização.",
    confirm: "Baixar e instalar",
  },

  /** Padrão permanente de avisos: novos skins são anunciados uma vez no idioma ativo. */
  notifications: {
    skinsTitle: "Novos skins adicionados",
    skinsBody: (names: string) => `Novos skins de club prontos para usar: ${names}.`,
    skinsAction: "Abrir temas",
  },
  updatePopup: {
    title: (version: string) => `Hollyman Skin Companion ${version} está disponível`,
    body: "Uma nova versão está disponível. As notas da versão são mostradas antes de qualquer download.",
    later: "Mais tarde",
    updateNow: "Atualizar agora",
  },
  dialogs: {
    installed: {
      title: (version: string) => `A Hollyman Skin ${version} está instalada`,
      replaced: (count: number) => `${n(count)} ${count === 1 ? "bundle substituído" : "bundles substituídos"}`,
      noneReplaced: "Nenhum bundle precisou ser substituído",
      skinUpdated: ", e a pasta da skin está atualizada.",
      end: ".",
      next: "Abra o Football Manager 27, vá em Preferências e escolha a Hollyman Skin como sua skin.",
      devCopy: "A pasta da skin é uma cópia de trabalho do git, então não foi alterada.",
    },
    restored: {
      titleUninstalled: "A Hollyman Skin foi removida",
      titleRestored: "Bundles originais restaurados",
      restored: (count: number) =>
        `${n(count)} ${count === 1 ? "bundle restaurado" : "bundles restaurados"} do backup.`,
      noneRestored: "Nenhum bundle precisou ser restaurado.",
      skinFilesRemoved: (count: number) =>
        `${n(count)} ${count === 1 ? "arquivo da skin removido" : "arquivos da skin removidos"}.`,
      leftAlone: (count: number) =>
        count === 1
          ? "1 arquivo já tinha sido substituído pelo jogo, então não foi alterado."
          : `${n(count)} arquivos já tinham sido substituídos pelo jogo, então não foram alterados.`,
      missingBackup:
        "Não há backup dos arquivos abaixo. Para restaurá-los, clique com o botão direito em Football Manager 27 na Steam e escolha Propriedades, Arquivos instalados, Verificar integridade dos arquivos do jogo.",
      skinLeftAlone: "A pasta da skin não foi instalada por este aplicativo, então ficou onde está.",
      switchSkin: "Se a Hollyman Skin ainda estiver selecionada no jogo, volte para a skin padrão em Preferências.",
    },
    appUpdateFailed: (reason: string) =>
      `A atualização do aplicativo não foi instalada (${reason}). Tente de novo ou baixe a versão mais recente no GitHub.`,
    installAnyway: {
      title: "Instalar mesmo assim?",
      body: (version: string) =>
        `Estes arquivos do jogo não correspondem a nenhuma build do jogo para a qual a Hollyman Skin ${version} foi feita. Provavelmente o jogo foi atualizado, ou outro mod os alterou.`,
      risk: "Substituí-los por bundles feitos para outra build do jogo pode impedir que o jogo carregue. Antes, é feito um backup de cada arquivo, e Restaurar os bundles originais em Configurações os devolve.",
      safer: "É mais seguro esperar a próxima versão da Hollyman Skin.",
      confirm: "Instalar mesmo assim",
    },
    restore: {
      title: "Restaurar os bundles originais?",
      body: "Os bundles do próprio jogo são copiados de volta do backup. A pasta da skin continua, mas a Hollyman Skin não vai ficar certa sem os bundles dela. Você pode instalar de novo a qualquer momento.",
      confirm: "Restaurar",
    },
    uninstall: {
      restoreGraphics: "Restaurar também as definições de gráficos",
      preserveHmChannels: "Manter os canais de estádio/cidade da Hollyman",
      title: "Desinstalar a Hollyman Skin?",
      body: "Os bundles originais são restaurados e os arquivos da skin que este aplicativo instalou são removidos. Seus jogos salvos e outras skins não são alterados.",
      switchFirst: "Se a Hollyman Skin estiver selecionada, volte antes para a skin padrão nas Preferências do jogo.",
      confirm: "Desinstalar",
    },
    verifying: {
      title: "A Steam está verificando os arquivos do jogo",
      body: "A Steam mostra o próprio progresso e baixa tudo o que estiver ausente ou alterado. Isso pode levar alguns minutos.",
      next: "Quando a Steam terminar, volte aqui e escolha Verificar de novo em Início.",
    },
    steamFailed: "Não foi possível acionar a Steam",
    verify: {
      title: "Verificar os arquivos do jogo com a Steam?",
      body: "A Steam confere cada arquivo do Football Manager 27 e baixa cópias novas dos que estiverem ausentes ou alterados.",
      withSkin:
        "Isso inclui os bundles da Hollyman Skin, que a Steam troca de volta pelos originais do jogo. Depois, instale a Hollyman Skin de novo aqui.",
      withoutSkin: "As alterações que outros mods fizeram nos arquivos do próprio jogo também são desfeitas.",
      untouched: "Seus jogos salvos, a pasta skins e os backups não são alterados.",
      confirm: "Verificar com a Steam",
    },
    badFolder: "Essa pasta não vai funcionar",
    badFile: "Esse arquivo não vai funcionar",
    openFailed: "Não foi possível abrir a pasta",
    trophiesFailed: "Os troféus não foram configurados",
    undoFailed: "A configuração dos troféus não foi desfeita",
    trophiesDone: {
      title: (count: number) => `${n(count)} ${count === 1 ? "troféu configurado" : "troféus configurados"}`,
      renamed: (count: number) =>
        count === 1
          ? `${n(count)} imagem renomeada para <id>_trophy.png, e o config.xml a associa para a Hollyman Skin.`
          : `${n(count)} imagens renomeadas para <id>_trophy.png, e o config.xml as associa para a Hollyman Skin.`,
      alreadyNamed: "As imagens já tinham os nomes certos. O config.xml as associa para a Hollyman Skin.",
      unmatched: (count: number) =>
        count === 1
          ? "1 imagem não pôde ser associada a uma competição, então não foi alterada."
          : `${n(count)} imagens não puderam ser associadas a uma competição, então não foram alteradas.`,
      reload: "Se o Football Manager 27 estiver aberto, use Recarregar skin ou reinicie o jogo para vê-los.",
    },
    installPack: {
      title: "Instalar este pacote de troféus?",
      found: (count: number) =>
        `${n(count)} ${count === 1 ? "troféu encontrado" : "troféus encontrados"}. As imagens são copiadas para graphics/trophy na sua pasta de dados do usuário, renomeadas para <id>_trophy.png e associadas no config.xml para a Hollyman Skin.`,
      body: "As imagens são copiadas para graphics/trophy na sua pasta de dados do usuário, renomeadas para <id>_trophy.png e associadas no config.xml para a Hollyman Skin.",
      kept: "As imagens que já estão lá são mantidas, a menos que o pacote tenha uma mais nova para a mesma competição.",
      confirm: "Instalar",
    },
    setUp: {
      title: "Configurar esta pasta?",
      found: (count: number) => `${n(count)} ${count === 1 ? "troféu encontrado" : "troféus encontrados"}.`,
      rename: (count: number) =>
        count === 1
          ? "1 imagem é renomeada para <id>_trophy.png no mesmo lugar, e o config.xml é reescrito com as associações para a Hollyman Skin."
          : `${n(count)} imagens são renomeadas para <id>_trophy.png no mesmo lugar, e o config.xml é reescrito com as associações para a Hollyman Skin.`,
      rewrite: "O config.xml é reescrito com as associações para a Hollyman Skin.",
      undoable: "O config.xml original fica ao lado do novo, e Desfazer deixa a pasta como estava.",
      badNameBody:
        "O Football Manager 27 não mostra troféus de uma pasta com esse nome. Renomeie-a para trophy primeiro e escolha-a de novo.",
      confirm: "Configurar",
    },
    undo: {
      title: "Desfazer a configuração dos troféus?",
      body: "As imagens voltam aos nomes originais e o config.xml original é restaurado. Nenhuma imagem é removida. A Hollyman Skin mostra o troféu incluído até a pasta ser configurada de novo.",
      confirm: "Desfazer",
      doneTitle: "A pasta de troféus voltou a ser como era",
      renamed: (count: number) =>
        `${n(count)} ${count === 1 ? "imagem voltou ao nome original" : "imagens voltaram ao nome original"}`,
      configRestored: ", e o config.xml original foi restaurado.",
      end: ".",
    },
    noTrophies: {
      title: "Nenhum troféu foi encontrado aí",
      body: "Um pacote de troféus tem imagens PNG com o ID da competição como nome, como 11.png, ou um config.xml que as associa às competições.",
    },
    alreadySetUp: {
      title: "Essa pasta já está configurada",
      body: (count: number) =>
        count === 1
          ? `${n(count)} troféu já tem o nome certo e está associado para a Hollyman Skin. Não há nada a fazer.`
          : `${n(count)} troféus já têm o nome certo e estão associados para a Hollyman Skin. Não há nada a fazer.`,
      badNameBody:
        "O Football Manager 27 não mostra troféus de uma pasta com esse nome. Feche o jogo e renomeie-a para trophy.",
    },
  },

  engine: {
    network: (reason: string) =>
      `Não foi possível acessar o servidor de versões (${reason}). Verifique sua conexão e tente de novo.`,
    signature: (reason: string) =>
      `O manifesto da versão falhou na verificação de assinatura (${reason}). Nada foi alterado. Tente de novo mais tarde.`,
    manifest: (reason: string) =>
      `O manifesto da versão não é válido (${reason}). Nada foi alterado. Tente de novo mais tarde.`,
    hashMismatch: (name: string) =>
      `${name} não correspondeu ao checksum esperado. Nada foi alterado. Tente de novo.`,
    gameRunning: "O Football Manager 27 está aberto. Feche o jogo e tente de novo.",
    notWritable: (path: string, hint: string) => `O Hollyman Skin Companion não consegue gravar em ${path}. ${hint}`,
    hintGamePass:
      "O Game Pass mantém esta pasta bloqueada, então o Hollyman Skin Companion não consegue alterá-la. Use os passos manuais do README.",
    hintAdmin: "Reinicie o Hollyman Skin Companion como administrador e tente de novo.",
    hintMac:
      "Abra Ajustes do Sistema > Privacidade e Segurança > Gerenciamento de Apps, permita o Hollyman Skin Companion e tente de novo.",
    hintFolder: "Confira se a pasta existe e não é somente leitura, ou escolha outra pasta em Configurações.",
    blocked: (count: number) =>
      count === 1
        ? "1 arquivo do jogo não corresponde a nenhuma build do jogo compatível. O jogo foi atualizado, ou outro mod o alterou."
        : `${n(count)} arquivos do jogo não correspondem a nenhuma build do jogo compatível. O jogo foi atualizado, ou outro mod os alterou.`,
    missingGameFiles: (count: number) =>
      count === 1
        ? "Falta 1 arquivo do jogo. Na Steam, use Verificar integridade dos arquivos do jogo e tente de novo."
        : `Faltam ${n(count)} arquivos do jogo. Na Steam, use Verificar integridade dos arquivos do jogo e tente de novo.`,
    cancelled: "Cancelado. Nada foi alterado.",
    noGame: "O Football Manager 27 não foi encontrado. Escolha a pasta do jogo em Configurações.",
    noUserDir: "A pasta de dados do usuário do Football Manager 27 não foi encontrada. Escolha-a em Configurações.",
    appTooOld: (required: string, running: string) =>
      `Esta versão precisa do Hollyman Skin Companion ${required} ou mais recente. Você tem a ${running}. Atualize o aplicativo primeiro.`,
    gameTooOld: (game: string, required: string) =>
      `O Football Manager 27 está na ${game}, e esta versão precisa da ${required} ou mais recente. Nada foi alterado. Atualize o jogo e tente de novo.`,
    platformNotReleased: (platform: string) => `Esta versão ainda não tem bundles para ${platform}.`,
    noRelease: "Nenhuma informação de versão foi carregada ainda. Verifique sua conexão e tente de novo.",
  },
  themes: {
    title: "Temas e Variantes de Clube",
    subtitle: "Alterne paletas de cores e edições de clube do Hollyman Skin instantaneamente no Windows e macOS.",
    openThemes: "Temas e Variantes",
    filterLabel: "Categorias de temas",
    searchPlaceholder: "Buscar clube ou tema...",
    filters: { all: "Todos", signature: "Assinatura", club: "Ligas do mundo", special: "Especial" },
    leagueLabel: "Pastas de ligas",
    backToLeagues: "Todas as ligas",
    selectLeagueHint: "Selecione uma pasta de liga para abrir os temas dos clubes.",
    clubCount: (count: number) => `${count} ${count === 1 ? "clube" : "clubes"}`,
    leagues: {
      bundesliga: "Bundesliga",
      "premier-league": "Premier League",
      "serie-a": "Serie A",
      "la-liga": "La Liga",
      "super-lig": "Süper Lig",
      brasileirao: "Brasileirão Série A",
      "primeira-liga": "Liga Portugal",
    },
    active: "Ativo",
    apply: "Aplicar",
    applied: "Ativo",
    applying: "Aplicando...",
    notInstalledTitle: "Hollyman Skin ainda não está instalado",
    notInstalledBody: "Instale o Hollyman Skin primeiro para aplicar sua variante de cor ou clube no FM27.",
    installFirst: "Instalar Hollyman Skin",
    reloadHint: "Após trocar o tema, recarregue a skin nas Preferências do FM27 ou reinicie o jogo.",
  },
  fixtureArt: {
    title: "Arte de Partidas (25 Ligas)",
    intro: "Estilos para 25 ligas e copas incluindo Brasileirão, Süper Lig, Premier League, LaLiga, Serie A e Libertadores.",
    enabled: "Ativado",
    disabled: "Desativado",
    enable: "Ativar",
    disable: "Desativar",
    openFolder: "Abrir pasta de competições",
    customHint: "Opcional: adicione banners JPG/PNG com o ID da competição (ex. 130286.jpg) em assets/competitions.",
  },
  quickAdvance: {
    title: "Barra de Avanço Rápido",
    intro: "Barra opcional à esquerda na sub-navegação superior: avance 7 dias, 30 dias ou direto para a próxima partida (para automaticamente no dia do jogo).",
    enabled: "Ativo",
    disabled: "Desativado",
    enable: "Ativar Avanço Rápido",
    disable: "Desativar e Restaurar",
    working: "Aplicando...",
    buttonsLabel: "Botões visíveis (escolha livremente)",
    btn7d: "7 dias",
    btn30d: "30 dias",
    btnMatch: "Voltar na próxima partida",
    safetyNote: "Um backup automático é criado antes de ativar. Ao desativar ou desinstalar, o arquivo original do FM27 é restaurado. Feche o FM27 antes de alternar.",
    closeGameHint: "Feche o Football Manager 27 antes de ativar ou desativar.",
  },
};

export default pt;
