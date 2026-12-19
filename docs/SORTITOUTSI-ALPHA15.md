# Hollyman Skin 2.0.0-alpha.15

Hollyman Skin 2.0.0-alpha.15 is now available. This release makes graphics setup fully manual and predictable: you choose each stadium or city `config.xml` yourself, nothing is scanned in the background, and an uninstall can put your graphics configs back.

## What's new

- **Four independent graphics slots:** Stadium Backgrounds, Stadium Insides, City Pictures and Trophies. Each one is opened only when you choose a folder or config for it.
- **Config-only selection for stadium and city:** the Stadium and City cards take a `config.xml` (the trophy card keeps its folder picker). No ZIP or folder picker for those three slots.
- **Your own packs stay yours.** Companion reads the config you point it at, keeps the original as `config.xml.hollyman-backup`, and never moves or deletes your photo folders.
- **External link roots:** stadium and city link output is stored under `%LocalAppData%\HollymanSkin\<version>\links\...`, outside FM's `graphics` folder. FM27 cannot read that folder directly, so the card shows a clear fallback warning instead of pretending to be ready.
- **Old version leftovers are cleaned up:** old Companion EXE backups (the newest one stays), old link archives and stale `Hollyman * Links` folders. Your graphics packs, the active skin and current bundle backups are never removed.
- **Safer uninstall:** before restoring graphics, Companion takes a snapshot under `%LocalAppData%\HollymanSkin\snapshots\`. It restores `config.xml.hollyman-backup` first, then a verified recovery config, and only then strips Hollyman's own `hm*` lines. If a restore would leave missing image references, it rolls back and reports the error instead of leaving a half-restored folder.
- **Recovery config support:** if you kept an original pack config, choose it with "Choose recovery config". It is used only when no Hollyman backup exists. `links\*\restored` is never treated as an original source.

## Installing

1. Close Football Manager 27 and Hollyman Skin Companion.
2. Download the 2.0.0-alpha.15 Companion (setup or portable) from GitHub Releases.
3. Install it over the old version, or replace the portable EXE. Keep the old EXE as a `.bak` if you want to roll back.
4. Open Companion, press **Install**, and choose each graphics slot yourself.
5. In FM27: **Preferences → Reset → Clear Cache**, then **Interface → Reload Skin**.

Windows: FM27 27.2.1 on Windows 10/11. macOS: universal DMG (Intel and Apple Silicon).

## Troubleshooting

- **Black or empty stadium/city cards:** check that the skin's stadium/city wrappers are visible, that no second pack maps the same channel (`conflicting pack(s)`), and that the selected config path is the real pack config.
- **"FM27 cannot read this folder":** that is the external link-root warning. FM27 only loads configs from its own `graphics` folder; keep the photo pack inside `graphics` if you want in-game photos.
- **Order matters:** Clear Cache first, then Reload Skin (restart FM once if needed).
- **When to choose a recovery config:** when you still have the original pack config and there is no `config.xml.hollyman-backup`.
- **Old file names are not coming back:** expected when the old renames were made without a rename log. Companion restores the config but reports "legacy renames not reverted" instead of guessing.
- **Sending a report:** Companion logs live in `%LOCALAPPDATA%\Hollyman Skin Companion\logs\companion.log`; include the last lines and the slot report.

## Known limitations

- Images that cannot be matched are reported as `unresolved`; they are never invented.
- There is no automatic scanning: every slot is a user choice.
- External link roots are storage archives, not something FM27 can read.
- Trophies that FM does not map to a competition stay unmatched and are counted.

## Links

- GitHub release: https://github.com/Holymanrepo/hollyman-skin/releases/tag/app-v2.0.0-alpha.15
- sortitoutsi thread: _placeholder_

---

## Türkçe özet

Hollyman Skin 2.0.0-alpha.15 yayında. Grafik kurulumu artık tamamen manuel: 4 bağımsız slot (stadyum dış, stadyum iç, şehir, kupa) yalnızca sen seçtiğinde açılır; stadyum ve şehir için yalnızca `config.xml` seçilir. Dış link kökleri FM'nin `graphics` klasörü dışında tutulur ve FM27 okuyamadığı için kartta net bir uyarı gösterilir. Eski sürüm kalıntıları temizlenir. Uninstall öncesi anlık görüntü alınır; config'ler öncelik sırasıyla geri yüklenir (Hollyman yedeği → doğrulanmış kurtarma config'i → yalnızca hm* satırları). Rename günlüğü yoksa config döner ama dosya adları geri alınmaz; bu durum açıkça raporlanır.
