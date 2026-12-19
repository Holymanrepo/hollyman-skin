// Names, versions and paths take no Turkish suffixes here. Each sentence puts
// a noun or postposition after them, such as "${version} sürümü" or
// "${launcher} üzerinden", so the value stays as it is.
import type { Strings } from "./en";

const n = (value: number) => value.toLocaleString("tr");

const tr: Strings = {
  nav: {
    sections: "Bölümler",
    home: "Ana sayfa",
    themes: "Temalar",
    changelog: "Değişiklikler",
    extras: "Ekstralar",
    guide: "Rehber",
    settings: "Ayarlar",
    minimise: "Simge durumuna küçült",
    maximise: "Ekranı kapla",
    restore: "Önceki boyuta getir",
    close: "Kapat",
  },

  common: {
    cancel: "İptal",
    done: "Tamam",
    checkAgain: "Yeniden denetle",
    tryAgain: "Yeniden dene",
    change: "Değiştir",
    chooseFolder: "Klasör seç",
    notFound: "Bulunamadı",
    unknown: "Bilinmiyor",
    none: "Yok",
    dismiss: "Gizle",
    verifyGameFiles: "Oyun dosyalarını doğrula",
    updateTheApp: "Uygulamayı güncelle",
    openManualSteps: "Elle kurulum adımlarını aç",
    or: (items: string[]) => items.join(" veya "),
  },

  stores: {
    steam: "Steam",
    epic: "Epic Games",
    gamePass: "Game Pass",
    manual: "Sizin seçtiğiniz",
  },

  tasks: {
    install: "Hollyman Skin kuruluyor",
    restore: "Özgün bundle dosyaları geri yükleniyor",
    uninstall: "Hollyman Skin kaldırılıyor",
    appUpdate: "Hollyman Skin Companion güncelleniyor",
    trophies: "Kupalar ayarlanıyor",
    trophyUndo: "Kupa ayarı geri alınıyor",
  },

  progress: {
    gettingReady: "Hazırlanıyor",
    cancelling: "İptal ediliyor",
    details: "Ayrıntılar",
    hideDetails: "Ayrıntıları gizle",
    almostDone: "Neredeyse bitti. Uygulamayı açık tutun.",
    nothingLogged: "Henüz kayıt yok.",
    downloadingApp: "Uygulama indiriliyor",
    restarting: "Yeniden başlatılıyor",
    steps: {
      checking: "Oyun dosyaları denetleniyor",
      downloading: "İndiriliyor",
      backingUp: "Özgün bundle dosyaları yedekleniyor",
      staging: "Dosyalar hazırlanıyor",
      swapping: "Kuruluyor",
      finishing: "Tamamlanıyor",
      restoring: "Özgün bundle dosyaları geri yükleniyor",
      copying: "Kupa görselleri kopyalanıyor",
      configuring: "Kupalar ayarlanıyor",
    },
  },

  home: {
    checking: "Oyun dosyalarınız denetleniyor",
    yourLauncher: "oyun başlatıcınız",
    installAnyway: "Yine de kur",
    viewChangelog: "Değişiklik günlüğünü gör",
    failed: "Bu işe yaramadı",
    restartAsAdmin: "Yönetici olarak yeniden başlat",
    howToVerify: "Oyun dosyaları nasıl doğrulanır",

    installFromZip: "ZIP'ten kur",
    facts: {
      installed: "Kurulu",
      latest: "En yeni",
      gameVersion: "Oyun sürümü",
      game: "Oyun",
      gameFrom: (store: string) => `Oyun, ${store}`,
      latestOn: (version: string, date: string) => `${version}, ${date}`,
    },

    notInstalled: {
      status: "Kurulu değil",
      headline: (version: string) => `Hollyman Skin ${version} sürümünü kur`,
      body: (size: string) =>
        `İndirme boyutu: ${size}. Özgün oyun bundle dosyalarınız önce yedeklenir ve tek tıkla geri yüklenebilir.`,
      button: "Kur",
    },
    updateAvailable: {
      status: "Güncelleme var",
      headline: (version: string) => `Hollyman Skin ${version} sürümü hazır`,
      body: (size: string) => `İndirme boyutu: ${size}. Yalnızca değişen dosyalar değiştirilir.`,
      button: (version: string) => `${version} sürümüne güncelle`,
    },
    repair: {
      status: "Onarım gerekiyor",
      headline: "Bazı dosyalar değişmiş",
      body: (count: number, version: string, size: string) =>
        `${n(count)} öğe artık Hollyman Skin ${version} sürümüyle eşleşmiyor. Onarım ${size} indirir ve ${count === 1 ? "bu öğeyi" : "bu öğeleri"} düzeltir.`,
      button: "Onar",
    },
    upToDate: {
      status: "Güncel",
      headline: (version: string) => `Hollyman Skin ${version} sürümü kurulu`,
      body: "Football Manager 27 oyununu açın, Tercihler bölümüne gidin ve Hollyman Skin skinini seçin.",
      button: "Güncel",
    },
    missingFiles: {
      status: "Oyun dosyaları eksik",
      headline: "Bazı oyun dosyaları eksik",
      body: (count: number, fix: string) =>
        `${n(count)} bundle dosyası oyun klasöründe bulunamadı. ${fix}, sonra yeniden denetleyin.`,
      fixSteam: "Oyun dosyalarını Steam ile doğrulayın",
      fixLauncher: (launcher: string) => `Oyunu ${launcher} üzerinden doğrulayın veya onarın`,
    },
    filesChanged: {
      status: "Oyun dosyaları değişmiş",
      headline: "Bazı oyun dosyaları eşleşmiyor",
      body: (gameVersion: string, version: string, count: number, launcher: string) =>
        `Oyununuz ${gameVersion} sürümünde ve Hollyman Skin ${version} bu sürümü destekliyor, ama ${n(count)} bundle dosyası oyunun özgün dosyası değil. ${count === 1 ? "Bu dosyayı" : "Bu dosyaları"} başka bir mod değiştirmiş olabilir. Oyun dosyalarını ${launcher} üzerinden doğrulayın, sonra yeniden denetleyin.`,
    },
    waiting: {
      status: "Hollyman güncellemesi bekleniyor",
      headline: (gameVersion: string) => `Football Manager artık ${gameVersion} sürümünde`,
      body: (version: string, builds: string, gameVersion: string) =>
        `Hollyman Skin ${version} sürümü ${builds} için hazırlandı. Bundle dosyaları için ${gameVersion} sürümüne uygun yeni bir sürüm gerekiyor. Bu arada skin klasörü çalışmaya devam eder. Güncelleme yayımlandığında bu uygulama size sunar.`,
      headlineUnknown: "Oyun güncellendi",
      bodyUnknown:
        "Hollyman Skin bundle dosyaları için bu oyun sürümüne uygun yeni bir sürüm gerekiyor. Bu arada skin klasörü çalışmaya devam eder. Güncelleme yayımlandığında bu uygulama size sunar.",
    },
    gameTooOld: {
      status: "Oyun güncellemesi gerekiyor",
      headline: (builds: string) => `Football Manager oyununu ${builds} sürümüne güncelleyin`,
      body: (gameVersion: string, version: string, builds: string, launcher: string) =>
        `Oyununuz ${gameVersion} sürümünde. Hollyman Skin ${version} için ${builds} sürümü gerekir ve eski sürümlerde çalışmaz, bu yüzden henüz kurulamaz. Oyunu ${launcher} üzerinden güncelleyin, sonra yeniden denetleyin.`,
    },
    noManifest: {
      status: "Çevrimdışı",
      headline: "Sürüm bilgisi alınamıyor",
      body: "Bağlantınızı denetleyin ve yeniden deneyin.",
    },
    appUpdateRequired: {
      status: "Uygulama güncellemesi gerekiyor",
      headline: "Önce Hollyman Skin Companion uygulamasını güncelleyin",
      body: (version: string, minApp: string, running: string) =>
        `Hollyman Skin ${version} için Hollyman Skin Companion ${minApp} veya daha yeni bir sürüm gerekir. Sizdeki sürüm: ${running}.`,
      button: (version: string) => `Uygulamayı ${version} sürümüne güncelle`,
    },
    platformNotReleased: {
      status: "Henüz yok",
      headlineMac: "Henüz macOS bundle dosyası yok",
      headlineWin: "Henüz Windows bundle dosyası yok",
      body: (version: string) =>
        `Hollyman Skin ${version} sürümü bu platform için yayımlanmadı. Bir sonraki sürümden sonra yeniden denetleyin.`,
    },

    gameRunning: {
      title: "Football Manager 27 açık",
      body: "Kurmadan önce oyunu kapatın. Oyun açıkken dosyalar değiştirilemez.",
    },
    recovered: {
      title: "Önceki bir kurulum tamamlanmadı",
      body: "Özgün dosyalar geri konuldu, yani oyun eskisi gibi. Yeniden başlayabilirsiniz.",
    },
    gamePass: {
      title: "Bu bir Game Pass kurulumu gibi görünüyor",
      body: "Game Pass oyun klasörünü çoğu zaman kilitli tutar. Kurulum klasöre yazamazsa elle kurulum adımlarını kullanın.",
    },
    devCopy:
      "Skin klasörü bir git çalışma kopyası. Bu yüzden uygulama ona dokunmaz, yalnızca bundle dosyalarını yönetir.",
    stale: "Çevrimdışısınız. Bu, uygulamanın kaydettiği son sürüm bilgisi.",
    appUpdate: (version: string) => `Hollyman Skin Companion ${version} sürümü çıktı`,

    untested: {
      title: (gameVersion: string) => `Football Manager ${gameVersion} ile test edilmedi`,
      release: (version: string, builds: string) =>
        `Hollyman Skin ${version} sürümü Football Manager ${builds} için hazırlandı.`,
      installed:
        "Kurulu dosyalar hâlâ eşleşiyor, yani skin olduğu gibi çalışabilir. Ekranlar yanlış görünürse Ayarlar bölümünden özgün dosyaları geri yükleyin ve bir sonraki Hollyman sürümünü bekleyin.",
      notInstalled:
        "Değiştirdiği oyun dosyaları sizin sürümünüzde de aynı, yani kurulabilir, ama bu sürümde test edilmedi. Ekranlar yanlış görünürse Ayarlar bölümünde tek tıkla özgün dosyalar geri yüklenir.",
    },
  },

  firstRun: {
    title: "Oyununuzu bulun",
    several: "Birden fazla Football Manager 27 kurulumu bulundu. Hollyman Skin skinini kurmak istediğiniz kurulumu seçin.",
    notFound: "Football Manager 27 olağan konumlarda bulunamadı. Oyunun kurulu olduğu klasörü seçin.",
    oneMore: "Oyun bulundu. Bir klasör daha gerekiyor.",
    gameFolder: "Oyun klasörü",
    useThis: "Bunu kullan",
    pickMac: "Football Manager 27 uygulamasını veya onu içeren klasörü seçin.",
    pickWin: "fm.exe dosyasını içeren klasörü seçin. Steam içinde: Yönet, sonra Yerel dosyalara göz at.",
    userFolder: "Kullanıcı verileri klasörü",
    userHelp:
      "Kayıtlı oyunlarınızı, skinlerinizi ve grafiklerinizi tutan klasör budur. Oyunu henüz başlatmadıysanız klasörün oluşması için bir kez başlatın.",
  },

  changelog: {
    title: "Değişiklik günlüğü",
    openOnGitHub: "Sürümü GitHub üzerinde aç",
    emptyTitle: "Henüz sürüm notu yok",
    emptyBody: "Uygulama en yeni sürüm bilgisini yükleyince sürüm notları burada görünür.",
    installed: "Kurulu",
    latest: "En yeni",
  },

  extras: {
    title: "Ekstralar",
    slotsTitle: "Grafik slotları",
    slotsIntro: "Her klasörü kendin seç. Seçim yapmadan hiçbir tarama çalışmaz.",
    slots: {
      stadiumBg: { title: "Stadyum Arka Planları", body: "FEA TV ve kulüp genel bakışında kullanılan dış stadyum fotoğrafı." },
      stadiumIn: { title: "Stadyum İç Görünümü", body: "İç stadyum fotoğrafı; kulüp ve stadyum kimliğiyle eşlenir." },
      city: { title: "Şehir Görselleri", body: "Genel bakıştaki şehir kartı için kulüp şehir fotoğrafı." },
      trophy: { title: "Kupalar", body: "Yarışma görselleri içeren kupa paketi." },
    },
    slotReady: "Hazır",
    slotWarning: "Dikkat gerekiyor",
    slotEmpty: "Seçilmedi",
    slotNoPath: "Henüz klasör seçilmedi.",
    slotMapped: (count: number) => `${n(count)} eşlendi`,
    slotUnresolved: (count: number) => `${n(count)} çözülemedi`,
    slotConflicts: (count: number) => `çakışan paket: ${count}`,
    slotNativeBackgrounds: (count: number) => `${n(count)} yerel arka plan kaydı korundu`,
    slotChooseFolder: "Klasör seç",
    slotChooseConfig: "config.xml seç",
    slotChooseRecovery: "Kurtarma config'i seç",
    slotRecoveryReady: "Kurtarma config'i hazır - yalnızca Hollyman yedeği yoksa kullanılır.",
    slotClear: "Kaldır",
    slotFallbackWarning: "Ara bağlantılar dış klasörde tutulur. Oyun içi görseller için paket graphics içinde kalmalı.",
    slotDetails: "Ayrıntılar",
    slotCopyPath: "Yolu kopyala",
    slotCopied: "Kopyalandı",
    slotDuplicateConfig: "Bu config.xml zaten diğer stadyum slotunda seçili.",
    slotUnresolvedKept: (count: number) =>
      `${n(count)} görsel bir yarışmayla eşleştirilemedi. Dosyalar silinmedi; yalnızca raporlandı.`,
    slotReloadHint: "Değişiklikten sonra FM27'de Clear Cache → Reload Skin kullan.",
    cleanupTitle: "Eski sürüm kalıntıları",
    cleanupIntro: "Eski Companion yedeklerini, link arşivlerini ve kullanılmayan link klasörlerini temizler. Grafik paketlerin ve mevcut sürüm korunur.",
    cleanupButton: "Eski kalıntıları temizle",
    cleanupReport: (exe: number, archives: number, links: number, fields: number, entries: number, bytes: string, failed: number) =>
      `${exe} EXE yedeği, ${archives} link arşivi ve ${links} link klasörü kaldırıldı; ${fields} state alanı ve ${entries} slot kaydı temizlendi; ${bytes} boşaltıldı${failed ? `; ${failed} öğe başarısız` : ""}.`,
    trophies: "Kupalar",
    intro:
      "Bir kupa paketiniz varsa Hollyman Skin her turnuvanın kendi kupasını gösterir. Paket yoksa skinle gelen bir kupa gösterir.",
    noUserDirTitle: "Kullanıcı verileri klasörü henüz bilinmiyor",
    noUserDirBody:
      "Kupalar bu klasördeki graphics klasörüne gider. Önce Ayarlar bölümünden kullanıcı verileri klasörünü seçin.",
    yourPack: "Kupa paketiniz",
    openFolder: "Kupa klasörünü aç",
    undo: "Geri al",
    setUp: "Ayarla",
    noPack: "Henüz kupa paketi yok. Eklemek için aşağıdaki adımları izleyin.",
    badNameTitle: "Oyunda trophies adlı bir klasör çalışmaz",
    badNameBody:
      "Football Manager 27, bu adı taşıyan bir klasördeki kupaları göstermez. Oyunu kapatın, sonra klasörün adını trophy olarak değiştirin ya da paketi aşağıdan yeniden kurup eski klasörü kaldırın.",
    updatePack: "Paketi güncelle veya değiştir",
    addPack: "Paket ekle",
    downloadPack: "Trophies Megapack paketini sortitoutsi sitesinden indir",
    recommended: "Önerilen",
    otherPacks:
      "Görselleri turnuva kimliğiyle adlandırılmış veya bir config.xml içinde eşlenmiş başka paketler de çalışır.",
    getPack: "Paketi indir",
    installZip: "ZIP dosyasını kur",
    installZipBody: "Paketin görselleri graphics/trophy klasörüne kopyalanır, Hollyman Skin için yeniden adlandırılır ve eşlenir.",
    chooseZip: "ZIP seç",
    ownFolder: "Paketi kendiniz mi çıkardınız, yoksa graphics içinde zaten bir kupa klasörünüz mü var?",
    useFolder: "Klasör kullan",
    states: {
      ready: "Hazır",
      needsSetup: "Ayar gerekiyor",
      empty: "Boş",
      missing: "Kurulu değil",
    },
    noImages: "Kupa görseli bulunamadı",
    trophyCount: (count: number) => `${n(count)} kupa`,
    unmatched: (count: number) => `${n(count)} eşleşmeyen`,
    stadiumsTitle: "FEA TV Stadyum Görselleri",
    stadiumsIntro:
      "Portal ve Takvim ekranlarındaki FEA TV içinde her maçın oynandığı gerçek stadyumu gösterir. FM27 kulüp-stadyum eşleştirme tablosu ile graphics/Stadium/config.xml dosyasını otomatik düzenler.",
    stadiumsYourPack: "Stadyum paketiniz",
    stadiumsNoPack:
      "graphics/Stadium klasöründe henüz stadyum paketi bulunamadı. Aşağıdan stadyum paketini indirip graphics/Stadium içine çıkarın veya mevcut bir klasör seçin.",
    stadiumsDownloadTitle: "sortitoutsi Backgrounds Megapack paketini indir",
    stadiumsDownloadBody:
      "sortitoutsi Backgrounds Megapack (kulüp ID) ve stadyum ID paketleri (stadium_<ID>.jpg) ile otomatik çalışır — görsel dosyalarınızın adı değiştirilmez.",
    stadiumsOwnFolder: "Stadyum paketiniz graphics içinde başka bir klasörde mi?",
    stadiumsOpenFolder: "Stadyum klasörünü aç",
    stadiumsStats: (clubs: number, images: number) => `${n(clubs)} kulüp eşleşti · ${n(images)} görsel`,
    stadiumsDoneTitle: (clubs: number) => `${n(clubs)} kulüp stadyumu ayarlandı`,
    stadiumsDoneBody: "FEA TV için config.xml otomatik olarak güncellendi. Gerçek stadyumları görmek için FM27'yi yeniden başlatın.",
    stadiumsUndoTitle: "Stadyum config dosyası geri alındı",
    stadiumsUndoBody: "Özgün config.xml dosyası geri yüklendi.",
    stadiumsPicker: "Bir stadyum görselleri klasörü seçin",
    startupTitle: "Açılış hızlandırma",
    startupIntro:
      "Açılış videosu beklemesini ve foto-duyarlılık uyarısı gecikmesini atlar. Orijinal oyun dosyası yedeklenir, tek tıkla geri yüklenebilir.",
    startupEnable: "Etkinleştir",
    startupRestore: "Geri al",
    startupOn: "Açık",
    startupOff: "Kapalı",
    gfxHubTitle: "Hepsi Bir Arada Grafik Yöneticisi",
    gfxHubIntro:
      "FM27 graphics klasörünüzdeki Yüz, 2D Forma, Stadyum, Şehir ve Kupa paketlerini otomatik tarar, her kulübe göre config.xml ayarlar ve eksik paketleri sortitoutsi.net üzerinden indirip ZIP olarak kurmanızı sağlar.",
    gfxHubAutoSetup: "Tümünü Otomatik Tara ve Ayarla",
    gfxHubShowDetails: "Detayları göster",
    gfxHubHideDetails: "Gizle",
    gfxHubSources: (n: number) => `${n} kaynak klasör`,
    gfxHubConflicts: (n: number) => `${n} çakışan paket`,
    gfxHubUnresolved: (n: number) => `${n} çözülemeyen görsel`,
    gfxHubCentralOwner: "Merkezî sahip",
    gfxHubMappedItems: (n: number) => `${n} eşleşme`,
    gfxHubMoreSources: (n: number) => `+${n} klasör daha - tam liste için Tanıyı kopyala`,
    layoutTitle: "Klasör düzeni ve destek",
    layoutIntro: "Grafik klasörlerinin nerede durduğunu denetler ve oyunda bir şey görünmediğinde tam tanı raporu kopyalar.",
    layoutFix: "Düzeni düzelt",
    copyFullDiagnostics: "Tam tanıyı kopyala",
    helpTitle: "Sık karşılaşılan sorunlar",
    helpDisk: "os error 112 / \"yer yok\": grafik klasörünün bulunduğu sürücüde yer açın, sonra yeniden Otomatik Tara.",
    helpReload: "Oyunda fotoğraflar yok: FM'yi kapatın, Otomatik Tara ve Ayarla'yı çalıştırın, sonra FM Tercihler > Arayüz bölümünde skini yeniden yükleyin.",
    helpConflicts: "Birden çok paket: yuvayı yalnız sahip sağlar; diğerleri detaylarda çakışma olarak listelenir.",
    helpExternal:
      "graphics dışından seçilen stadyum ve şehir klasörleri yerinde kullanılır: yolları config.xml belirler ve yalnızca eşleşen fotoğraflar merkezi klasöre bağlanır, böylece bir paket asla iki kez kopyalanmaz.",
    gfxHubSourceStates: {
      ready: "Hazır",
      superseded: "Sahip tarafından devralındı",
      needsSetup: "Kurulum gerekli",
      missing: "Yok",
      empty: "Boş",
      external: "Harici klasör (yerinde kullanılır)",
    },
    layoutIssues: {
      graphicsFolder: "Grafik klasörü bulundu",
      nestedGraphics: "graphics içinde iç içe graphics klasörü var",
      stadiumLinks: "Stadyum link klasörü düz",
      cityLinks: "Şehir link klasörü düz",
      stadiumLinksConfig: "Stadyum link config'i okunabilir",
      cityLinksConfig: "Şehir link config'i okunabilir",
    },
    gfxHubCopyDiagnostics: "Tanıyı kopyala",
    gfxHubDiagnosticsCopied: "Kopyalandı",
    gfxHubAutoDoneTitle: "Grafik taraması tamamlandı",
    gfxHubAutoDoneBody: (count: number) =>
      count > 0
        ? `${n(count)} paket otomatik olarak ayarlandı. Güncel grafikleri görmek için FM27'yi yeniden başlatın.`
        : "Algılanan tüm grafik paketleri zaten ayarlı ve kullanıma hazır.",
    gfxHubInstallDoneTitle: "Grafik paketi kuruldu",
    gfxHubInstallDoneBody: (files: number) => `${n(files)} dosya çıkarıldı ve config.xml güncellendi.`,
    gfxHubItems: (items: number, folders: number) => `${n(items)} eşleşme · ${n(folders)} klasör`,
    gfxHubCategories: {
      faces: "Oyuncu Yüzleri (Taktik ve Profiller)",
      kits: "2D Maç Formaları (Ev / Deplasman / 3. Forma)",
      stadiums: "Stadyum Görselleri",
      cities: "Şehir Fotoğrafları",
      trophies: "Turnuva Kupaları",
    },
  },

  guide: {
    title: "Güncelleme ve Kullanım Kitapçığı",
    intro: "docs/UPDATE-BOOKLET.md ile aynı kitapçık, uygulama içinde. README.md ve iki changelog ile senkron tutulur.",
    version: "2.0.0-alpha.18",
    updated: "18 Aralık 2026 tarihinde güncellendi",
    sections: {
      updates: {
        title: "1. Yeni Güncellemeler",
        items: [
          {
            title: "Her klasörden veya diskten stadyum ve şehir paketleri",
            body: "graphics dışından seçilen klasör olduğu yerde kullanılır. Companion paketin config.xml'ini yapılandırır (orijinal config.xml.hollyman-backup olarak kalır) ve yalnızca eşleşen fotoğrafları merkezi klasöre bağlar; paket asla iki kez kopyalanmaz. Aynı sürücüde bunlar hard link'tir; başka sürücüde Windows hard link kuramaz ve yalnızca eşleşen fotoğraflar kopyalanır.",
          },
          {
            title: "config.xml yolların kaynağıdır",
            body: "graphics altındaki kök ve alt config'ler okunur. from= büyük/küçük harf, uzantılı/uzantısız ve \\ veya / farkı gözetmeden eşleşir. to= pictures/team|club|stadium/<id>/... biçimini anlar; megapaklar ve özel config'ler görsel adı değiştirilmeden FM27 kimliğiyle eşlenir.",
          },
          {
            title: "Tek paket sade kalır",
            body: "graphics içinde tek stadyum veya şehir paketi varsa ve dış klasör yoksa, paketin kendi config.xml'i sahip olur ve link klasörü oluşturulmaz. İkinci paket veya dış klasör eklenince birleşik link klasörü geri gelir.",
          },
          {
            title: "Dosya adı çakışması yok",
            body: "Link görselleri hmstad_<id> / hmcity_<id> adlarını kullanır; böylece birbirleriyle ve logo/yüz paketleriyle aynı kökü paylaşmazlar. FM27 grafikleri dosya köküne göre indeksler ve çakışanları düşürür; bu da kartın varsayılan formayı çizmesine yol açabiliyordu.",
          },
          {
            title: "Kart görselleri",
            body: "Kulüp Genel Bakış stadyum ve şehir kartları, FEA TV ve takvim/fikstür ekranı gerçek fotoğrafları gösterir. Fenerbahçe genel bakışında doğrulandı.",
          },
          {
            title: "Yeni skin ve güncelleme bildirimleri",
            body: "Yeni bir kulüp skini dilinizde bir kez bildirilir; yeni Companion sürümü ana ekranda kapatılabilir tek bir pop-up açar. Kapatınca aynı sürüm için tekrar açılmaz; sonraki sürüm yeniden bildirir.",
          },
          {
            title: "Braga ve Vitória duvar kâğıtları geri alındı",
            body: "Football Manager açılış ekranında yanıt vermeyi durdurduğu için iki kulüp duvar kâğıdı alpha.11'deki bilinen-iyi hâline döndürüldü. Companion bildirim ve güncelleme pop-up'ı değişmedi.",
          },
          {
            title: "ASF uyumlu stadyum ve şehir kanalları",
            body: "continent/<kulüp> eşleyen stadyum ve nation/<kulüp> eşleyen şehir config'leri artık Hollyman'ın hmstadium / hmcity kanallarına çevrilir. Alternatif stadyum görünümü (person/<kulüp>) de hmstadium kullanır; yüz paketlerine dokunulmaz. Orijinal kayıtlar korunur ve yedeklenir.",
          },
          {
            title: "Manuel grafik slotları",
            body: "Stadyum ve şehir kartları artık yalnızca config.xml kabul eder. Paketinizin config'ini seçin, eşlenen / çözülemeyen / çakışan paketleri kontrol edin, sonra FM27'de Önbelleği temizle ve Skini yeniden yükle yapın. Eski Companion yedekleri, link arşivleri ve kullanılmayan link klasörleri otomatik temizlenir; uninstall grafik config'lerinizi geri yükleyebilir.",
          },
        ],
      },
      updating: {
        title: "2. Daha Önce Yükleyenler Nasıl Güncellemeli?",
        steps: [
          "Oyununuzu kaydedin, FM27 ve Hollyman Skin Companion'ı kapatın.",
          "2.0.0-alpha.18 Companion kurulumunu (setup veya portable) ve güncel skin paketini indirin.",
          "Yeni Companion'ı eskisinin üzerine kurun; geri dönmek isterseniz eski EXE'yi .bak olarak saklayın.",
          "Companion'ı açın; skin uygulamadan eskiyse Kur (Install) düğmesine basın.",
          "Extras → Auto-Scan & Configure All çalıştırın ve bitmesini bekleyin.",
          "FM27'yi açın: Tercihler → Sıfırla → Önbelleği temizle.",
          "Tercihler → Arayüz → Skini yeniden yükle (Ayrıntılı → Ses ve Görseller altında da var). Gerekirse FM'yi bir kez yeniden başlatın.",
          "Kulüp Genel Bakış kartlarını, FEA TV'yi ve takvim/fikstür ekranını kontrol edin.",
        ],
        after: "Görseller göründükten sonra önbellek yeniden açılabilir. Yeni grafik ekledikçe önbellek temizleme ve yeniden yükleme adımlarını tekrarlayın.",
      },
      backups: {
        title: "3. Yedekler ve Geri Alma",
        items: [
          {
            title: "config.xml.hollyman-backup",
            body: "Companion'ın değiştirdiği her config'in yanında durur ve orijinal metni taşır.",
          },
          {
            title: "Hollyman Stadium Links / Hollyman City Links",
            body: "config.xml, team/ linkleri, links.tsv (her fotoğrafın hangi paketten geldiği) ve hm-tv-fallback.jpg içeren merkezi klasörler.",
          },
          {
            title: "Companion .bak dosyaları",
            body: "%LOCALAPPDATA%\\Hollyman Skin Companion içindeki hollyman-companion.exe.bak-...",
          },
          {
            title: "Oyun paketi yedekleri",
            body: "backups\\<platform> altında, SHA-256 adıyla; state.json içinde kayıtlı.",
          },
        ],
        steps: [
          "FM27 ve Companion'ı kapatın.",
          "Stadyum ve şehir paketlerinde config.xml.hollyman-backup dosyasını config.xml üzerine kopyalayın.",
          "Link klasörünü yeniden sahip yapmak için kendi config.xml.hollyman-backup dosyasını geri yükleyin.",
          "Dış klasörü bırakmak için state.json içinden externalStadiumDirs / externalCityDirs girdilerini silin.",
          "İstediğiniz hollyman-companion.exe.bak-... dosyasını hollyman-companion.exe üzerine kopyalayın.",
          "FM27'yi açın ve Önbelleği temizle → Skini yeniden yükle adımlarını tekrarlayın.",
        ],
      },
    },
    future: {
      title: "Sonraki Sürümler İçin",
      body: "Her sürüm bu üç bölümü 7 dilde, docs/UPDATE-BOOKLET.md, README.md ve iki changelog ile birlikte günceller. Bölüm sırası asla değişmez.",
    },
  },

  settings: {
    title: "Ayarlar",
    fontTitle: "Yazı tipi",
    fontAlphabet: "Alfabe",
    fontAuto: "Otomatik",
    fontLatin: "Latin",
    fontGreek: "Yunanca",
    fontCyrillic: "Kiril",
    fontIntro: "Hollyman'ın kendi kart ve panellerindeki yazı tipini değiştirir. Oyunun kendi metinleri aynı kalır.",
    fontDefault: "Oyunun varsayılanı",
    fontApply: "Uygula",
    fontActive: (name: string) => `Etkin: ${name}`,
    fontDefaultHint: "Oyunun kendi yazı tipi kullanılıyor.",
    folders: "Klasörler",
    gameFolder: "Oyun klasörü",
    gameDetail: (store: string, version: string | null) => (version ? `${store}, sürüm ${version}` : store),
    openGameFolder: "Oyun klasörünü aç",
    userFolder: "Kullanıcı verileri klasörü",
    userDetail: "Hollyman Skin, bu klasördeki skins klasörüne kurulur",
    openUserFolder: "Kullanıcı verileri klasörünü aç",
    backups: "Yedekler",
    originalBundles: "Özgün bundle dosyaları",
    backupSize: (files: number, size: string) => `${n(files)} dosya, ${size}`,
    nothingBackedUp: "Henüz yedek yok",
    openBackupFolder: "Yedek klasörünü aç",
    restoreTitle: "Özgün bundle dosyalarını geri yükle",
    restoreBody:
      "Oyunun kendi bundle dosyalarını geri koyar ve skin klasörünü korur. Oyunun zaten değiştirdiği bir dosyaya dokunulmaz.",
    restore: "Geri yükle",
    verifyTitle: "Oyun dosyalarını Steam ile doğrula",
    verifyBody:
      "Steam, Hollyman Skin bundle dosyaları da dahil olmak üzere eksik veya değişmiş her oyun dosyasını değiştirir. Oyun açılmadığında veya dosyalar değişmiş olarak bildirildiğinde kullanın.",
    verify: "Doğrula",
    uninstallTitle: "Hollyman Skin skinini kaldır",
    uninstallBody:
      "Özgün bundle dosyalarını geri yükler ve bu uygulamanın kurduğu skin dosyalarını kaldırır. Başka hiçbir şey kaldırılmaz.",
    uninstall: "Kaldır",
    closeGame: "Geri yüklemek veya kaldırmak için Football Manager 27 oyununu kapatın.",
    app: "Uygulama",
    appTitle: (version: string) => `Hollyman Skin Companion ${version}`,
    appAvailable: (version: string) => `${version} sürümü çıktı.`,
    appChecks:
      "Uygulama her açılışta yeni bir sürüm olup olmadığını denetler. Siz bir düğmeye basmadan hiçbir şey kurulmaz.",
    latestVersion: "En yeni sürümü kullanıyorsunuz.",
    checkFailed: "Uygulama güncellemesi denetlenemedi. Bağlantınızı denetleyin ve yeniden deneyin.",
    checking: "Denetleniyor",
    checkForUpdates: "Güncellemeleri denetle",
    language: "Dil",
    languageBody: "Uygulamanın gösterildiği dil. Sürüm notları ve günlük kayıtları İngilizce kalır.",
    logs: "Günlük kayıtları",
    logsBody:
      "Uygulamanın yaptıklarının düz metin kaydı. Bir sorun bildirirken ekleyin. Dosya yollarını içerir, sizinle ilgili başka bir şey içermez.",
    openLogFolder: "Günlük klasörünü aç",
    privacy:
      "Hollyman Skin Companion yalnızca sürüm listesini okumak ve dosyaları indirmek için GitHub ile bağlantı kurar. Sizinle ilgili hiçbir veri göndermez. Yazı tipleri: Big Shoulders ve Geist, SIL Open Font License kapsamında.",
  },

  pickers: {
    gameFolder: "Football Manager 27 klasörünü seçin",
    userFolder: "Football Manager 27 kullanıcı verileri klasörünü seçin",
    trophyPack: "Bir kupa paketi seçin",
    trophyFolder: "Bir kupa klasörü seçin",
  },

  updatePrompt: {
    title: (version: string) => `${version} sürümüne güncellensin mi?`,
    intro: "Neler güncellendi:",
    noNotes: "Bu sürüm için güncelleme notu yayınlanmadı.",
    confirm: "İndir ve kur",
  },

  /** Kalıcı duyuru standardı: yeni skinler bir kez, aktif dilde bildirilir. */
  notifications: {
    skinsTitle: "Yeni skinler eklendi",
    skinsBody: (names: string) => `Yeni kulüp skinleri kullanıma hazır: ${names}.`,
    skinsAction: "Temalara git",
  },
  updatePopup: {
    title: (version: string) => `Hollyman Skin Companion ${version} hazır`,
    body: "Yeni bir sürüm var. İndirme başlamadan önce sürüm notlarını okuyabilirsiniz.",
    later: "Daha sonra",
    updateNow: "Şimdi güncelle",
  },
  dialogs: {
    installed: {
      title: (version: string) => `Hollyman Skin ${version} sürümü kuruldu`,
      replaced: (count: number) => `${n(count)} bundle dosyası değiştirildi`,
      noneReplaced: "Değiştirilmesi gereken bundle dosyası yoktu",
      skinUpdated: ", skin klasörü de güncel.",
      end: ".",
      next: "Football Manager 27 oyununu açın, Tercihler bölümüne gidin ve Hollyman Skin skinini seçin.",
      devCopy: "Skin klasörü bir git çalışma kopyası, bu yüzden ona dokunulmadı.",
    },
    restored: {
      titleUninstalled: "Hollyman Skin kaldırıldı",
      titleRestored: "Özgün bundle dosyaları geri yüklendi",
      restored: (count: number) => `${n(count)} bundle dosyası yedekten geri yüklendi.`,
      noneRestored: "Geri yüklenmesi gereken bundle dosyası yoktu.",
      skinFilesRemoved: (count: number) => `${n(count)} skin dosyası kaldırıldı.`,
      leftAlone: (count: number) =>
        count === 1
          ? "1 dosya zaten oyun tarafından değiştirilmişti, bu yüzden ona dokunulmadı."
          : `${n(count)} dosya zaten oyun tarafından değiştirilmişti, bu yüzden onlara dokunulmadı.`,
      missingBackup:
        "Aşağıdaki dosyaların yedeği yok. Geri yüklemek için Steam içinde Football Manager 27 üzerine sağ tıklayın, sonra Özellikler, Yüklü Dosyalar, Oyun dosyalarının bütünlüğünü doğrula seçeneğini seçin.",
      skinLeftAlone: "Skin klasörü bu uygulama tarafından kurulmadı, bu yüzden yerinde bırakıldı.",
      switchSkin: "Hollyman Skin oyunda hâlâ seçiliyse Tercihler bölümünden varsayılan skine geçin.",
    },
    appUpdateFailed: (reason: string) =>
      `Uygulama güncellemesi kurulamadı (${reason}). Yeniden deneyin veya en yeni sürümü GitHub üzerinden indirin.`,
    installAnyway: {
      title: "Yine de kurulsun mu?",
      body: (version: string) =>
        `Bu oyun dosyaları, Hollyman Skin ${version} sürümünün hazırlandığı oyun sürümlerinin hiçbiriyle eşleşmiyor. Oyun büyük olasılıkla güncellendi veya başka bir mod bu dosyaları değiştirdi.`,
      risk: "Bu dosyaları başka bir oyun sürümü için hazırlanmış bundle dosyalarıyla değiştirmek oyunun açılmasını engelleyebilir. Her dosya önce yedeklenir ve Ayarlar bölümündeki Özgün bundle dosyalarını geri yükle seçeneği onları geri koyar.",
      safer: "Bir sonraki Hollyman Skin sürümünü beklemek daha güvenli.",
      confirm: "Yine de kur",
    },
    restore: {
      title: "Özgün bundle dosyaları geri yüklensin mi?",
      body: "Oyunun kendi bundle dosyaları yedekten geri kopyalanır. Skin klasörü kalır, ama Hollyman Skin kendi bundle dosyaları olmadan doğru görünmez. İstediğiniz zaman yeniden kurabilirsiniz.",
      confirm: "Geri yükle",
    },
    uninstall: {
      restoreGraphics: "Grafik ayarlarını da geri yükle",
      preserveHmChannels: "Hollyman stadyum/şehir kanallarını koru",
      title: "Hollyman Skin kaldırılsın mı?",
      body: "Özgün bundle dosyaları geri yüklenir ve bu uygulamanın kurduğu skin dosyaları kaldırılır. Kayıtlı oyunlarınıza ve diğer skinlerinize dokunulmaz.",
      switchFirst: "Hollyman Skin seçiliyse önce oyunun Tercihler bölümünden varsayılan skine geçin.",
      confirm: "Kaldır",
    },
    verifying: {
      title: "Steam oyun dosyalarını doğruluyor",
      body: "Steam kendi ilerlemesini gösterir ve eksik veya değişmiş her şeyi indirir. Bu birkaç dakika sürebilir.",
      next: "Steam işini bitirdiğini söylediğinde buraya dönün ve Ana sayfa bölümünde Yeniden denetle düğmesine basın.",
    },
    steamFailed: "Steam ile iletişim kurulamadı",
    verify: {
      title: "Oyun dosyaları Steam ile doğrulansın mı?",
      body: "Steam, her Football Manager 27 dosyasını denetler ve eksik veya değişmiş olanların yeni kopyalarını indirir.",
      withSkin:
        "Buna Hollyman Skin bundle dosyaları da dahildir. Steam bunları oyunun özgün dosyalarıyla değiştirir. Sonra Hollyman Skin skinini buradan yeniden kurun.",
      withoutSkin: "Diğer modların oyunun kendi dosyalarında yaptığı değişiklikler de geri alınır.",
      untouched: "Kayıtlı oyunlarınıza, skins klasörünüze ve yedeklerinize dokunulmaz.",
      confirm: "Steam ile doğrula",
    },
    badFolder: "Bu klasör kullanılamaz",
    badFile: "Bu dosya kullanılamaz",
    openFailed: "Klasör açılamadı",
    trophiesFailed: "Kupalar ayarlanamadı",
    undoFailed: "Kupa ayarı geri alınamadı",
    trophiesDone: {
      title: (count: number) => `${n(count)} kupa ayarlandı`,
      renamed: (count: number) =>
        `${n(count)} görsel <id>_trophy.png olarak yeniden adlandırıldı ve config.xml ${count === 1 ? "bu görseli" : "bu görselleri"} Hollyman Skin için eşliyor.`,
      alreadyNamed: "Görsellerin adları zaten doğruydu. config.xml bunları Hollyman Skin için eşliyor.",
      unmatched: (count: number) =>
        count === 1
          ? "1 görsel hiçbir turnuvayla eşleştirilemedi, bu yüzden ona dokunulmadı."
          : `${n(count)} görsel hiçbir turnuvayla eşleştirilemedi, bu yüzden onlara dokunulmadı.`,
      reload:
        "Football Manager 27 açıksa kupaları görmek için Skini Yeniden Yükle seçeneğini kullanın veya oyunu yeniden başlatın.",
    },
    installPack: {
      title: "Bu kupa paketi kurulsun mu?",
      found: (count: number) =>
        `${n(count)} kupa bulundu. Görseller kullanıcı verileri klasörünüzdeki graphics/trophy klasörüne kopyalanır, <id>_trophy.png olarak yeniden adlandırılır ve Hollyman Skin için config.xml içinde eşlenir.`,
      body: "Paketin görselleri kullanıcı verileri klasörünüzdeki graphics/trophy klasörüne kopyalanır, <id>_trophy.png olarak yeniden adlandırılır ve Hollyman Skin için config.xml içinde eşlenir.",
      kept: "Paket aynı turnuva için daha yeni bir görsel içermiyorsa, orada zaten bulunan görseller korunur.",
      confirm: "Kur",
    },
    setUp: {
      title: "Bu klasör ayarlansın mı?",
      found: (count: number) => `${n(count)} kupa bulundu.`,
      rename: (count: number) =>
        `${n(count)} görsel bulunduğu yerde <id>_trophy.png olarak yeniden adlandırılır ve config.xml, Hollyman Skin için eşleme yapacak şekilde yeniden yazılır.`,
      rewrite: "config.xml, Hollyman Skin için eşleme yapacak şekilde yeniden yazılır.",
      undoable: "Özgün config.xml yenisinin yanında saklanır ve Geri al, klasörü eski haline döndürür.",
      badNameBody:
        "Football Manager 27, bu adı taşıyan bir klasördeki kupaları göstermez. Önce klasörün adını trophy olarak değiştirin, sonra yeniden seçin.",
      confirm: "Ayarla",
    },
    undo: {
      title: "Kupa ayarı geri alınsın mı?",
      body: "Görseller özgün adlarına döner ve özgün config.xml geri yüklenir. Hiçbir görsel kaldırılmaz. Klasör yeniden ayarlanana kadar Hollyman Skin skinle gelen kupayı gösterir.",
      confirm: "Geri al",
      doneTitle: "Kupa klasörü eski haline döndü",
      renamed: (count: number) => `${n(count)} görsel özgün adına döndü`,
      configRestored: ", özgün config.xml de geri yüklendi.",
      end: ".",
    },
    noTrophies: {
      title: "Orada kupa bulunamadı",
      body: "Bir kupa paketinde, 11.png gibi turnuva kimliğiyle adlandırılmış PNG görseller veya bunları turnuvalarla eşleyen bir config.xml bulunur.",
    },
    alreadySetUp: {
      title: "Bu klasör zaten ayarlı",
      body: (count: number) =>
        `${n(count)} kupa Hollyman Skin için zaten adlandırılmış ve eşlenmiş. Yapılacak bir şey yok.`,
      badNameBody:
        "Football Manager 27, bu adı taşıyan bir klasördeki kupaları göstermez. Oyunu kapatın, sonra klasörün adını trophy olarak değiştirin.",
    },
  },

  engine: {
    network: (reason: string) =>
      `Sürüm sunucusuna ulaşılamadı (${reason}). Bağlantınızı denetleyin ve yeniden deneyin.`,
    signature: (reason: string) =>
      `Sürüm manifest dosyası imza denetiminden geçemedi (${reason}). Hiçbir şey değiştirilmedi. Daha sonra yeniden deneyin.`,
    manifest: (reason: string) =>
      `Sürüm manifest dosyası geçerli değil (${reason}). Hiçbir şey değiştirilmedi. Daha sonra yeniden deneyin.`,
    hashMismatch: (name: string) =>
      `${name} dosyası beklenen sağlama toplamıyla eşleşmedi. Hiçbir şey değiştirilmedi. Yeniden deneyin.`,
    gameRunning: "Football Manager 27 açık. Oyunu kapatın ve yeniden deneyin.",
    notWritable: (path: string, hint: string) => `Hollyman Skin Companion şu konuma yazamıyor: ${path}. ${hint}`,
    hintGamePass:
      "Game Pass bu klasörü kilitli tutar, bu yüzden Hollyman Skin Companion onu değiştiremez. Bunun yerine README içindeki elle kurulum adımlarını kullanın.",
    hintAdmin: "Hollyman Skin Companion uygulamasını yönetici olarak yeniden başlatın ve yeniden deneyin.",
    hintMac:
      "Sistem Ayarları > Gizlilik ve Güvenlik > Uygulama Yönetimi bölümünü açın, Hollyman Skin Companion uygulamasına izin verin, sonra yeniden deneyin.",
    hintFolder:
      "Klasörün var olduğunu ve salt okunur olmadığını denetleyin ya da Ayarlar bölümünden başka bir klasör seçin.",
    blocked: (count: number) =>
      count === 1
        ? "1 oyun dosyası desteklenen hiçbir oyun sürümüyle eşleşmiyor. Oyun güncellendi veya başka bir mod bu dosyayı değiştirdi."
        : `${n(count)} oyun dosyası desteklenen hiçbir oyun sürümüyle eşleşmiyor. Oyun güncellendi veya başka bir mod bu dosyaları değiştirdi.`,
    missingGameFiles: (count: number) =>
      `${n(count)} oyun dosyası eksik. Steam içinde Oyun dosyalarının bütünlüğünü doğrula seçeneğini kullanın, sonra yeniden deneyin.`,
    cancelled: "İptal edildi. Hiçbir şey değiştirilmedi.",
    noGame: "Football Manager 27 bulunamadı. Ayarlar bölümünden oyun klasörünü seçin.",
    noUserDir: "Football Manager 27 kullanıcı verileri klasörü bulunamadı. Ayarlar bölümünden bu klasörü seçin.",
    appTooOld: (required: string, running: string) =>
      `Bu Hollyman sürümü için Hollyman Skin Companion ${required} veya daha yeni bir sürüm gerekir. Sizdeki sürüm: ${running}. Önce uygulamayı güncelleyin.`,
    gameTooOld: (game: string, required: string) =>
      `Football Manager 27 şu anda ${game} sürümünde. Bu Hollyman sürümü için oyunun ${required} veya daha yeni bir sürümü gerekir. Hiçbir şey değiştirilmedi. Oyunu güncelleyin, sonra yeniden deneyin.`,
    platformNotReleased: (platform: string) => `Bu sürümde henüz ${platform} için bundle dosyası yok.`,
    noRelease: "Henüz sürüm bilgisi yüklenmedi. Bağlantınızı denetleyin ve yeniden deneyin.",
  },
  themes: {
    title: "Temalar ve Kulüp Varyantları",
    subtitle: "Windows ve macOS üzerinde oyun dosyalarına dokunmadan Hollyman Skin renk paletleri ve kulüp temaları arasında tek tıkla geçiş yapın.",
    openThemes: "Temalar ve Varyantlar",
    filterLabel: "Tema kategorileri",
    searchPlaceholder: "Kulüp veya tema ara...",
    filters: { all: "Tümü", signature: "İmza", club: "Dünya Ligleri", special: "Özel" },
    leagueLabel: "Lig klasörleri",
    backToLeagues: "Tüm ligler",
    selectLeagueHint: "Kulüp temalarını görmek için bir lig klasörü seçin.",
    clubCount: (count: number) => `${count} kulüp`,
    leagues: {
      bundesliga: "Bundesliga",
      "premier-league": "Premier Lig",
      "serie-a": "Serie A",
      "la-liga": "La Liga",
      "super-lig": "Süper Lig",
      brasileirao: "Brezilya Serie A",
      "primeira-liga": "Portekiz Ligi",
    },
    active: "Aktif",
    apply: "Uygula",
    applied: "Aktif",
    applying: "Uygulanıyor...",
    notInstalledTitle: "Hollyman Skin henüz kurulu değil",
    notInstalledBody: "Seçtiğiniz renk veya kulüp varyantının FM27 içine yazılabilmesi için önce Hollyman Skin paketini kurun.",
    installFirst: "Hollyman Skin Kur",
    reloadHint: "Tema değiştirdikten sonra yeni renkleri görmek için Football Manager 27 Tercihler ekranından Temayı Yeniden Yükle yapın veya oyunu yeniden başlatın.",
  },
  fixtureArt: {
    title: "25 Lig Fikstür Sanatı (Fixture Art)",
    intro: "Türkiye Süper Lig (130286), Premier League, LaLiga, Serie A, Bundesliga ve Ligue 1 dahil 25 büyük lig ve kupa için özel fikstür başlık stilleri.",
    enabled: "Aktif",
    disabled: "Kapalı",
    enable: "Fikstür Sanatını Aç",
    disable: "Kapat",
    openFolder: "Lig görselleri klasörünü aç",
    customHint: "İsteğe bağlı: assets/competitions klasörüne turnuva ID'si ile (örn. Süper Lig için 130286.jpg) özel JPG/PNG görseller ekleyebilirsiniz.",
  },
  quickAdvance: {
    title: "Hızlı İlerletme Çubuğu",
    intro: "Üst alt-barda sol tarafa isteğe bağlı hızlı ilerletme şeridi ekler: 7 Gün, 30 Gün veya doğrudan Maç Gününe Dön (maç gününe geldiğinde otomatik durur).",
    enabled: "Aktif",
    disabled: "Kapalı",
    enable: "Hızlı İlerletmeyi Aç",
    disable: "Kapat ve Orijinale Dön",
    working: "Uygulanıyor...",
    buttonsLabel: "Görünür düğmeler (dilediğini aç/kapat)",
    btn7d: "7 Gün",
    btn30d: "30 Gün",
    btnMatch: "Maç Gününe Dön",
    safetyNote: "Açmadan önce otomatik yedek alınır. Kapatıldığında veya tema kaldırıldığında FM27'nin orijinal dosyası birebir geri yüklenir. Açıp kapatmadan önce FM27'yi kapatın.",
    closeGameHint: "Açmak veya kapatmak için önce Football Manager 27'yi kapatın.",
  },
};

export default tr;
