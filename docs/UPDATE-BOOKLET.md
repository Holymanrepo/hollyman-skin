# Hollyman Skin - Güncelleme ve Kullanım Kitapçığı

Bu kitapçık kalıcıdır: her yeni sürümde aynı üç başlık güncellenir ve
`README.md`, `CHANGELOG.md`, `app/CHANGELOG.md` ile aynı ifadeleri kullanır.
Companion arayüzündeki **Rehber (Guide)** sekmesi bu metnin 7 dildeki
(`en`, `tr`, `de`, `es`, `fr`, `it`, `pt`) karşılığını gösterir; ikisi
birlikte güncellenir.

**Kural:** Yeni bir sürüm yayınlanmadan önce bu dosyada
1. **Yeni Güncellemeler**, 2. **Daha Önce Yükleyenler Nasıl Güncellemeli?**,
3. **Yedekler ve Geri Alma** bölümleri o sürümün notlarıyla senkronlanır.
Aynı üç bölüm `app/src/i18n/*.ts` içindeki `guide` bloklarında 7 dilde
güncellenir. Bölüm başlıkları ve sırası değiştirilmez; eski sürüm bilgisi
gerekiyorsa altta arşiv olarak tutulur.

Son güncelleme: 2026-12-19 · Sürüm: **2.0.0-alpha.15**

---

## 2.0.0-alpha.15

### 1. Yeni Güncellemeler

**Geri yükleme öncesi zorunlu anlık görüntü**
- Uninstall'da grafikleri geri yüklemeden önce `%LocalAppData%\HollymanSkin\snapshots\<tarih>\` altına Stadyum/Şehir config'leri, dosya envanteri, rename günlükleri ve `state.json` kopyalanır. Snapshot alınamazsa geri yükleme başlamaz.
- Bu klasör hiçbir temizlik işlemi tarafından silinmez.

**Rename günlüğü ve eski isimler**
- Yeni rename günlüğü `.hollyman-renames.jsonl`; eski `.tsv` de okunur.
- Günlük yoksa config geri gelir ama isimler geri alınmaz; arayüz "legacy renames not reverted" mesajını gösterir.

**Recovery ve arşiv güvenliği**
- Öncelik: `config.xml.hollyman-backup` → doğrulanmış recovery config → yalnızca hm* satırlarını temizleme.
- `links\*\restored` asla orijinal kaynak sayılmaz.
- Geri yüklenen config arşivi sonraki temizlikte silinmez.

**Slot modeli**
- 4 manuel slot: Stadyum Arka Planları, Stadyum İç Görünümü, Şehir Görselleri, Kupalar.
- Stadyum/şehir için yalnızca `config.xml`; kupa için klasör seçimi.
- Yüz ve forma kapsam dışı.

### 2. Daha Önce Yükleyenler Nasıl Güncellemeli?

1. FM27 ve Companion'ı kapatın.
2. 2.0.0-alpha.15 Companion (setup veya portable) ve güncel skin paketini indirin.
3. Yeni Companion'ı eskisinin üzerine kurun; eski EXE `.bak` olarak saklanır.
4. Companion'ı açın, skin eskiyse **Install** düğmesine basın.
5. Extras'ta her slot için **config.xml seç** (stadyum/şehir) veya **Klasör seç** (kupa).
6. Gerekirse **Kurtarma config'i seç** ile doğrulanmış recovery dosyasını gösterin.
7. FM27 → Tercihler → Sıfırla → **Önbelleği temizle** → Arayüz → **Skini yeniden yükle**.

### 3. Yedekler ve Geri Alma

