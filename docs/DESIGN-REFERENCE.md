# Hollyman Skin - Kalıcı Tasarım ve Yerleşim Referansı

Bu belge, Hollyman Skin 2.0 (FM27) üzerinde alınan tasarım, yerleşim ve
koruma kararlarının kalıcı kaydıdır. Yeni bir değişiklik yapmadan önce bu
kurallar okunmalı; bir kural değişecekse bu dosya da aynı commit içinde
güncellenmelidir.

Son güncelleme: 2026-12-18

## 1. Tema ve Renk Değişkenleri

- Skin renkleri `skin/hollyman-27/styles/theme.uss` içindeki semantik
  değişkenlerden gelir. Bir bileşende sabit renk yerine mümkünse şu tokenlar
  kullanılır:
  - `--hollyman-background-dark`
  - `--hollyman-surface-dark`
  - `--hollyman-primary`
  - `--hollyman-secondary`
  - `--hollyman-glass-border`
  - Okunabilirlik gerekli yerlerde `--colours-alpha-light-90`,
    `--colours-alpha-light-75` gibi alfa rampası tokenları.
- **Tanımsız değişken kuralı:** Bir USS dosyasında `var(--...)` ile
  çağrılan her değişken daha önce tanımlanmış olmalıdır. Tanımsız bir
  değişken Unity UI Toolkit'te arka planı geçersiz kılar ve sessizce
  görünmez hataya yol açar (ör. `--hollyman-bg-dark` yerine doğrusu
  `--hollyman-background-dark`). Yeni token eklemeden önce `theme.uss`
  içinde tanımın var olduğu doğrulanır.
- Renk tanımı yapılan dosya: `styles/theme.uss`. Tema değişince tüm skin
  yeniden üretilir; bileşenlerde sabit renk bırakmak tema uyumunu bozar.

## 2. Ana Menü ve Görseller

- Ana menü kaynakları: `main-menu.uss` içindeki arka plan ve logo
  referansları (`assets/hollyman-menu-bg.png`, `assets/fea-skin-logo.png`)
  ile tema başına `menu_bg` görselleri mevcut, geçerli ve doğru oranda
  olmalıdır. Bozuk/eksik dosya veya yanlış yönlendirme bırakılmaz.
- Menü arka planları yatay çözünürlüğü düşük görselle değiştirilmez; ana
  ekran görselinin başka bir alana kaymasına izin verilmez.
- **Kulüp arması eşleştirme:** Companion kulüp logolarını, kullanıcının
  Football Manager kullanıcı klasöründeki yerel grafik paketinden FM kulüp
  kimliğiyle eşleştirir: `...\graphics\Logos TCM24\Europe\<Ülke>\Clubs\
  normal\<club_id>.png` (ör. Portekiz: FC Porto 1478, SL Benfica 1487,
  SC Braga 1488, Sporting CP 1489, Vitória SC 1494).
- Bir kulübün arması yerine asla stadyum fotoğrafı, ana ekran görseli veya
  başka bir tema görseli kullanılmaz. Armalar 128x128 olarak üretilir.
- Stadyum/şehir paketlerinde her kategoride tek sahibi paket vardır;
  sahiplik "hazır" durumuna göre değil, eşlenen kulüp kapsamına göre
  belirlenir. FM26 klasörü reddedilir.

## 3. Taktik Ekranı, FEA TV ve Seçici İzolasyonu

- **FEA TV yerleşimi korunur.** FEA TV bileşenleri yeniden düzenlenmez,
  kaldırılmaz veya başka bir ekranla değiştirilmez.
- Taktik ekranı stilleri `styles/hm-tactics.uss` içindedir. Korunan
  davranışlar:
  - 2D forma ve forma numaraları gizli.
  - Yüz, rol metninin üstünde ortalı.
  - Rol ikonları soldaki sütunda; rozetler pembe-sol / yeşil-sağ.
  - Kaleci kramponları yeniden konumlandırılmış.
  - Sahaya özgü kurallar `.hm-pitch-card-host
    .tactics-pitch-role-container` gibi kapsamlı seçicilerle yazılır.
- **İzolasyon kuralı:** Tüm özel seçiciler `.hm-*` veya `#hm-*` önekiyle
  kapsamlanır. FM'nin paylaşılan kit/UI sınıfları global olarak
  hedeflenmez; aksi hâlde oyunun diğer ekranları bozulur. Yalnızca
  `hm-fixes.uss` gibi bilinçli düzeltme dosyalarında, gerekçesi yorumda
  yazılmış istisnalar olabilir.

## 4. Kupalar (Kulüp Genel Bakış ve Kulüp Tarihi)

Dosya: `skin/hollyman-27/museum.uss` (tam sayfa galeri) ve aynı dosyadaki
kompakt 3 sütun panel (`.hm-museum-grid-club`).

