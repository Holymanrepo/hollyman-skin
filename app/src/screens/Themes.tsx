import { useMemo, useState } from "react";
import { Badge, Button, Card, CheckIcon, Notice } from "../components/ui";
import { useI18n } from "../i18n";
import type { ThemeVariant, VariantCategory, VariantStatus } from "../lib/types";

interface ThemesProps {
  status: VariantStatus | null;
  applying: string | null;
  onApply: (variant: ThemeVariant) => void;
  onInstallSkin: () => void;
}

type Filter = "all" | VariantCategory;

export function Themes({ status, applying, onApply, onInstallSkin }: ThemesProps) {
  const { t } = useI18n();
  const [filter, setFilter] = useState<Filter>("all");
  const [query, setQuery] = useState("");

  const variants = status?.variants ?? [];
  const activeSlug = status?.active ?? "hollyman-crown-gold";
  const skinInstalled = status?.skinInstalled ?? false;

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
    <div className="scroll-area min-h-0 flex-1 px-10 py-8">
      <div className="mx-auto max-w-[880px]">
        <div className="flex flex-wrap items-end justify-between gap-4">
          <div>
            <h1 className="title">{t.themes.title}</h1>
            <p className="mt-1 text-text-soft">{t.themes.subtitle}</p>
          </div>

          <div className="flex flex-wrap items-center gap-2">
            <div className="flex rounded-button bg-surface p-1" role="tablist" aria-label={t.themes.filterLabel}>
              {filters.map((item) => {
                const selected = filter === item.id;
                return (
                  <button
                    key={item.id}
                    type="button"
                    role="tab"
                    aria-selected={selected}
                    onClick={() => setFilter(item.id)}
                    className={`rounded-[7px] px-3 py-1.5 text-[12px] font-medium transition-colors ${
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
              className="h-9 w-48 rounded-button border border-line bg-surface px-3 text-[13px] text-text placeholder:text-text-faint focus:border-primary focus:outline-none"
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

        <div className="mt-6 grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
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
