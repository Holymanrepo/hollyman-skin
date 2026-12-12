# Changelog

All notable changes to **Hollyman Skin** are documented in this file.

## [1.2.5] - 2026-12-12

### Added & Improved
- **Taktik · 8 Seçilebilir Saha (FM Sahası + 7 Özgün Çim Görseli) + Sağ Alt Değiştirme Düğmesi:** Sahanın sağ alt köşesindeki düğmeyle tek tıkla 8 farklı zemin arasında geçiş yapılabilir (FM Varsayılanı + Zümrüt Çizgili, Klasik Dikey, Premier Damalı, Gece Projektörü, Yaz Stadyumu, Avrupa Çapraz, Taktik Tahtası). Sıfır BepInEx, Windows & macOS %100 birebir uyumlu.
- **Taktik · Oyuncu Ayak Gücü Krampon İkonları (Tüm 4 Sekmede):** Mevcut yüz portresi + kulüp forması yan yana düzeni korunarak `Tümü`, `Topa Sahipken`, `Top Rakipteyken` ve `İkisi de` görünümlerinin tamamına 6 kademeli trafik ışığı renkli (yeşil → sarı → kırmızı) sol ve sağ ayak krampon ikonları eklendi.
- **Companion → Temalar: Kalıcı Varsayılan Taktik Sahası Seçici:** Companion uygulamasından seçilen varsayılan çim stili (`pitch.uss`) BepInEx olmadan oyun açılışlarında ve güncellemelerde korunur.
- **Üst Alt-Bar · Hızlı Tarih İlerletme (`7 Gün | 30 Gün | Sonraki Maç`):** Tüm ekranlarda üst alt-barda 17 Hollyman temasına uyumlu hızlı tarih ilerletme butonları ve *"Bir daha gösterme"* seçenekli güvenlik onay penceresi eklendi (FM27 diline otomatik uyarlanır, Windows & macOS birebir).
- **Kulüp Genel Bakış · 3D Eşit Boy Stadyum/Şehir + Sütun Değişimi:** Stadyum ve Şehir kartları eşit 50/50 boyutta ve tema renklerine uyumlu 3D çerçeveyle (`assets/card-3d-overlay.png`) yenilendi, üst üste binen başlık etiketleri temizlendi; orta sütuna **As Takım Kadrosu / Lig Tablosu / Fikstürler**, sağ sütuna **Kupa Vitrini / Kulüp Hedefleri / Finans** yerleştirildi.

## [1.2.4] - 2026-12-12

### Added & Improved
- **Portal → Genel Bakış: Retro CRT Televizyon İçinde Gelecek Maç Ekranı:** Yalnızca ana Portal ekranındaki gelecek maç kartı, ceviz ahşap kasalı, kırmızı LED + `CH 27` ekranlı, VHF/UHF döner düğmeli ve hoparlör ızgaralı orijinal **Retro CRT TV** (`assets/retro-tv-frame.png` + `assets/retro-tv-glass.png`) içerisine entegre edildi. Stadyum arka planı, 2 satır taşma korumalı takım adları, armalar, saat, 5'li form rozetleri (`form-win/draw/loss.png`), maç oranları, hava durumu, hakem ve sezon arası fallback görünümü tüm 17 temada sıfır kesilmeyle çalışır.
- **Takvim → Fikstür & Sağ Maç Detay Kartı (17 Temaya Uyumlu):** Üstte yatay Turnuva/Saha filtre şeridi, solda ferah 46px fikstür listesi (kesilmeyen kulüp armaları, golcüler/kalan gün, G/B/M sonuç hapları, seçili satır vurgu şeridi) ve sağda 11+9 geniş ızgaralı **Maç Detay Kartı** (stadyum başlığı, simetrik golcüler, asla `...` ile kesilmeyen istatistik rakamları, tema renkli Maçın Oyuncusu kutusu ve tam boy oyuncu puanları) eklendi.
- **Taktik Ekranı: Biçilmiş Yeşil Çim Saha + Oyuncu Yüz Portreleri + Tema Uyumlu Çerçeveler:** FM27'nin sabit camgöbeği taktik panelleri tüm 17 Hollyman temasına uyarlandı; koyu zümrüt yeşili biçilmiş stadyum çimi (`assets/tactics-pitch.png`), dengeli mevki rozetleri ve saha üzerinde kulüp formasıyla yan yana **oyuncu yüz portreleri** eklendi.

## [1.2.3] - 2026-12-12