- **Şerit kuralı:** Kupa adının (`#Comp`) arkasında koyu bant yoktur; ad ve
  rozet doğrudan kart yüzeyinde durur. Şampiyonluk rozeti (`#Label1`)
  adın üstünde ortalanır; kendi temalı kapsül zeminini ve çerçevesini taşır.
  Rozet satırı (`#SIVisible_Winners`) sabit `min-height` ile tutulur, böylece
  0 şampiyonlukta rozet gizlense de isim ve yıl satırları hizada kalır.
- Tam sayfa ve kompakt panel aynı şerit/rozet ölçülerini kullanır
  (24 px satır, aynı tema tokenları). İki görünüm arasında renk veya
  margin farkı bırakılmaz.
- Yıl listeleri (`#WinnerYears`) kart sınırı içinde kalır
  (`overflow: hidden`, sınırlı `max-height`); kompakt panelde alt derece
  yılları gizlenir, sayılar kalır.
- `#Comp`, rozet rafı ve yıl alanı `flex-shrink: 0` ile sıkışmaz.
- Rozet kapsülü `min-width: 0; max-width: 100%` kullanır; dar kartlarda
  taşıp ad satırını itmez.
- Kupa kimlikleri: `.hm-vitrine-card`, `#Comp`, `#SIVisible_Winners`,
  `#Winners`, `#Values1`, `#WinnerYears`; kompakt ızgara:
  `.hm-museum-grid-club`.
- Not: `Kýtalararası` gibi bozuk görünen metinler FM verisinden/yerelleştirme
  kodlamasından gelir (CP1254); skin tarafında düzeltilmez.

## 5. Font Sistemi

- Dosya: `styles/hm-font.uss`; seçim mantığı `app/core/src/fonts.rs`.
- Kurallar `--typography-family-thematic` veya `--typography-family-primary`
  üzerinden yazılır; **asla `-unity-font-definition` kullanılmaz** (bağlı
  sayıları görünmez yapabilir).
- Yalnızca OFL lisanslı fontlar paketlenir: Barlow Condensed, Anton,
  Rajdhani, Fira Sans (lisans metinleri `fonts/OFL-*.txt`).
- Yunan/Kiril alfabesini kullanan diller otomatik olarak
  `FiraSans-Bold.ttf` fallback'ine geçer.
- Companion: `skin_font_status` / `set_skin_font(font, language)` komutları,
  Ayarlar ekranındaki font kartı ve alfabe seçici; "oyunun varsayılanı"
  seçeneği her zaman vardır.

## 6. Açılış Hızlandırma (Startup Boost) ve Yedekler

- Mantık: `app/core/src/startup_boost.rs`; delta:
  `skin/hollyman-27/patches/hm-startup-boost.json`.
- Splash videoları atlanabilir, foto-duyarlılık uyarı gecikmesi kaldırılır.
- Orijinal `initscene` paketi SHA-256 ile yedeklenir ve tek tıkla geri
  yüklenir. Oyun güncellemesinden sonra yama uygulanmayı reddeder; dosyayı
  bozmaz.

## 7. UI Deltası ve Geri Dönüş Noktaları

- Üretim aracı: `scripts/build_quick_advance_patch.py` (Python 3.12 +
  UnityPy). Taktik/hızlı ilerleme UI deltası:
  `skin/hollyman-27/patches/hm-quick-advance.json`.
- **Korunan geri dönüş noktası:**
  `dist/hm-quick-advance.before-match-face.json`. Maç yüzü klonlama
  deneyi eklendiğinde oluşan donmalardan sonra bu bilinen-iyi delta
  korunur; üzerine yazılmaz. Yeni delta üretildiğinde paketlenen
  `hm-quick-advance.json` bu dosyayla birebir aynı olmalıdır.
- Maç yüzü deneyi (VTA) kapatılmıştır; yeniden onay verilmediği sürece
  jeneratördeki ilgili blok duraklatılmış kalır.
- Oyun güncellemesi UI paketlerini sıfırlar; Companion'dan Kur/Onar
  yeniden çalıştırılır. Game Build sürümü `gameBuilds` alanında tutulur.
- Hızlı ilerleme nesne eşikleri: bir nesne yalnızca gerçek içerik taşıyorsa
  işlenir (`bsize >= 16`); sabit 500 bayt eşiği yanlışlıkla küçük ama
  geçerli nesneleri atlıyordu.

## 8. Skin Değişikliği Protokolü (uygulama + doğrulama)

Bir skin/Companion değişikliği tamamlanmış sayılmaz, ta ki:

1. Değişiklik hem kaynak skine (`skin/hollyman-27/...`) hem aktif skine
   (`%USERPROFILE%\Documents\Sports Interactive\Football Manager 27\
   skins\hollyman-27`) yazılana kadar. Aktif skine yazarken FM kapalı
   olmalıdır.
2. `2.0.0-alpha.N` paketi `scripts/Package-Skin.ps1` ile üretilene kadar
   (betik `X.Y.Z-<pre-release>` biçimini kabul eder).
