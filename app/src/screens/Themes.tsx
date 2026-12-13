import { useMemo, useState } from "react";
import { Badge, Button, Card, CheckIcon, Notice } from "../components/ui";
import { useI18n } from "../i18n";
import type { ThemeVariant, VariantCategory, VariantStatus } from "../lib/types";

interface ThemesProps {
  status: VariantStatus | null;
  applying: string | null;
  applyingPitch: string | null;
  onApply: (variant: ThemeVariant) => void;
  onApplyPitch: (pitch: string) => void;
  onInstallSkin: () => void;
}

const PITCH_PRESETS: Array<{ id: string; tr: string; en: string; swatch: string }> = [
  { id: "fm-default", tr: "FM Varsayılanı", en: "FM Default", swatch: "linear-gradient(135deg, #0c172b 0%, #152542 100%)" },
  { id: "pitch-1", tr: "1 · Zümrüt Yatay", en: "1 · Emerald Stripes", swatch: "repeating-linear-gradient(0deg, #143821 0 10px, #1b4629 10px 20px)" },
  { id: "pitch-2", tr: "2 · Klasik Dikey", en: "2 · Classic Vertical", swatch: "repeating-linear-gradient(90deg, #184226 0 12px, #20522f 12px 24px)" },
  { id: "pitch-3", tr: "3 · Premier Dama", en: "3 · Premier Checkered", swatch: "conic-gradient(#163e24 90deg, #1f4f2e 90deg 180deg, #163e24 180deg 270deg, #1f4f2e 270deg) 0 0 / 16px 16px" },
  { id: "pitch-4", tr: "4 · Gece Işığı", en: "4 · Night Floodlight", swatch: "radial-gradient(circle at 50% 45%, #235c38 0%, #0e2a1a 78%)" },
  { id: "pitch-5", tr: "5 · Yaz Stadyumu", en: "5 · Summer Stadium", swatch: "repeating-linear-gradient(0deg, #20542c 0 9px, #296235 9px 18px)" },
  { id: "pitch-6", tr: "6 · Avrupa Çapraz", en: "6 · European Diagonal", swatch: "repeating-linear-gradient(135deg, #133a24 0 10px, #1c4a2e 10px 20px)" },
  { id: "pitch-7", tr: "7 · Taktik Tahtası", en: "7 · Tactical Board", swatch: "linear-gradient(180deg, #122e20 0%, #0d2318 100%)" },
];

type Filter = "all" | VariantCategory;

