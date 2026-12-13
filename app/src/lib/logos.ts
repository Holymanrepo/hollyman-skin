import type { LeagueId } from "./types";

const leagueModules = import.meta.glob<string>("../assets/logos/leagues/*.png", {
  eager: true,
  import: "default",
});

const clubModules = import.meta.glob<string>("../assets/logos/clubs/*.png", {
  eager: true,
  import: "default",
});

function indexByBasename(modules: Record<string, string>): Record<string, string> {
  const map: Record<string, string> = {};
  for (const [path, url] of Object.entries(modules)) {
    const file = path.split("/").pop() ?? "";
    const stem = file.replace(/\.png$/i, "");
    if (stem) map[stem] = url;
  }
  return map;
}

const LEAGUE_LOGOS = indexByBasename(leagueModules);
const CLUB_LOGOS = indexByBasename(clubModules);

export function getLeagueLogo(league: LeagueId): string | undefined {
  return LEAGUE_LOGOS[league];
}

export function getClubLogo(slug: string): string | undefined {
  return CLUB_LOGOS[slug];
}