### Fixed
- **Kulüp Profili → Tesisler Stadyum Düzeni:** Tesisler sayfasındaki stadyum fotoğrafının (`#single-stadium-container > .fmu-stad-resim`) alttaki stadyum bilgilerini sıkıştırıp üst üste bindirmesi giderildi; görsel üstte temiz `200px` yuvarlatılmış banner olarak sabitlendi, altındaki tüm stadyum bilgileri okunaklı hale getirildi.

## [1.2.2] - 2026-12-12

### Added & Fixed
- **Kulüp → Kulüp Tarihi → Kupalar (4 Sütunlu Hollyman Koyu Modern Kupa Müzesi):** Çift kupa görünme sorunu tamamen giderildi; Kulüp Tarihi → Kupalar ekranı da tüm 17 Hollyman tema varyantının renklerine otomatik uyum sağlayan 4 sütunlu koyu modern vitrin düzenine (tek kupa, tema renkli plaka, ortalanmış turnuva adı, şampiyonluk yılları, ikincilik/üçüncülük) geçirildi.
- **Güvenli Yükseltme Yedek Koruması:** `1.2.0` → `1.2.2` geçişinde orijinal temiz FM27 bundle yedekleri korunur.

## [1.2.0] - 2026-12-11

### Added
- **Kulüp → Genel Bakış: Stadyum, Şehir & Koyu Modern Kupa Vitrini (BepInEx Yok!):** Kulüp üst şeridine ve diğer ekranlara dokunmadan, yalnızca 2 oyun bundle'ındaki 5 nesneyi güncelleyen minimal nesne-bazlı yama (`patches/club-overview.hmpatch`, ~33 KB) ile 3 sütunlu Genel Bakış eklendi: Sol sütunda gerçek **Stadyum fotoğrafı + Antrenman/Altyapı puanları** ve **Şehir fotoğrafı**, orta sütunda tüm 17 Hollyman tema varyantının renklerine otomatik uyum sağlayan koyu modern **Kupa Vitrini** (+ Kulüp Hedefleri & Finans), sağ sütunda Kadro / Lig Tablosu / Fikstürler.
- **Companion → Ekstralar: Stadyumlar & Şehirler Paket Yöneticisi:** Mevcut Kupalar sekmesinin yanına **Stadyumlar** ve **Şehirler** sekmeleri eklendi — ZIP yükleme, klasör seçme, mevcut `graphics/` paketlerini hardlink ile tek tıkla **Tara ve bağla** (lig ve ülke logoları çakışma korumalı) ve **Geri al (Undo)** hem Windows hem macOS'ta çalışır.

## [1.1.5] - 2026-12-11

### Updated
- **Yeni Galatasaray (RAMS Park / ultrAslan), Beşiktaş (Çarşı) ve Trabzonspor (Papara Park) Ana Menü Görselleri:** Üç Süper Lig devi için sinematik stadyum & taraftar duvar kağıtları güncellendi.
- **Sade Tam Ekran Ana Menü:** Tüm 6 duvar kağıdındaki sol alt X/Discord kutusu kaldırılarak ana menü görselleri tamamen temiz ve kesintisiz hâle getirildi (tıklanabilir X ve Discord Hollyman butonları Companion uygulamasında yer alır).

## [1.1.4] - 2026-12-11

### Added & Fixed
- **Fenerbahçe 120. Yıl + Galatasaray + Beşiktaş + Trabzonspor Özel Ana Menü Görselleri:** `Fenerbahce Kadikoy` teması **`Fenerbahçe 120. Yıl`** olarak yenilendi; 120. Yıl Stadyumu, Galatasaray Aslan, Beşiktaş Kara Kartal ve Trabzonspor Fırtına 1920×1080 PNG ana menü duvar kağıtları eklendi.
- **Takıma Göre Boyanan HOLYMAN 3 Arması + Temiz Sol Alt Kart:** Sol üst küçük logo ve FM27 tutorials promo linki gizlendi; sağ alt köşe temizlendi; sol altta takıma göre otomatik renklendirilen HOLYMAN 3 arması + `X: Holyymann3` + **`Discord Hollyman`** kartı hizalandı.
- **Companion X & Discord Tarayıcı Yönlendirmesi Düzeltildi:** Companion içindeki `X: Holyymann3` (`https://x.com/Holyymann3`) ve `Discord Hollyman` (`https://discord.gg/jFnycHRdt`) butonları için Windows `ShellExecuteW` / macOS `open` + `opener:default` izni eklendi.

## [1.1.3] - 2026-12-11

