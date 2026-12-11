# Hollyman Skin (FM27) — Windows & macOS

**Hollyman Skin**, Football Manager 27 için sıfırdan modüler olarak tasarlanmış, **oyun `.bundle` dosyalarına dokunmayan (%100 güncelleme güvenli)**, çoklu renk ve kulüp varyantı destekli tema ve **Hollyman Skin Companion** çapraz platform kurulum uygulamasıdır.

- **GitHub:** [https://github.com/Holymanrepo/hollyman-skin](https://github.com/Holymanrepo/hollyman-skin)
- **Platformlar:** Windows 10/11 (x64 NSIS + Portable EXE) & macOS 10.15+ (Universal Intel + Apple Silicon `.dmg`)
- **Diller:** Türkçe, English, Deutsch, Español, Français, Italiano, Português

---

## Özellikler / Features

- **16 Renk ve Kulüp Varyantı (Themes Sekmesi):**
  - *İmza:* **Hollyman Crown Gold** (Kraliyet Laciverti & Taç Altını)
  - *Süper Lig:* **Fenerbahçe Kadıköy**, **Galatasaray**, **Beşiktaş Kara Kartal**, **Trabzonspor**
  - *Özel:* **GTA VI Vice Sunset**, **GTA VI Midnight Cyan**, **Pitch Emerald**
  - *Premier League:* **Liverpool**, **Arsenal**, **Manchester City**, **Manchester United**, **Chelsea**, **Tottenham Hotspur**, **Newcastle United**, **Aston Villa**
- **Sıfır Bundle Değişimi (Saf Skin / Option B):** FM27 güncelleme aldığında temanız bozulmaz; Steam, Epic Games ve Xbox Game Pass ile sorunsuz çalışır.
- **Kupa Paketi Yöneticisi (Extras):** Sortitoutsi Trophies Megapack (veya kendi kupa klasörünüzü) tek tıkla `graphics/trophy` içine kurar, `<id>_trophy.png` isimlendirir, `config.xml` üretir ve tek tıkla geri alır (Undo).
- **25 Lig Fikstür Sanatı (Fixture Art):** Türkiye Süper Lig (`130286`), Premier League, LaLiga, Serie A, Bundesliga, Ligue 1 dahil 25 turnuva için aç/kapa destekli fikstür stilleri ve özel `assets/competitions/<id>.jpg` desteği.

---

## Kurulum / Install

### 1. Hollyman Skin Companion ile (Önerilen)
1. [Releases](https://github.com/Holymanrepo/hollyman-skin/releases) sayfasından **Windows** için `setup.exe` (veya `-portable.exe`), **macOS** için `_universal.dmg` indirin.
2. Uygulamayı açıp **Install / Kur** butonuna basın.
3. **Temalar (Themes)** sekmesinden istediğiniz renk/kulüp varyantını seçip **Uygula** deyin.
4. Football Manager 27 > Tercihler > **Hollyman Skin** seçin ve onaylayın.

### macOS İlk Çalıştırma (İmzasız Uygulama)
macOS indirilen imzasız uygulamalarda uyarı verirse Terminal'de tek seferlik şu komutu çalıştırın:

```bash
xattr -cr "/Applications/Hollyman Skin Companion.app"
```

---

## Manuel Kurulum / Manual Install

1. `HollymanSkin-<version>-WIN.zip` veya `HollymanSkin-<version>-MAC.zip` arşivini açın.
2. `hollyman-27` klasörünü FM27 kullanıcı klasörünüzdeki `skins/` içine kopyalayın:
   - **Windows:** `Documents\Sports Interactive\Football Manager 27\skins\hollyman-27\skin.json`
   - **macOS:** `~/Library/Application Support/Sports Interactive/Football Manager 27/skins/hollyman-27/skin.json`
3. FM27 > Tercihler bölümünden **Hollyman Skin** seçin.

---

## Geliştirme & Yayınlama / Building & Publishing

Detaylı anahtar üretimi, GitHub Secrets ve otomatik Windows/macOS yayın adımları için [docs/RELEASE.md](docs/RELEASE.md) dosyasına bakın.