- Snapshot: `%LocalAppData%\HollymanSkin\snapshots\<tarih>\`
- Companion EXE yedeği: en yeni tek `hollyman-companion.exe.bak-*`
- `config.xml.hollyman-backup`: değiştirilen her config'in yanında
- Recovery arşivi: `%LocalAppData%\HollymanSkin\<sürüm>\links\<slot>\restored\`
- Kısa geri alma: FM27 ve Companion'ı kapatın; ilgili `config.xml.hollyman-backup` dosyasını `config.xml` üzerine kopyalayın; en yeni exe yedeğini geri alın; FM27'de Önbelleği temizle → Skini yeniden yükle yapın.

---

## 2.0.0-alpha.14

### 1. Yeni Güncellemeler

**Grafik slotları tamamen manuel**
- Stadyum arka planı, stadyum iç görünümü ve şehir için artık yalnızca **config.xml** seçilir; klasör ve ZIP seçimi kaldırıldı. Kupa kartı kendi klasör akışını korur.
- Seçilen config'in klasörü taranır; orijinal `config.xml` ilk yazımda `config.xml.hollyman-backup` olarak saklanır ve mevcut yedek ezilmez. Yalnızca Hollyman kanal kayıtları eklenir/güncellenir.
- Seçim `graphics/logos`, `faces`, `kits`, `players`, `portraits` veya eski `Hollyman * Links` altındaysa reddedilir. FM27 açıksa hiçbir dosya yazılmaz.
- Kartta seçili config yolu, paket kökü, eşlenen/çözülemeyen görsel, `conflicting pack(s)` ve fallback uyarısı gösterilir.

**Eski sürüm kalıntılarının temizliği**
- En yeni Companion EXE yedeği hariç eski `.bak` dosyaları, eski link arşivleri ve `graphics` altındaki eski `Hollyman * Links` klasörleri temizlenir. Mevcut sürüm, kullanıcı grafik paketleri, aktif skin ve bundle yedekleri korunur.
- Extras ekranındaki **Eski kalıntıları temizle** düğmesi son raporu gösterir; aynı temizlik uygulama açılışında ve kurulum sonunda da çalışır.

**Uninstall'da grafik geri yükleme**
- Uninstall onayında **Grafik ayarlarını da geri yükle** seçeneği varsayılan açıktır.
- Hollyman'ın yazdığı config'ler yedeğinden geri gelir; kaydedilmiş dosya adı değişiklikleri geri alınır; başka bir config'in kullanmadığı `hm-tv-fallback.jpg` silinir. Kullanıcı sonradan config'i düzenlediyse dosyaya dokunulmaz.

### 2. Daha Önce Yükleyenler Nasıl Güncellemeli?

1. FM27 ve Companion'ı kapatın.
2. 2.0.0-alpha.14 Companion (setup veya portable) ve güncel skin paketini indirin.
3. Yeni Companion'ı eskisinin üzerine kurun; eski EXE `.bak` olarak saklanır.
4. Companion'ı açın, skin eskiyse **Install** düğmesine basın.
5. Extras → **Eski kalıntıları temizle**'ye bir kez basın.
6. Her slot için **config.xml seç** ile paketinizin config'ini gösterin.
7. FM27 → Tercihler → Sıfırla → **Önbelleği temizle** → Arayüz → **Skini yeniden yükle**.

### 3. Yedekler ve Geri Alma

- Companion EXE yedekleri: `%LOCALAPPDATA%\Hollyman Skin Companion\hollyman-companion.exe.bak-*` (en yeni yedek tutulur).
- `config.xml.hollyman-backup`: Companion'ın değiştirdiği her config'in yanında orijinal metin.
- Uninstall'dan önce grafikler geri yüklenir; `%LocalAppData%\HollymanSkin\<version>\links\<slot>\restored\` altında ek bir kopya tutulur.
- Kısa geri alma: FM27 ve Companion'ı kapatın; `config.xml.hollyman-backup` dosyasını `config.xml` üzerine kopyalayın; eski `hollyman-companion.exe.bak-*` dosyasını geri alın; FM27'de Önbelleği temizle → Skini yeniden yükle yapın.

---

## 2.0.0-alpha.13

### 1. Yeni Güncellemeler

**ASF uyumlu stadyum, şehir ve alternatif görünüm kanalları**
- Stadyum paketlerindeki `graphics/pictures/continent/<kulüp>/logo|icon` kayıtları kulüp kimliği olarak okunur ve Hollyman'ın `kits/hmstadium` kanalına eşlenir.
- Şehir paketlerindeki `graphics/pictures/nation/<kulüp>/logo|flag|icon` kayıtları `kits/hmcity` kanalına eşlenir.
- Alternatif stadyum görünümü (`graphics/pictures/person/<kulüp>/portrait`) aynı stadyum fotoğrafı olarak `kits/hmstadium` kanalına eşlenir. Oyuncu portre kanalı bilinçli olarak kullanılmaz; böylece yüz/forma paketleriyle çakışma olmaz.
- Orijinal `config.xml` kayıtları korunur; ilk değişiklikte `config.xml.hollyman-backup` alınır. Fotoğraflar taşınmaz veya yeniden adlandırılmaz.

**Güvenli link temizliği**
- Kurulum/Restore/Uninstall sırasında `graphics` altındaki `Hollyman Stadium Links`, `Hollyman City Links` ve eşleşen `Hollyman * Links` klasörleri kaldırılır. Junction/symlink'ler hedefe girilmeden silinir; kaynak stadyum/şehir klasörlerine dokunulmaz. Log sayıları ayrı raporlanır.

**Kupa log düzeltmesi**
- Kupa klasörü ortak taramaya düşerse artık stadyum değil kupa uyarısı verir.

**Grafik kökleri**
- `graphics/logos`, `kits`, `faces` ve oyuncu/portre kökleri stadyum/şehir taramasından ve `config.xml` yazımından çıkarıldı.

### 2. Daha Önce Yükleyenler Nasıl Güncellemeli?

1. FM27 ve Hollyman Skin Companion'ı kapatın.
2. 2.0.0-alpha.13 Companion (setup veya portable) ve güncel skin paketini indirin.
3. Yeni Companion'ı eskisinin üzerine kurun; eski EXE'yi `.bak` olarak saklayın.
4. Companion'ı açın, skin eskiyse **Install** düğmesine basın.
5. **Extras → Auto-Scan & Configure All** çalıştırın.
6. FM27: **Tercihler → Sıfırla → Önbelleği temizle**.
7. FM27: **Arayüz → Skini yeniden yükle** (gerekirse oyunu yeniden başlatın).
8. Kulüp Genel Bakış, FEA TV, kupa müzesi ve takvimi kontrol edin.

### 3. Yedekler ve Geri Alma

- Companion EXE yedekleri: `%LOCALAPPDATA%\Hollyman Skin Companion\hollyman-companion.exe.bak-*`.
- Oyun paketi yedekleri: `backups\<platform>\` içinde SHA-256 adlarıyla; `state.json` hangi dosyanın hangi yedeğe ait olduğunu tutar.
- `config.xml.hollyman-backup`: Companion'ın değiştirdiği her config'in yanında orijinal metin.
- Kısa geri alma: FM27 ve Companion'ı kapatın; ilgili `config.xml.hollyman-backup` dosyasını `config.xml` üzerine kopyalayın; eski `hollyman-companion.exe.bak-*` dosyasını geri alın; FM27'de Önbelleği temizle → Skini yeniden yükle yapın.

---

## 2.0.0-alpha.12

### 1. Yeni Güncellemeler

**Companion arayüzü ve kalıcı duyuru standardı**
- Ana ekranda yeni sürüm bulunduğunda **kapatılabilir tek bir pop-up** açılır.
  "Daha sonra", Escape veya arka plan tıklaması o sürümü susturur; aynı sürüm
  için bir daha açılmaz, bir sonraki sürüm yeniden gösterilir. "Şimdi güncelle"
  yine indirme öncesi sürüm notu onayını açar.
- Kataloğa yeni bir kulüp skini eklendiğinde aktif arayüz dilinde küçük bir
  bildirim (toast) çıkar. İlk çalıştırma mevcut kataloğu sessizce kaydeder;
  sonraki eklemeler bir kez duyurulur.
- Diyalog pencereleri başlık/gövde/alt eylem yapısına kavuştu; Home durum
  rozeti, sürüm bilgisi paneli ve TitleBar vurgusu yenilendi.
- Bu davranışlar `docs/DESIGN-REFERENCE.md` madde 10.6–10.7 ile tüm güncel ve
  gelecek sürümler için kalıcı standarttır.

**Braga / Vitória duvar kâğıdı denemesi geri alındı**
- FM27 açılış ekranında yanıt vermeme (Windows Application Hang) sonrası
  Braga ve Vitória de Guimarães duvar kâğıtları/kimlikleri alpha.11'deki
  bilinen-iyi hâline döndürüldü. Portekiz Ligi klasöründe FC Porto,
  SL Benfica, Sporting CP, SC Braga ve Vitória SC yer almaya devam eder.
- Companion arayüzü, bildirim/pop-up standardı ve Guide/Rehber bundan
  etkilenmez.

### 2. Daha Önce Yükleyenler Nasıl Güncellemeli?

1. **Kaydet ve kapat.** FM27'yi ve Hollyman Skin Companion'ı tamamen kapatın.
2. **Yeni dosyaları indirin.** GitHub Releases'ten 2.0.0-alpha.12 Companion
   (setup veya portable) ve güncel skin paketini alın.
3. **Companion'ı güncelleyin.** Kurulumu çalıştırın veya portable EXE'yi
   eskisinin üzerine koyun; eski EXE'yi `.bak` olarak saklayın.
4. **Companion'ı açın.** Skin eskiyse **Install** (Kur) düğmesine basın.
5. **Extras → Auto-Scan & Configure All** çalıştırın.
6. **FM27:** Tercihler → Sıfırla → **Önbelleği temizle**.
7. **FM27:** Arayüz → **Skini yeniden yükle** (gerekirse oyunu bir kez yeniden başlatın).
8. **Kontrol edin:** Ana menü, FEA TV, kulüp tarihi kupaları, fontlar ve açılış hızlandırma.

> Daha önce Braga veya Vitória temasını uyguladıysanız, güncellemeden sonra
> **Themes** ekranından başka bir temayı seçip uygulayın; aktif tema kendiliğinden değişmez.

### 3. Yedekler ve Geri Alma

- Companion EXE yedekleri: `%LOCALAPPDATA%\Hollyman Skin Companion\hollyman-companion.exe.bak-...`
  (ör. `…bak-20261217r`, `…bak-20261218a`).
- Bildirim/pop-up tercihleri: `hollyman.announced.skins.v1`,
  `hollyman.dismissed.update.v1`, `hollyman.language` (WebView yerel depolaması).
- Braga/Vitória görselleri ve yeni hâlleri:
  `C:\Users\Emre\AppData\Local\Temp\opencode\hollyman-rollback-20261218`
  (`sc-braga.jpg`, `vitoria-sc.jpg` = eski; `*.new-20261218.jpg` = deneme sürümü).
- Kısa geri alma: FM27 ve Companion'ı kapatın; istediğiniz
  `hollyman-companion.exe.bak-...` dosyasını `hollyman-companion.exe` üzerine
  kopyalayın; FM27'de Önbelleği temizle → Skini yeniden yükle yapın.

---

## 2.0.0-alpha.11

### 1. Yeni Güncellemeler

**Stadyum ve şehir paketleri artık her klasörden/diskten kullanılabilir**
- Extras'ta `graphics` dışından seçilen stadyum/şehir klasörü **olduğu yerde**
  kullanılır. Paket `graphics` altına ikinci kez kopyalanmaz.
- Seçilen paketin `config.xml`'i yerinde yapılandırılır; orijinal dosya
  `config.xml.hollyman-backup` olarak saklanır.
- Yalnızca eşleşen fotoğraflar `Hollyman Stadium Links` /
  `Hollyman City Links` merkezi klasörüne bağlanır. Aynı sürücüde bunlar
  **hard link**'tir (ek disk maliyeti yok). Farklı sürücüde Windows hard link
  kuramadığı için yalnızca eşleşen fotoğraflar kopyalanır.
- Seçilen dış klasörler `state.json` içindeki `externalStadiumDirs` /
  `externalCityDirs` alanlarında hatırlanır; taşınmış veya silinmiş yollar
  yok sayılır.

**`config.xml` esaslı yol çözümlemesi**
- `graphics` altındaki kök ve alt `config.xml` dosyaları okunur.
- `from=` büyük/küçük harf duyarsız eşleşir; uzantılı (`1708.jpg`) veya
  uzantısız (`1708`), `\` veya `/` ayıracıyla yazılmış yollar anlaşılır.
- `to=` hedefleri `pictures/team|club|stadium/<id>/...` biçiminde çözülür.
  Bu yüzden Sortitoutsi megapakları ve özel config'ler görsel adı
  değiştirilmeden FM27 kimliğiyle eşlenir.

**Tek paket sadeleştirmesi**
- `graphics` içinde tek stadyum/şehir paketi varsa ve dış klasör seçilmemişse
  paketin kendi `config.xml`'i sahip olur; merkezi link klasörü oluşturulmaz
  (varsa **duraklatılır**, silinmez).
- İkinci bir paket veya dış klasör eklenince link klasörü yeniden devreye girer.

**`hmstad_<id>` / `hmcity_<id>` çakışma önleme**
- Link klasöründeki görseller artık `hmstad_<id>` / `hmcity_<id>` adlarını
  kullanır. Böylece stadyum linki, şehir linki ve logo paketleri aynı `1870`
  dosya kökünü paylaşmaz.
- FM27 grafikleri dosya adı köküne göre indeksler; çakışan kaynakları
  düşürebilir. Çıplak `<id>` adları bu yüzden kartlarda varsayılan formanın
  çizilmesine yol açabiliyordu.

**Kart görsellerinin güncel durumu**
- Fenerbahçe Genel Bakış ekranındaki stadyum kartı (Chobani Stadyumu) ve şehir
  kartı (İstanbul) gerçek fotoğrafları gösteriyor.
- Portal FEA TV ve takvim/fikstür ekranındaki maç mekânı görselleri çalışıyor.
  Bu ekran görüntüleriyle doğrulandı.

**Portekiz Ligi temaları (değişmedi)**
- **Dünya Ligleri → Portekiz Ligi** klasöründe FC Porto, SL Benfica,
  Sporting CP, SC Braga ve Vitória SC yer alır. Kulüp armaları FM grafik
  paketinden kimlikle eşlenir; armalar 128x128'dir.
- Braga/Vitória duvar kâğıdı denemesi, FM açılışında yanıt vermeme (Windows
  Application Hang) sonrası geri alındı; şu anki görseller alpha.11'deki
  bilinen-iyi hâlleridir.

**Kalıcı bildirim ve güncelleme pop-up standardı (tüm sürümler)**
- Yeni bir skin eklendiğinde Companion, aktif arayüz dilinde bir kez küçük
  bildirim gösterir; görülenler `hollyman.announced.skins.v1` anahtarında
  saklanır, ilk çalıştırma sessizdir.
- Yeni Companion sürümünde ana ekranda kapatılabilir bir pop-up açılır.
  Kapatma `hollyman.dismissed.update.v1` anahtarına sürüm numarasıyla
  yazılır; aynı sürüm için tekrar açılmaz, sonraki sürüm yeniden gösterilir.
- Bu davranış `app/src/lib/announcements.ts`, `app/src/components/Toast.tsx`
  ve `docs/DESIGN-REFERENCE.md` madde 10.6–10.7 ile kalıcıdır.

**Önceki alpha.11 notları**
- Hollyman widget'ları için font seçimi (Barlow Condensed, Anton, Rajdhani +
  Yunan/Kiril için Fira Sans yedeği) ve alfabe seçici.
- İsteğe bağlı **Daha Hızlı Oyun Açılışı** ekstrası; orijinal `initscene`
  paketi SHA-256 ile yedeklenir, tek tıkla geri alınır.
- Liga Portugal temaları: FC Porto, SL Benfica, Sporting CP, SC Braga,
  Vitória SC.
- Kupa kartları düzeltmeleri, güncelleme notu penceresi, taktik kartında 2D
  forma katmanının gizlenmesi, stadyum arka planındaki 1 piksel dikiş.

### 2. Daha Önce Yükleyenler Nasıl Güncellemeli?

Önceki bir sürümü (alpha.10 veya daha eski) kuranlar aşağıdaki sırayı izler:

1. **Kaydet ve kapat.** Oyun içindeyse kaydedip çıkın; **FM27**'yi ve
   **Hollyman Skin Companion**'ı tamamen kapatın.
2. **Yeni dosyaları indirin.** GitHub Releases'ten 2.0.0-alpha.11 Companion
   kurulumunu (setup EXE veya portable EXE) ve güncel skin paketini alın.
3. **Companion'ı güncelleyin.** Kurulumu çalıştırın veya yeni portable EXE'yi
   eskisinin üzerine koyun. Eski EXE'yi saklamak isterseniz `.bak` olarak
   yedekleyin.
4. **Companion'ı açın ve skini kurun.** Kurulu skin eskiyse **Install**
   (Kur) düğmesiyle güncel skin dosyalarını yerleştirin.
5. **Extras → Auto-Scan & Configure All** çalıştırın. Bu adım
   `graphics` altındaki `config.xml` kayıtlarını yeniden okur, tek sahibi
   belirler, dış klasörleri kopyalamadan bağlar ve boş kalan kategorileri
   yapılandırır. Bitene kadar bekleyin.
6. **FM27'yi açın ve önbelleği temizleyin:**
   **Tercihler → Sıfırla → Önbelleği temizle**
   (İngilizce: Preferences → Reset → Clear Cache).
7. **Skini yeniden yükleyin:**
   **Tercihler → Arayüz → Skini yeniden yükle**
   (FM27'de ayrıca **Ayrıntılı → Ses ve Görseller → Skini yeniden yükle**
   bulunur). Gerekirse oyunu bir kez kapatıp açın.
8. **Kontrol edin:** Kulüp Genel Bakış'taki stadyum/şehir kartları, Portal
   FEA TV ve takvim/fikstür ekranındaki maç mekânı görselleri.

> Grafikler göründükten sonra performans için önbelleği yeniden açabilirsiniz.
> Yeni grafik ekleyeceğiniz zaman aynı 6-7. adımları tekrarlayın.

### 3. Yedekler ve Geri Alma

**Yedekler nerede?**
- `config.xml.hollyman-backup`: Companion'ın değiştirdiği her `config.xml`'in
  yanında, orijinal metin.
- `Hollyman Stadium Links` / `Hollyman City Links`: merkezi klasörler.
  İçlerinde `config.xml`, `team/` (hard link veya kopya), `links.tsv`
  (hangi görselin hangi paketten geldiği) ve `hm-tv-fallback.jpg` bulunur.
  Link `config.xml`'i duraklatılmışsa `config.xml.hollyman-backup`'ı da taşır.
- `Hollyman Links (moved aside)`: kaynak paketi silindiğinde tek kopyayı
  kaybetmemek için ayrılan dosyalar.
- Companion EXE yedekleri:
  `%LOCALAPPDATA%\Hollyman Skin Companion\hollyman-companion.exe.bak-...`
  (ör. `…bak-20261217n`, `…bak-20261217q`, `…bak-20261217r`).
- Companion bildirim/pop-up tercihleri WebView yerel depolamasında tutulur:
  `hollyman.announced.skins.v1` (bildirilen skinler),
  `hollyman.dismissed.update.v1` (kapatılan güncelleme sürümü),
  `hollyman.language` (arayüz dili). Sıfırlamak için ilgili anahtarı silin.
- Oyun paket yedekleri: `%LOCALAPPDATA%\Hollyman Skin Companion\backups\<platform>\`
  içinde SHA-256 adıyla; hangi dosyanın hangi yedeğe ait olduğu
  `state.json` içinde kayıtlıdır.

**Kısa geri alma**
1. FM27 ve Companion'ı kapatın.
2. Stadyum paketinde `config.xml.hollyman-backup` → `config.xml` olarak
   geri kopyalayın; şehir paketinde aynısını yapın.
3. Link klasörlerini yeniden sahip yapmak istiyorsanız
   `Hollyman Stadium Links\config.xml.hollyman-backup` ve
   `Hollyman City Links\config.xml.hollyman-backup` dosyalarını
   `config.xml` olarak geri kopyalayın.
4. Dış klasör kaydını kaldırmak için `state.json` içindeki
   `externalStadiumDirs` / `externalCityDirs` girdilerini silin.
5. Companion'ı eski sürüme almak için ilgili
   `hollyman-companion.exe.bak-...` dosyasını
   `%LOCALAPPDATA%\Hollyman Skin Companion\hollyman-companion.exe` üzerine
   kopyalayın.
6. FM27'yi açıp **Önbelleği temizle → Skini yeniden yükle** adımlarını
   tekrarlayın.

**Korunan yapılar (her sürümde aynı):** FEA TV yerleşimi, `.hm-*` / `#hm-*`
seçici izolasyonu, `museum.uss`, `hm-font.uss` ve font yapısı, açılış
hızlandırma yaması/yedekleri, `dist/hm-quick-advance.before-match-face.json`
ve mevcut exe yedekleri.

---

## Sonraki Sürümler İçin Şablon

Yeni sürümde bu blok kopyalanır, tarih ve sürüm yazılır, üç başlık doldurulur:

```markdown
## <sürüm> - <YYYY-MM-DD>

### 1. Yeni Güncellemeler
- ...

### 2. Daha Önce Yükleyenler Nasıl Güncellemeli?
- FM27 ve Companion'ı kapatın
- Yeni skin/Companion dosyalarını yerleştirin
- Extras → Auto-Scan & Configure All
- FM27: Tercihler → Sıfırla → Önbelleği temizle
- FM27: Arayüz → Skini yeniden yükle

### 3. Yedekler ve Geri Alma
- Değişen yedekler ve kısa geri alma adımları
```
