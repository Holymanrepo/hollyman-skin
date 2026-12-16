import { useMemo, useState } from "react";
import { Badge, Button, Card, CheckIcon, FolderIcon, Notice } from "../components/ui";
import { useI18n } from "../i18n";
import { getClubLogo, getLeagueLogo } from "../lib/logos";
import type { LeagueId, ThemeVariant, VariantCategory, VariantStatus } from "../lib/types";

interface ThemesProps {
  status: VariantStatus | null;
  applying: string | null;
  onApply: (variant: ThemeVariant) => void;
  onInstallSkin: () => void;
}

const LEAGUE_ORDER: Array<{ id: LeagueId; accent: string; code: string }> = [
  { id: "bundesliga", accent: "#d20515", code: "DE" },
  { id: "premier-league", accent: "#8b5cf6", code: "EN" },
  { id: "serie-a", accent: "#0284c7", code: "IT" },
  { id: "la-liga", accent: "#ff4b44", code: "ES" },
  { id: "super-lig", accent: "#e30a17", code: "TR" },
  { id: "primeira-liga", accent: "#009c3b", code: "PT" },
  { id: "brasileirao", accent: "#16a34a", code: "BR" },
];

type Filter = "all" | VariantCategory;

export function Themes({ status, applying, onApply, onInstallSkin }: ThemesProps) {
  const { t } = useI18n();
  const [filter, setFilter] = useState<Filter>("all");
  const [selectedLeague, setSelectedLeague] = useState<LeagueId | null>(null);
  const [query, setQuery] = useState("");

  const variants = status?.variants ?? [];
  const activeSlug = status?.active ?? "hollyman-crown-gold";
  const skinInstalled = status?.skinInstalled ?? false;
  const searching = query.trim().length > 0;

  const leagueBuckets = useMemo(() => {
    return LEAGUE_ORDER.map((meta) => {
      const clubs = variants.filter((v) => v.league === meta.id);
      return {
        ...meta,
        label: t.themes.leagues[meta.id],
        clubs,
      };
    });
  }, [variants, t.themes.leagues]);

  const filtered = useMemo(() => {
    const q = query.trim().toLowerCase();
    return variants.filter((v) => {
      if (q) {
        const leagueName = v.league ? t.themes.leagues[v.league].toLowerCase() : "";
        return (
          v.name.toLowerCase().includes(q) ||
          v.subtitle.toLowerCase().includes(q) ||
          v.slug.includes(q) ||
          leagueName.includes(q)
        );
      }
      if (filter === "club") {
        if (v.category !== "club") return false;
        if (selectedLeague && v.league !== selectedLeague) return false;
        return true;
      }
      if (filter !== "all" && v.category !== filter) return false;
      return true;
    });
  }, [variants, filter, selectedLeague, query, t.themes.leagues]);

  const filters: Array<{ id: Filter; label: string }> = [
    { id: "all", label: t.themes.filters.all },
    { id: "signature", label: t.themes.filters.signature },
    { id: "club", label: t.themes.filters.club },
    { id: "special", label: t.themes.filters.special },
  ];

  const showLeagueFolders = filter === "club" && !searching && selectedLeague === null;
  const showLeagueSubTabs = filter === "club" && !searching;

  const handleFilterClick = (id: Filter) => {
    setFilter(id);
    if (id !== "club") {
      setSelectedLeague(null);
    } else if (filter === "club") {
      // Clicking "Leagues" again returns to the 6 league folders overview.
      setSelectedLeague(null);
    }
  };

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
                    onClick={() => handleFilterClick(item.id)}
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

        {/* League Sub-Tab Bar (visible whenever "Leagues" tab is active) */}
        {showLeagueSubTabs && (
          <div className="mt-5 flex flex-wrap items-center gap-2" role="tablist" aria-label={t.themes.leagueLabel}>
            <button
              type="button"
              role="tab"
              aria-selected={selectedLeague === null}
              onClick={() => setSelectedLeague(null)}
              className={`inline-flex items-center gap-1.5 rounded-full border px-3 py-1.5 text-[12px] font-medium transition-colors ${
                selectedLeague === null
                  ? "border-primary bg-primary text-on-primary"
                  : "border-line bg-surface text-text-soft hover:border-line-strong hover:text-text"
              }`}
            >
              <FolderIcon />
              <span>{t.themes.backToLeagues}</span>
            </button>
            {leagueBuckets.map((league) => {
              const active = selectedLeague === league.id;
              const leagueLogo = getLeagueLogo(league.id);
              return (
                <button
                  key={league.id}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  onClick={() => setSelectedLeague(league.id)}
                  className={`inline-flex items-center gap-2 rounded-full border px-3 py-1.5 text-[12px] font-medium transition-colors ${
                    active
                      ? "border-primary bg-primary/15 text-text ring-1 ring-primary/40"
                      : "border-line bg-surface text-text-soft hover:border-line-strong hover:text-text"
                  }`}
                >
                  {leagueLogo ? (
                    <img
                      src={leagueLogo}
                      alt=""
                      aria-hidden
                      draggable={false}
                      className="h-4 w-4 shrink-0 object-contain"
                    />
                  ) : (
                    <span className="h-2 w-2 rounded-full" style={{ backgroundColor: league.accent }} aria-hidden />
                  )}
                  <span>{league.label}</span>
                  <span className="rounded-full bg-surface-raised px-1.5 py-0.5 text-[10px] font-semibold text-text-faint">
                    {league.clubs.length}
                  </span>
                </button>
              );
            })}
          </div>
        )}

        {/* League Folders Grid (click any league folder to open its club skins) */}
        {showLeagueFolders ? (
          <div className="mt-5">
            <p className="text-[13px] text-text-soft">{t.themes.selectLeagueHint}</p>
            <div className="mt-3 grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
              {leagueBuckets.map((league) => {
                const hasActiveClub = league.clubs.some((c) => c.slug === activeSlug);
                const leagueLogo = getLeagueLogo(league.id);
                return (
                  <button
                    key={league.id}
                    type="button"
                    onClick={() => setSelectedLeague(league.id)}
                    className={`group flex flex-col justify-between rounded-card border bg-surface p-5 text-left transition-all duration-150 hover:bg-surface-raised ${
                      hasActiveClub
                        ? "border-primary/70 ring-1 ring-primary/30"
                        : "border-line hover:border-primary/60"
                    }`}
                  >
                    <div>
                      <div className="flex items-center justify-between gap-2">
                        <div className="flex items-center gap-3">
                          <span
                            className="flex h-11 w-11 shrink-0 items-center justify-center rounded-[10px] border border-white/10 p-1.5"
                            style={{ backgroundColor: `${league.accent}1f`, color: league.accent }}
                            aria-hidden
                          >
                            {leagueLogo ? (
                              <img
                                src={leagueLogo}
                                alt=""
                                draggable={false}
                                className="h-full w-full object-contain drop-shadow-[0_1px_4px_rgba(0,0,0,0.45)]"
                              />
                            ) : (
                              <FolderIcon />
                            )}
                          </span>
                          <div>
                            <h2 className="text-[16px] font-semibold leading-tight text-text group-hover:text-primary transition-colors">
                              {league.label}
                            </h2>
                            <p className="mt-0.5 text-[12px] text-text-soft">
                              {t.themes.clubCount(league.clubs.length)}
                            </p>
                          </div>
                        </div>
                        <span className="rounded-md border border-line bg-surface-raised px-2 py-0.5 text-[11px] font-semibold tracking-wider text-text-faint">
                          {league.code}
                        </span>
                      </div>

                      {/* Club palette & crest preview chips inside this league folder */}
                      <div className="mt-4 flex flex-wrap items-center gap-1.5">
                        {league.clubs.slice(0, 6).map((club) => {
                          const clubLogo = getClubLogo(club.slug);
                          return (
                            <span
                              key={club.slug}
                              className="inline-flex items-center gap-1.5 rounded-full border border-line bg-surface-raised px-2 py-0.5 text-[11px] text-text-soft"
                            >
                              {clubLogo ? (
                                <img
                                  src={clubLogo}
                                  alt=""
                                  aria-hidden
                                  draggable={false}
                                  className="h-3.5 w-3.5 shrink-0 object-contain"
                                />
                              ) : (
                                <span
                                  className="h-2 w-2 rounded-full"
                                  style={{ backgroundColor: club.primary }}
                                  aria-hidden
                                />
                              )}
                              {club.name}
                            </span>
                          );
                        })}
                        {league.clubs.length > 6 && (
                          <span className="rounded-full bg-fill px-2 py-0.5 text-[11px] font-medium text-text-faint">
                            +{league.clubs.length - 6}
                          </span>
                        )}
                      </div>
                    </div>

                    <div
                      className="mt-4 h-1 w-full rounded-full opacity-75 transition-opacity group-hover:opacity-100"
                      style={{ background: `linear-gradient(90deg, ${league.accent} 0%, transparent 100%)` }}
                      aria-hidden
                    />
                  </button>
                );
              })}
            </div>
          </div>
        ) : (
          <div className="mt-6 grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
            {filtered.map((variant) => {
              const isActive = variant.slug === activeSlug;
              const isBusy = applying === variant.slug;
              const clubLogo = variant.category === "club" ? getClubLogo(variant.slug) : undefined;
              const leagueLogo = variant.league ? getLeagueLogo(variant.league) : undefined;
              const badgeLabel = variant.league
                ? t.themes.leagues[variant.league]
                : t.themes.filters[variant.category];
              return (
                <Card
                  key={variant.slug}
                  className={`flex flex-col justify-between border transition-colors duration-150 ${
                    isActive ? "border-primary/70 ring-1 ring-primary/30" : "border-line hover:border-line-strong"
                  }`}
                >
                  <div>
                    {/* Live FM27 mini UI preview strip + distortion-free club crest */}
                    <div
                      className="relative mb-3.5 flex h-16 items-center gap-3 overflow-hidden rounded-[10px] border border-white/10 px-3 py-2.5"
                      style={{
                        background: `linear-gradient(135deg, ${variant.bgDark} 0%, ${variant.surface} 55%, ${variant.surfaceRaised} 100%)`,
                      }}
                    >
                      {clubLogo && (
                        <div className="flex h-11 w-11 shrink-0 items-center justify-center rounded-[8px] bg-black/25 p-1 ring-1 ring-white/10">
                          <img
                            src={clubLogo}
                            alt=""
                            aria-hidden
                            draggable={false}
                            className="h-full w-full object-contain drop-shadow-[0_2px_6px_rgba(0,0,0,0.55)]"
                          />
                        </div>
                      )}
                      <div className="flex min-w-0 flex-1 flex-col justify-between self-stretch">
                        <div className="flex items-center justify-between gap-2">
                          <span
                            className="inline-block h-2.5 w-14 rounded-full"
                            style={{ backgroundColor: variant.primary }}
                          />
                          <span
                            className="inline-block h-4 shrink-0 rounded px-1.5 text-[10px] font-bold leading-4"
                            style={{ backgroundColor: variant.primary, color: variant.onPrimary }}
                          >
                            FM27
                          </span>
                        </div>
                        <div className="flex items-center gap-1.5">
                          <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.primary }} title="Primary" />
                          <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.secondary }} title="Secondary" />
                          <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.keyAttr }} title="Key attribute" />
                          <span className="h-2.5 w-2.5 rounded-full" style={{ backgroundColor: variant.prefAttr }} title="Preferable attribute" />
                          <span className="ml-auto h-2 w-9 rounded-full bg-white/15" />
                        </div>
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
                    <span className="inline-flex min-w-0 items-center gap-1.5 text-[11px] font-medium uppercase tracking-wide text-text-faint">
                      {leagueLogo && (
                        <img
                          src={leagueLogo}
                          alt=""
                          aria-hidden
                          draggable={false}
                          className="h-3.5 w-3.5 shrink-0 object-contain"
                        />
                      )}
                      <span className="truncate">{badgeLabel}</span>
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
        )}

        <p className="mt-5 text-[12px] text-text-faint">{t.themes.reloadHint}</p>
      </div>
    </div>
  );
}
