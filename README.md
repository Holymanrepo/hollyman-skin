# Hollyman Skin 2.0 (FM27) — Windows & macOS

**Hollyman Skin 2.0**, Football Manager 27 için sıfırdan temiz oda (clean-room) yaklaşımıyla tasarlanmış, **oyun `.bundle` dosyalarına dokunmayan (%100 güncelleme güvenli, sıfır BepInEx)**, 17 renk/kulüp varyantı, 8 taktik saha stili ve çoklu çözünürlük/DPI desteği sunan özgün tema ve **Hollyman Skin Companion** çapraz platform kurulum uygulamasıdır.

- **GitHub:** https://github.com/Holymanrepo/hollyman-skin
- **Son Sürüm (Latest):** https://github.com/Holymanrepo/hollyman-skin/releases/latest
- **Lisans:** [MIT License](LICENSE)
- **Platformlar:** Windows 10/11 (x64 NSIS + Portable EXE) & macOS 10.15+ (Universal Apple Silicon & Intel `.dmg`)
- **Diller:** Türkçe, English, Deutsch, Español, Français, Italiano, Português
- **Topluluk:** [X: @Holyymann3](https://x.com/Holyymann3) · [Discord Hollyman](https://discord.gg/jFnycHRdt)

---

## Özellikler / Features

- **%100 Özgün "Tactical Broadcast Slate" Tasarım Mimarisi:** Yalnızca orijinal FM27 (`Unity 6000.3.18f1`) yerleşik CSS token'ları ve seçicileri üzerine kurulmuş modüler USS katmanı (`hm-surfaces.uss`, `hm-controls.uss`, `hm-screens.uss`, `hm-responsive.uss`, `pitch.uss`, `backdrop.uss`, `main-menu.uss`).
- **17 Renk ve Kulüp Varyantı (Themes Sekmesi):**
  - *İmza:* **Hollyman Crown Gold**, **Frankenstein — Fenerbahçe**
  - *Süper Lig (Özel Ana Menü Duvar Kağıtlarıyla):* **Fenerbahçe 120. Yıl (1907–2027)**, **Galatasaray**, **Beşiktaş Kara Kartal**, **Trabzonspor**
  - *Premier League:* **Liverpool Anfield**, **Arsenal Emirates**, **Manchester City**, **Manchester United**, **Chelsea Stamford**, **Tottenham Hotspur**, **Newcastle United**, **Aston Villa**
  - *Özel:* **GTA VI Vice Sunset**, **GTA VI Midnight Cyan**, **Pitch Emerald**
- **8 Taktik Saha Stili:** FM Varsayılanı + 7 özgün çim yüzeyi (`tactics-pitch-1..7.png`), Companion üzerinden tek tıkla kalıcı seçim.
- **Tüm Ekran Boyutları & DPI Desteği:** 720p, 768p, 900p, 1080p, 16:10 MacBook Retina, 1440p, 21:9 Ultrawide, 4K ve FM27 %80–%160 arayüz ölçeklendirmesi için tam uyumlu responsive USS ve Companion arayüzü.
- **Resmi FM27 Kupa Paketi Yöneticisi & 25 Lig Fikstür Sanatı (Extras):** Sortitoutsi Trophies Megapack kurulumu/geri alma desteği ve 25 büyük lig/kupa için özelleştirilebilir fikstür vurguları.

---

## Kurulum / Install

### 1. Hollyman Skin Companion ile (Önerilen)
1. [Releases](https://github.com/Holymanrepo/hollyman-skin/releases/latest) sayfasından **Windows** için `_x64-setup.exe` (veya `-portable.exe`), **macOS** için `_universal.dmg` indirin.
2. Uygulamayı açıp **Kur / Install** butonuna basın.
3. **Temalar (Themes)** sekmesinden istediğiniz kulüp/renk varyantını ve taktik sahasını seçin.
4. Football Manager 27 > Tercihler > **Hollyman Skin** seçin ve onaylayın.

### macOS İlk Çalıştırma (İmzasız Uygulama)
macOS indirilen imzasız uygulamalarda uyarı verirse uygulamayı `/Applications` içine sürükleyip Terminal'de tek seferlik şu komutu çalıştırın:

```bash
xattr -cr "/Applications/Hollyman Skin Companion.app"
```

### 2. Manuel Kurulum / Manual Install
1. [Skin Files](https://github.com/Holymanrepo/hollyman-skin/releases) altından en güncel `hollyman-27-skin-*.zip` arşivini indirin.
2. İçeriğini FM27 kullanıcı klasöründeki `skins/hollyman-27/` içine çıkarın:
   - **Windows:** `Documents\Sports Interactive\Football Manager 27\skins\hollyman-27\skin.json`
   - **macOS:** `~/Library/Application Support/Sports Interactive/Football Manager 27/skins/hollyman-27/skin.json`
3. FM27 > Tercihler bölümünden **Hollyman Skin** seçin.

---

## Lisans / License

Bu proje [MIT Lisansı](LICENSE) altında yayınlanmaktadır.
- `Copyright (c) 2026 Holymanrepo` — Hollyman Skin 2.0 & özelleştirmeleri
- `Copyright (c) 2026 Matt Wadsworth` — Çapraz platform Tauri Companion kurucu altyapısı (MIT)