export function Themes({ status, applying, applyingPitch, onApply, onApplyPitch, onInstallSkin }: ThemesProps) {
  const { t, lang } = useI18n();
  const [filter, setFilter] = useState<Filter>("all");
  const [query, setQuery] = useState("");

  const variants = status?.variants ?? [];
  const activeSlug = status?.active ?? "hollyman-crown-gold";
  const activePitch = status?.activePitch ?? "pitch-1";
  const skinInstalled = status?.skinInstalled ?? false;
  const isTr = lang === "tr";

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return variants.filter((v) => {
      if (filter !== "all" && v.category !== filter) return false;
      if (!q) return true;
      return v.name.toLowerCase().includes(q) || v.subtitle.toLowerCase().includes(q) || v.slug.includes(q);
    });
  }, [variants, filter, query]);

  const filters: Array<{ id: Filter; label: string }> = [
    { id: "all", label: t.themes.filters.all },
    { id: "signature", label: t.themes.filters.signature },
    { id: "club", label: t.themes.filters.club },
    { id: "special", label: t.themes.filters.special },
  ];

  return (
    <div className="scroll-area min-h-0 flex-1 px-5 py-6 sm:px-8 md:px-10 md:py-8">
      <div className="mx-auto max-w-[1160px]">
        <div className="flex flex-wrap items-end justify-between gap-4">
          <div className="min-w-0">
            <h1 className="title">{t.themes.title}</h1>
            <p className="mt-1 text-text-soft">{t.themes.subtitle}</p>
          </div>

          <div className="flex w-full flex-wrap items-center gap-2 sm:w-auto">
            <div className="flex flex-wrap rounded-button bg-surface p-1" role="tablist" aria-label={t.themes.filterLabel}>
              {filters.map((item) => {
                const selected = filter === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    role="tab"
                    aria-selected={selected}
                    onClick={() => setFilter(item.id)}
                    className={`rounded-[7px] px-2.5 py-1.5 text-[12px] font-medium transition-colors sm:px-3 ${
                      selected ? "bg-primary text-on-primary" : "text-text-soft hover:text-text"
                    }`}
                  >
                    {item.label}
                  </button>
                );
              })}
            </div>

            <input
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t.themes.searchPlaceholder}
              aria-label={t.themes.searchPlaceholder}
              className="h-9 w-full rounded-button border border-line bg-surface px-3 text-[13px] text-text placeholder:text-text-faint focus:border-primary focus:outline-none sm:w-48"
            />
          </div>
        </div>

        {!skinInstalled && (
          <Notice
            tone="info"
            title={t.themes.notInstalledTitle}
            className="mt-5"
            actions={
              <Button size="sm" variant="primary" onClick={onInstallSkin}>
                {t.themes.installFirst}
              </Button>
            }
          >
            {t.themes.notInstalledBody}
          </Notice>
        )}

        {/* Default Tactics Pitch selector (persistent across FM27 launches without BepInEx) */}
        <Card className="mt-5 border border-line">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h2 className="text-[14px] font-semibold text-text">
                {isTr ? "Varsayılan Taktik Sahası (FM + 7 Çim)" : "Default Tactics Pitch (FM + 7 Grass Styles)"}
              </h2>
              <p className="mt-0.5 text-[12px] text-text-soft">
                {isTr
                  ? "FM27 açıldığında seçili çim otomatik yüklenir; istediğin zaman buradan 8 farklı saha stili arasında tek tıkla geçiş yapabilirsin."
                  : "Loads automatically on FM27 startup; switch anytime between all 8 pitch styles with one click here."}
              </p>
            </div>
          </div>
          <div className="mt-3 grid grid-cols-2 gap-2 sm:grid-cols-4">
            {PITCH_PRESETS.map((p) => {
              const selected = activePitch === p.id;
              const busy = applyingPitch === p.id;
              return (
                <button
                  key={p.id}
                  type="button"
                  disabled={busy}
                  onClick={() => onApplyPitch(p.id)}
                  className={`flex flex-col rounded-[9px] border p-2 text-left transition-colors ${
                    selected
                      ? "border-primary bg-primary/10 ring-1 ring-primary/40"
                      : "border-line bg-surface hover:border-line-strong"
                  }`}
                >
                  <div
                    className="h-9 w-full rounded-[6px] border border-white/15"
                    style={{ background: p.swatch }}
                  />
                  <div className="mt-1.5 flex items-center justify-between gap-1">
                    <span className="truncate text-[11px] font-medium text-text">{isTr ? p.tr : p.en}</span>
                    {selected && <span className="h-1.5 w-1.5 shrink-0 rounded-full bg-primary" />}
                  </div>
                </button>
              );
            })}
          </div>
        </Card>

        <div className="mt-6 grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
          {filtered.map((variant) => {
            const isActive = variant.slug === activeSlug;
            const isBusy = applying === variant.slug;
            return (
              <Card
                key={variant.slug}
                className={`flex flex-col justify-between border transition-colors duration-150 ${
                  isActive ? "border-primary/70 ring-1 ring-primary/30" : "border-line hover:border-line-strong"
                }`}
              >
                <div>
                  {/* Live FM27 mini UI preview strip */}
                  <div
                    className="relative mb-3.5 h-16 overflow-hidden rounded-[10px] border border-white/10 p-2.5"
                    style={{
                      background: `linear-gradient(135deg, ${variant.bgDark} 0%, ${variant.surface} 55%, ${variant.surfaceRaised} 100%)`,
                    }}
                  >
                    <div className="flex items-center justify-between">
                      <span
                        className="inline-block h-2.5 w-16 rounded-full"
                        style={{ backgroundColor: variant.primary }}
                      />
                      <span
                        className="inline-block h-4 rounded px-1.5 text-[10px] font-bold leading-4"
                        style={{ backgroundColor: variant.primary, color: variant.onPrimary }}
                      >
                        FM27
                      </span>
                    </div>
                    <div className="mt-3 flex items-center gap-1.5">
                      <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.primary }} title="Primary" />
                      <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.secondary }} title="Secondary" />
                      <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.keyAttr }} title="Key attribute" />
                      <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.prefAttr }} title="Preferable attribute" />
                      <span className="ml-auto h-2 w-10 rounded-full bg-white/15" />
                    </div>
                  </div>

                  <div className="flex items-start justify-between gap-2">
                    <h2 className="text-[15px] font-semibold leading-tight text-text">{variant.name}</h2>
                    {isActive && (
                      <Badge className="bg-primary/20 text-primary">
                        {t.themes.active}
                      </Badge>
                    )}
                  </div>
                  <p className="mt-1 text-[12px] text-text-soft">{variant.subtitle}</p>
                </div>

                <div className="mt-4 flex items-center justify-between gap-2 border-t border-line pt-3">
                  <span className="text-[11px] font-medium uppercase tracking-wide text-text-faint">
                    {t.themes.filters[variant.category]}
                  </span>
                  <Button
                    size="sm"
                    variant={isActive ? "secondary" : "primary"}
                    disabled={isBusy}
                    onClick={() => onApply(variant)}
                  >
                    {isActive ? (
                      <>
                        <CheckIcon />
                        {t.themes.applied}
                      </>
                    ) : isBusy ? (
                      t.themes.applying
                    ) : (
                      t.themes.apply
                    )}
                  </Button>
                </div>
              </Card>
            );
          })}
        </div>

        <p className="mt-5 text-[12px] text-text-faint">{t.themes.reloadHint}</p>
      </div>
    </div>
  );
}