3. `cargo test -p hollyman-core` ve `npx tsc --noEmit` temiz geçene kadar.
4. Değişen her dosya için tam yol, boyut, zaman ve SHA-256 raporlanana kadar.

Korunanlar her değişiklikte aynı: FEA TV yerleşimi, `.hm-*` / `#hm-*`
izolasyonu, font sistemi, açılış hızlandırma yaması/yedekleri ve
`dist/hm-quick-advance.before-match-face.json`.

## 9. Paketleme

- `scripts/Package-Skin.ps1 -Version X.Y.Z[-pre]` üç ZIP üretir:
  `hollyman-27-skin-<sürüm>.zip`, `HollymanSkin-<sürüm>-WIN.zip`,
  `HollymanSkin-<sürüm>-MAC.zip` (aynı içerik ağacından aynı hash).
- Paketlenen skin, aktif skindeki son düzeltmeleri içermelidir; aksi hâlde
  Companion yeniden kurulumu yerel düzeltmeleri siler.

## 10. Değişmez Ürün Kuralları (tüm sürümlerde geçerli)

1. **Faster Game Startup kalıcıdır.** Companion Extras ekranındaki
   `StartupBoostCard`, Tauri komutları `startup_boost_status` /
   `set_startup_boost` ve `app/core/src/startup_boost.rs` hiçbir sürümde
   silinmez veya pasif bırakılmaz.
2. **Yedek olmadan yama yok.** Hızlandırma uygulanmadan önce hedef bundle'ın
   (`initscene-assets_assets_all.bundle`) o anki SHA-256'sı hesaplanır,
   `dirs.backup_file()` altına orijinal dosya yazılır ve hash + oynanan FM
   sürümü `state.json` içinde (`startupBoostBackup`,
   `startupBoostGameVersion`) kaydedilir. Disk hash'i kayıtlı orijinalle
   uyuşmazsa hiçbir dosya değiştirilmeden net bir uyarı döner.
   **Geri al** yalnızca kayıtlı hash'in orijinalini birebir geri yükler ve
   yedeğin bütünlüğünü doğrular.
3. **Gerçek köprü.** Derlenen `hollyman-companion.exe` içindeki buton
   `types/api/mock`, `i18n` (7 dil), `main.rs`, `startup_boost.rs` ve
   `state.json` üzerinden gerçek Tauri `invoke` köprüsüyle çalışır; mock
   yalnızca tarayıcı önizlemesindedir (`inTauri` kapısı). Durum rozeti,
   etkinleştirme ve geri alma anında arayüze yansır.
4. **Güncelleme öncesi not pop-up'ı.** İndirme/uygulama başlamadan önce
   aktif arayüz dilinde sürüm numarası ve kısa güncelleme notlarını gösteren
   onay penceresi açılır. Onaylayınca pencere kapanır ve indirme başlar;
   iptal (veya Escape/arka plan) indirme başlamadan kapatır.
5. **Korunan sınırlar.** `dist/hm-quick-advance.before-match-face.json` ve
   mevcut `hm-quick-advance.json` düzenine dokunulmaz; `.hm-*` / `#hm-*`
   izolasyonu ve `.hm-pitch-card-host` kapsamı korunur;
   `TacticsMatchPositionFilled` (`2040735658139592085`) maç yüzü şablon
   klonlamasına girilmez; ASF paketinden hiçbir varlık/font/bundle kopyalanmaz.
6. **Yeni skin bildirimi kalıcıdır.** Yeni bir kulüp skini eklendiğinde
   Companion, kullanıcının aktif arayüz dilinde (`en`, `tr`, `de`, `es`,
   `fr`, `it`, `pt`) küçük bir bildirim gösterir. Görülen skinler slug
   bazında saklanır (`localStorage` anahtarı
   `hollyman.announced.skins.v1`); ilk çalıştırma tüm mevcut kataloğu sessizce
   kaydeder, sonraki sürümler yalnızca yeni slug'ları bildirir. Sürüm
   güncellemeleri bu kaydı silmez; bildirim bir kez gösterilir ve kapatılabilir.
7. **Ana ekran güncelleme pop-up'ı kalıcıdır.** Yeni bir Companion sürümü
   bulunduğunda ana ekranda kapatılabilir tek bir pop-up açılır. Kapatma
   kararı tam sürüm numarasına bağlıdır (`localStorage` anahtarı
   `hollyman.dismissed.update.v1`), böylece aynı sürüm için döngüye girmez;
   bir sonraki sürüm yeniden gösterilir. Pop-up'tan güncelleme seçilirse
   indirme yine 4. maddedeki sürüm notu onayından geçer. Bu iki davranış
   (`app/src/lib/announcements.ts`, `app/src/components/Toast.tsx`) tüm
   güncel ve gelecek sürümlerde korunur.