### Added & Fixed
- **Doğrudan Kök USS Mimarisi (`backdrop.uss` + `main-menu.uss`):** `@import` bağımlılığı kaldırılarak FM27 `v27.2.0` üzerinde canlı doğrulanan kök dizin yapısına geçildi — HOLYMAN 3 logosu, Hollyman Crown Gold & Frankenstein — Fenerbahçe 32-bit PNG ana menü arka planları ve dinamik takım arka planları (üst bar + sol Mesajlar + orta Portal + sağ kartlar, sıfır sabit mavi) kusursuz çalışır.
- **X (`https://x.com/Holyymann3`) & Discord (`https://discord.gg/jFnycHRdt`) Entegrasyonu:** Companion ana ekranına tıklanabilir X ve Discord logo butonları eklendi, alt marka şeridi Discord adresiyle güncellendi ve sağ alt köşedeki küçük çakışma temizlendi.

## [1.1.2] - 2026-12-11

### Fixed
- **Ana Menü Görselleri & Logo Kök Mimarisi (`main.uss` + `main-menu.uss`):** FM27'nin USS yükleyicisinin `../` üst dizin geçişini engellemesi nedeniyle görünmeyen `#FM27Logo` (HOLYMAN 3), `#intro-panel` (Hollyman Crown Gold & Frankenstein stadyum PNG arka planı) ve `#ClickableBannerButton` (`X: Holyymann3`) kuralları doğrudan tema köküne taşındı.
- **Takıma/Varyasyona Göre Dinamik Oyun İçi & Ana Menü Arka Planı:** FM27'nin sabit mavi dalgalı arka plan katmanı (`#GameWorldBackground #background_image`, `#Card-frame`, `.tool-background-image`, `.ios-messages-content-block`, üst menü `#Club.sigradient` / `#EntityGradient`) bastırılıp yerine seçilen kulüp/tema paletine uyumlu stadyum ışıklı dinamik arka plan eklendi (3D maç sahası şeffaflığı korunarak).

## [1.1.1] - 2026-12-11

### Fixed
- **Ana Menü Logo, Bant & Frankenstein Arka Planı:** `styles/screens/main-menu.uss` ve `variants.rs` içindeki göreli `../../assets/` yolları düzeltildi; HOLYMAN 3 logosu, `X: Holyymann3` bandı ve Frankenstein stadyum arka planı artık doğrudan görünür.
- **Sarı-Lacivert Yüksek Kontrastlı Butonlar:** Tercihler, Menajer Profilleri, İşlemler ve Training Assistant gibi tüm birincil butonlarda sarı üstü beyaz parlama kaldırılıp okunaklı **Sarı zemin + Lacivert kalın yazı/ikon** (hover'da Lacivert zemin + Sarı yazı) yapıldı.

## [1.1.0] - 2026-12-11

### Added
- **FM27 Main Menu Redesign (`X: Holyymann3`):** Top-left `#FM27Logo` replaced with the HOLYMAN 3 lockup, deep royal navy & crown gold `#intro-panel` wallpaper, and custom bottom banner strip.
- **Frankenstein — Fenerbahçe Edition:** Signature high-contrast Navy / White / Electric Yellow variant with the custom Frankenstein stadium main-menu background — switchable in 1 click inside Hollyman Skin Companion.
- **Real Vanilla FM27 UI Polish:** Full native FM27 selectors across navigation, Continue button, tiles, portraits, attributes, and conversations (zero game bundle overrides).

## [1.0.0] - 2026-12-11

### Added
- **Pure-Skin Cross-Platform Architecture (Windows & macOS):** Zero game `.bundle` replacements — completely immune to Football Manager 27 updates and compatible with Steam, Epic Games, and Xbox Game Pass.
- **16 Colour & Club Variants inside Companion:** Hollyman Crown Gold (signature royal navy & crown gold), Fenerbahçe Kadıköy, Galatasaray, Beşiktaş Kara Kartal, Trabzonspor, GTA VI Vice Sunset, GTA VI Midnight Cyan, Liverpool Anfield, Arsenal Emirates, Manchester City, Manchester United, Chelsea Stamford, Tottenham Hotspur, Newcastle United, Aston Villa, and Pitch Emerald.
- **Trophy Pack Manager (`Extras`):** Automatic ZIP/folder import into `graphics/trophy`, `<id>_trophy.png` renaming, dual-key `config.xml` generation, `trophies` folder warning, and full Undo.
- **25-League Fixture Art (`Extras`):** Pre-configured accents and custom `<comp_id>.jpg` override hooks for 25 major leagues & cups including Turkish Süper Lig (`130286`), Premier League, LaLiga, Serie A, Bundesliga, and Ligue 1.
- **7-Language Companion UI:** Turkish, English, German, Spanish, French, Italian, and Portuguese.
