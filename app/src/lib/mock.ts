import type { Api } from "./api";
import { BRAND } from "./brand";
import type {
  CleanupReport,
  FixtureArtStatus,
  FontStatus,
  GraphicsSlotKind,
  GraphicsSlotStatus,
  HomeState,
  Progress,
  QuickAdvanceStatus,
  Snapshot,
  StartupBoostStatus,
  StadiumFolder,
  StadiumStatus,
  ThemeVariant,
  TrophyFolder,
  TrophyStatus,
  VariantStatus,
} from "./types";

let mockStartup: StartupBoostStatus = {
  supported: true,
  installed: false,
  canRestore: false,
  detail: null,
};

let mockFont: FontStatus = {
  active: "BarlowCondensed-Bold.ttf",
  available: [
    { file: "BarlowCondensed-Bold.ttf", label: "Barlow Condensed Bold" },
    { file: "Anton-Regular.ttf", label: "Anton Regular" },
    { file: "Rajdhani-Bold.ttf", label: "Rajdhani Bold" },
  ],
};

const MOCK_VARIANTS: ThemeVariant[] = [
  {
    "slug": "hollyman-crown-gold",
    "name": "Hollyman Crown Gold",
    "subtitle": "Deep Navy & Crown Gold — X: Holyymann3",
    "category": "signature",
    "league": null,
    "bgDark": "#040914",
    "bg": "#060e1f",
    "surfaceDark": "#0a152b",
    "surface": "#0d1b35",
    "surfaceRaised": "#142544",
    "surfaceLight": "#1c3157",
    "surfaceHover": "#253e6b",
    "primary": "#ffc800",
    "secondary": "#ffffff",
    "onPrimary": "#060e1f",
    "keyAttr": "#ffc800",
    "prefAttr": "#38bdf8"
  },
  {
    "slug": "frankenstein-fenerbahce",
    "name": "Frankenstein — Fenerbahçe",
    "subtitle": "Midnight Navy, White & Electric Yellow + Stadium",
    "category": "signature",
    "league": null,
    "bgDark": "#04091a",
    "bg": "#07102b",
    "surfaceDark": "#0c1840",
    "surface": "#112359",
    "surfaceRaised": "#183178",
    "surfaceLight": "#21429e",
    "surfaceHover": "#2b54c4",
    "primary": "#ffd400",
    "secondary": "#ffffff",
    "onPrimary": "#050c21",
    "keyAttr": "#ffd400",
    "prefAttr": "#ffffff"
  },
  {
    "slug": "gtavi-vice-sunset",
    "name": "GTA VI Vice Sunset",
    "subtitle": "Neon Magenta & Sunset Gold",
    "category": "special",
    "league": null,
    "bgDark": "#07031a",
    "bg": "#0c0626",
    "surfaceDark": "#130b36",
    "surface": "#1b1147",
    "surfaceRaised": "#271a61",
    "surfaceLight": "#362580",
    "surfaceHover": "#4732a3",
    "primary": "#ff4fa8",
    "secondary": "#ffd13b",
    "onPrimary": "#07041a",
    "keyAttr": "#ffd13b",
    "prefAttr": "#2ee6e6"
  },
  {
    "slug": "gtavi-vice-cyan",
    "name": "GTA VI Midnight Cyan",
    "subtitle": "Vice Turquoise & Deep Indigo",
    "category": "special",
    "league": null,
    "bgDark": "#040814",
    "bg": "#071024",
    "surfaceDark": "#0c1936",
    "surface": "#12244a",
    "surfaceRaised": "#1a3363",
    "surfaceLight": "#234682",
    "surfaceHover": "#2e5ba3",
    "primary": "#2ee6e6",
    "secondary": "#ff4fa8",
    "onPrimary": "#060918",
    "keyAttr": "#2ee6e6",
    "prefAttr": "#ffd13b"
  },
  {
    "slug": "pitch-emerald",
    "name": "Pitch Emerald",
    "subtitle": "Tactical Floodlight Green & Gold",
    "category": "special",
    "league": null,
    "bgDark": "#04100b",
    "bg": "#071c14",
    "surfaceDark": "#0c2b1f",
    "surface": "#123d2c",
    "surfaceRaised": "#1a523c",
    "surfaceLight": "#236b4e",
    "surfaceHover": "#2e8763",
    "primary": "#22c55e",
    "secondary": "#facc15",
    "onPrimary": "#040d0a",
    "keyAttr": "#22c55e",
    "prefAttr": "#facc15"
  },
  {
    "slug": "fenerbahce-kadikoy",
    "name": "Fenerbahçe 120. Yıl",
    "subtitle": "1907–2027 • Chobani Stadyumu & Yellow Navy",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#040814",
    "bg": "#070f26",
    "surfaceDark": "#0b1638",
    "surface": "#11214f",
    "surfaceRaised": "#182e6b",
    "surfaceLight": "#213e8c",
    "surfaceHover": "#2c50b0",
    "primary": "#ffd100",
    "secondary": "#3b82f6",
    "onPrimary": "#060c1f",
    "keyAttr": "#ffd100",
    "prefAttr": "#38bdf8"
  },
  {
    "slug": "galatasaray-aslan",
    "name": "Galatasaray",
    "subtitle": "RAMS Park • Crimson Red & Imperial Gold",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#140407",
    "bg": "#1f080d",
    "surfaceDark": "#2b0d14",
    "surface": "#38121b",
    "surfaceRaised": "#4a1925",
    "surfaceLight": "#612231",
    "surfaceHover": "#782b3d",
    "primary": "#fdb912",
    "secondary": "#dc2626",
    "onPrimary": "#17070a",
    "keyAttr": "#fdb912",
    "prefAttr": "#fb7185"
  },
  {
    "slug": "besiktas-kartal",
    "name": "Beşiktaş Kara Kartal",
    "subtitle": "Tüpraş Stadyumu • Black, White & Crimson",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#060709",
    "bg": "#0b0d12",
    "surfaceDark": "#12151c",
    "surface": "#191e26",
    "surfaceRaised": "#232934",
    "surfaceLight": "#2f3745",
    "surfaceHover": "#3c4657",
    "primary": "#f4f4f5",
    "secondary": "#e11d48",
    "onPrimary": "#0a0c10",
    "keyAttr": "#f4f4f5",
    "prefAttr": "#fb7185"
  },
  {
    "slug": "trabzonspor-firtina",
    "name": "Trabzonspor",
    "subtitle": "Papara Park • Claret Burgundy & Black Sea Blue",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#12050f",
    "bg": "#1c0918",
    "surfaceDark": "#280f23",
    "surface": "#36152f",
    "surfaceRaised": "#471d3e",
    "surfaceLight": "#5c2750",
    "surfaceHover": "#733264",
    "primary": "#38bdf8",
    "secondary": "#e11d48",
    "onPrimary": "#0c1420",
    "keyAttr": "#38bdf8",
    "prefAttr": "#f472b6"
  },
  {
    "slug": "kocaelispor",
    "name": "Kocaelispor",
    "subtitle": "Kocaeli Stadyumu • Körfez Green & Obsidian",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#040d07",
    "bg": "#07170d",
    "surfaceDark": "#0c2415",
    "surface": "#12331f",
    "surfaceRaised": "#19452a",
    "surfaceLight": "#215c38",
    "surfaceHover": "#2b7548",
    "primary": "#22c55e",
    "secondary": "#f8fafc",
    "onPrimary": "#041208",
    "keyAttr": "#22c55e",
    "prefAttr": "#86efac"
  },
  {
    "slug": "goztepe",
    "name": "Göztepe",
    "subtitle": "Gürsel Aksel Stadyumu • Legendary Yellow & Red",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#140506",
    "bg": "#21090b",
    "surfaceDark": "#2e0f12",
    "surface": "#3d1519",
    "surfaceRaised": "#521d22",
    "surfaceLight": "#69262d",
    "surfaceHover": "#803038",
    "primary": "#facc15",
    "secondary": "#ef4444",
    "onPrimary": "#140506",
    "keyAttr": "#facc15",
    "prefAttr": "#fca5a5"
  },
  {
    "slug": "konyaspor",
    "name": "Konyaspor",
    "subtitle": "Medaş Konya Stadyumu • Anatolian Green & White",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#040e09",
    "bg": "#071a11",
    "surfaceDark": "#0d291b",
    "surface": "#143b28",
    "surfaceRaised": "#1c4f36",
    "surfaceLight": "#256647",
    "surfaceHover": "#308059",
    "primary": "#34d399",
    "secondary": "#f8fafc",
    "onPrimary": "#04140c",
    "keyAttr": "#34d399",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "samsunspor",
    "name": "Samsunspor",
    "subtitle": "19 Mayıs Stadyumu • Red Lightning & White",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#140507",
    "bg": "#1f090d",
    "surfaceDark": "#2d0e14",
    "surface": "#3d141c",
    "surfaceRaised": "#521c26",
    "surfaceLight": "#692532",
    "surfaceHover": "#822f3f",
    "primary": "#ef4444",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#f87171",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "gaziantep-fk",
    "name": "Gaziantep FK",
    "subtitle": "Kalyon Stadyumu • Crimson Red & Obsidian",
    "category": "club",
    "league": "super-lig",
    "bgDark": "#110506",
    "bg": "#1a090b",
    "surfaceDark": "#260e11",
    "surface": "#341418",
    "surfaceRaised": "#471c22",
    "surfaceLight": "#5c252c",
    "surfaceHover": "#732f38",
    "primary": "#dc2626",
    "secondary": "#facc15",
    "onPrimary": "#ffffff",
    "keyAttr": "#facc15",
    "prefAttr": "#fca5a5"
  },
  {
    "slug": "liverpool-anfield",
    "name": "Liverpool",
    "subtitle": "Anfield • Crimson Red & Liverbird Gold",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#140508",
    "bg": "#1f080e",
    "surfaceDark": "#2b0d16",
    "surface": "#38121e",
    "surfaceRaised": "#4a1929",
    "surfaceLight": "#612237",
    "surfaceHover": "#782b45",
    "primary": "#f43f5e",
    "secondary": "#00c2b2",
    "onPrimary": "#ffffff",
    "keyAttr": "#00d4c2",
    "prefAttr": "#fda4af"
  },
  {
    "slug": "arsenal-emirates",
    "name": "Arsenal",
    "subtitle": "Emirates Stadium • North London Red & Gold",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#120608",
    "bg": "#1c0a0e",
    "surfaceDark": "#291016",
    "surface": "#36161e",
    "surfaceRaised": "#471e28",
    "surfaceLight": "#5e2835",
    "surfaceHover": "#753343",
    "primary": "#ef4444",
    "secondary": "#e5c158",
    "onPrimary": "#ffffff",
    "keyAttr": "#e5c158",
    "prefAttr": "#fca5a5"
  },
  {
    "slug": "mancity-etihad",
    "name": "Manchester City",
    "subtitle": "Etihad Stadium • Sky Blue & Deep Navy",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#040c17",
    "bg": "#081629",
    "surfaceDark": "#0e223d",
    "surface": "#153054",
    "surfaceRaised": "#1e4270",
    "surfaceLight": "#29568f",
    "surfaceHover": "#356cb0",
    "primary": "#6cabdd",
    "secondary": "#fbbf24",
    "onPrimary": "#07111f",
    "keyAttr": "#6cabdd",
    "prefAttr": "#fde047"
  },
  {
    "slug": "manutd-oldtrafford",
    "name": "Manchester United",
    "subtitle": "Old Trafford • Theatre Red & Devils Gold",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#140606",
    "bg": "#1f0a0a",
    "surfaceDark": "#2c1011",
    "surface": "#3a1617",
    "surfaceRaised": "#4d1e20",
    "surfaceLight": "#63282a",
    "surfaceHover": "#7a3235",
    "primary": "#e11d48",
    "secondary": "#fbe122",
    "onPrimary": "#ffffff",
    "keyAttr": "#fbe122",
    "prefAttr": "#fda4af"
  },
  {
    "slug": "chelsea-stamford",
    "name": "Chelsea",
    "subtitle": "Stamford Bridge • Royal Blue & Lion Gold",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#040a1a",
    "bg": "#07122e",
    "surfaceDark": "#0c1c45",
    "surface": "#122961",
    "surfaceRaised": "#1a3982",
    "surfaceLight": "#244ca6",
    "surfaceHover": "#3061cc",
    "primary": "#3b82f6",
    "secondary": "#f5b800",
    "onPrimary": "#ffffff",
    "keyAttr": "#f5b800",
    "prefAttr": "#93c5fd"
  },
  {
    "slug": "tottenham-lilywhite",
    "name": "Tottenham Hotspur",
    "subtitle": "Tottenham Hotspur Stadium • Lilywhite & Navy",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#050912",
    "bg": "#0a1224",
    "surfaceDark": "#111c36",
    "surface": "#19284a",
    "surfaceRaised": "#223663",
    "surfaceLight": "#2e4880",
    "surfaceHover": "#3b5ba1",
    "primary": "#e2e8f0",
    "secondary": "#38bdf8",
    "onPrimary": "#090f1d",
    "keyAttr": "#38bdf8",
    "prefAttr": "#cbd5e1"
  },
  {
    "slug": "newcastle-magpies",
    "name": "Newcastle United",
    "subtitle": "St James' Park • Monochrome & Tyne Blue",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#06080c",
    "bg": "#0c1017",
    "surfaceDark": "#141a24",
    "surface": "#1d2533",
    "surfaceRaised": "#273245",
    "surfaceLight": "#344259",
    "surfaceHover": "#425370",
    "primary": "#41b6e6",
    "secondary": "#f8fafc",
    "onPrimary": "#06080c",
    "keyAttr": "#41b6e6",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "astonvilla-claret",
    "name": "Aston Villa",
    "subtitle": "Villa Park • Claret & Sky Blue",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#120610",
    "bg": "#1c0a19",
    "surfaceDark": "#291025",
    "surface": "#361631",
    "surfaceRaised": "#471e40",
    "surfaceLight": "#5c2853",
    "surfaceHover": "#733368",
    "primary": "#95bfe5",
    "secondary": "#facc15",
    "onPrimary": "#140912",
    "keyAttr": "#95bfe5",
    "prefAttr": "#facc15"
  },
  {
    "slug": "west-ham-united",
    "name": "West Ham United",
    "subtitle": "London Stadium • Hammers Claret & Sky Blue",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#12050a",
    "bg": "#1f0912",
    "surfaceDark": "#2e0f1c",
    "surface": "#3d1626",
    "surfaceRaised": "#521e33",
    "surfaceLight": "#692842",
    "surfaceHover": "#803352",
    "primary": "#7dd3fc",
    "secondary": "#f43f5e",
    "onPrimary": "#0e1726",
    "keyAttr": "#7dd3fc",
    "prefAttr": "#fda4af"
  },
  {
    "slug": "everton-fc",
    "name": "Everton",
    "subtitle": "Hill Dickinson Stadium • Royal Blue & White",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#040a18",
    "bg": "#07132c",
    "surfaceDark": "#0c1e45",
    "surface": "#132c61",
    "surfaceRaised": "#1b3d82",
    "surfaceLight": "#2550a8",
    "surfaceHover": "#3165cf",
    "primary": "#3b82f6",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#60a5fa",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "sunderland-afc",
    "name": "Sunderland",
    "subtitle": "Stadium of Light • Wearside Red & White",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#140506",
    "bg": "#21090c",
    "surfaceDark": "#2e0e13",
    "surface": "#3e151b",
    "surfaceRaised": "#521d25",
    "surfaceLight": "#692630",
    "surfaceHover": "#82313d",
    "primary": "#ef4444",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#f87171",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "leeds-united",
    "name": "Leeds United",
    "subtitle": "Elland Road • White, Yorkshire Gold & Royal Blue",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#050a16",
    "bg": "#0a1329",
    "surfaceDark": "#101e40",
    "surface": "#182b59",
    "surfaceRaised": "#223c78",
    "surfaceLight": "#2e4e99",
    "surfaceHover": "#3c63bd",
    "primary": "#facc15",
    "secondary": "#f8fafc",
    "onPrimary": "#071024",
    "keyAttr": "#facc15",
    "prefAttr": "#60a5fa"
  },
  {
    "slug": "brighton-albion",
    "name": "Brighton & Hove Albion",
    "subtitle": "Amex Stadium • Seagulls Azure & Gold",
    "category": "club",
    "league": "premier-league",
    "bgDark": "#040b17",
    "bg": "#07152b",
    "surfaceDark": "#0d2242",
    "surface": "#14315e",
    "surfaceRaised": "#1d4380",
    "surfaceLight": "#2758a6",
    "surfaceHover": "#336ecc",
    "primary": "#38bdf8",
    "secondary": "#facc15",
    "onPrimary": "#061224",
    "keyAttr": "#38bdf8",
    "prefAttr": "#facc15"
  },
  {
    "slug": "bvb-dortmund",
    "name": "Borussia Dortmund",
    "subtitle": "Signal Iduna Park • Echte Liebe Yellow & Carbon",
    "category": "club",
    "league": "bundesliga",
    "bgDark": "#090907",
    "bg": "#12120d",
    "surfaceDark": "#1b1b14",
    "surface": "#26251b",
    "surfaceRaised": "#343325",
    "surfaceLight": "#454430",
    "surfaceHover": "#57553d",
    "primary": "#fde047",
    "secondary": "#f8fafc",
    "onPrimary": "#0d0d08",
    "keyAttr": "#fde047",
    "prefAttr": "#fbbf24"
  },
  {
    "slug": "bayern-munich",
    "name": "FC Bayern München",
    "subtitle": "Allianz Arena • Mia San Mia Red & White",
    "category": "club",
    "league": "bundesliga",
    "bgDark": "#140407",
    "bg": "#21070d",
    "surfaceDark": "#300c14",
    "surface": "#40121c",
    "surfaceRaised": "#541926",
    "surfaceLight": "#6b2132",
    "surfaceHover": "#852b3f",
    "primary": "#ef4444",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#f87171",
    "prefAttr": "#38bdf8"
  },
  {
    "slug": "vfb-stuttgart",
    "name": "VfB Stuttgart",
    "subtitle": "MHPArena • Cannstatt White & Brustring Red",
    "category": "club",
    "league": "bundesliga",
    "bgDark": "#100608",
    "bg": "#1a0b0e",
    "surfaceDark": "#261116",
    "surface": "#34181f",
    "surfaceRaised": "#45212a",
    "surfaceLight": "#592c37",
    "surfaceHover": "#703846",
    "primary": "#f8fafc",
    "secondary": "#ef4444",
    "onPrimary": "#120709",
    "keyAttr": "#f8fafc",
    "prefAttr": "#f87171"
  },
  {
    "slug": "eintracht-frankfurt",
    "name": "Eintracht Frankfurt",
    "subtitle": "Deutsche Bank Park • Adler Red, Black & White",
    "category": "club",
    "league": "bundesliga",
    "bgDark": "#0c0607",
    "bg": "#140a0c",
    "surfaceDark": "#1f1013",
    "surface": "#2b161b",
    "surfaceRaised": "#3b1f25",
    "surfaceLight": "#4f2931",
    "surfaceHover": "#63353e",
    "primary": "#e11d48",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#fb7185",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "hamburger-sv",
    "name": "Hamburger SV",
    "subtitle": "Volksparkstadion • Rothosen Blue & White",
    "category": "club",
    "league": "bundesliga",
    "bgDark": "#040a16",
    "bg": "#08142b",
    "surfaceDark": "#0e2042",
    "surface": "#152e5c",
    "surfaceRaised": "#1e407d",
    "surfaceLight": "#2954a3",
    "surfaceHover": "#356ac7",
    "primary": "#38bdf8",
    "secondary": "#f8fafc",
    "onPrimary": "#061224",
    "keyAttr": "#38bdf8",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "ac-milan",
    "name": "AC Milan",
    "subtitle": "San Siro • Rossoneri Crimson & Obsidian",
    "category": "club",
    "league": "serie-a",
    "bgDark": "#0d0406",
    "bg": "#17070a",
    "surfaceDark": "#240c10",
    "surface": "#331218",
    "surfaceRaised": "#451921",
    "surfaceLight": "#5c222d",
    "surfaceHover": "#732c39",
    "primary": "#ef4444",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#f87171",
    "prefAttr": "#facc15"
  },
  {
    "slug": "inter-milan",
    "name": "Inter Milan",
    "subtitle": "San Siro • Nerazzurri Blue, Black & Gold",
    "category": "club",
    "league": "serie-a",
    "bgDark": "#040814",
    "bg": "#071026",
    "surfaceDark": "#0c193b",
    "surface": "#122554",
    "surfaceRaised": "#1a3475",
    "surfaceLight": "#244699",
    "surfaceHover": "#305abf",
    "primary": "#3b82f6",
    "secondary": "#eab308",
    "onPrimary": "#ffffff",
    "keyAttr": "#eab308",
    "prefAttr": "#60a5fa"
  },
  {
    "slug": "as-roma",
    "name": "AS Roma",
    "subtitle": "Stadio Olimpico • Giallorossi Imperial Red & Gold",
    "category": "club",
    "league": "serie-a",
    "bgDark": "#140507",
    "bg": "#21080c",
    "surfaceDark": "#2f0e14",
    "surface": "#40141c",
    "surfaceRaised": "#541c26",
    "surfaceLight": "#6b2532",
    "surfaceHover": "#822f3e",
    "primary": "#f59e0b",
    "secondary": "#ef4444",
    "onPrimary": "#170609",
    "keyAttr": "#f59e0b",
    "prefAttr": "#fb7185"
  },
  {
    "slug": "ssc-napoli",
    "name": "Napoli",
    "subtitle": "Stadio Diego Armando Maradona • Azzurro Sky",
    "category": "club",
    "league": "serie-a",
    "bgDark": "#040c17",
    "bg": "#08172b",
    "surfaceDark": "#0e2545",
    "surface": "#153663",
    "surfaceRaised": "#1e4a85",
    "surfaceLight": "#2960ab",
    "surfaceHover": "#3578d1",
    "primary": "#38bdf8",
    "secondary": "#f8fafc",
    "onPrimary": "#061426",
    "keyAttr": "#38bdf8",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "juventus-fc",
    "name": "Juventus",
    "subtitle": "Allianz Stadium • Bianconeri Monochrome & Gold",
    "category": "club",
    "league": "serie-a",
    "bgDark": "#06070a",
    "bg": "#0d0f14",
    "surfaceDark": "#151821",
    "surface": "#1e222e",
    "surfaceRaised": "#292f40",
    "surfaceLight": "#363e54",
    "surfaceHover": "#454f6b",
    "primary": "#f8fafc",
    "secondary": "#eab308",
    "onPrimary": "#0a0c12",
    "keyAttr": "#eab308",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "real-madrid",
    "name": "Real Madrid",
    "subtitle": "Santiago Bernabéu • Royal White & Crown Gold",
    "category": "club",
    "league": "la-liga",
    "bgDark": "#060814",
    "bg": "#0b1024",
    "surfaceDark": "#121a38",
    "surface": "#1a254d",
    "surfaceRaised": "#243366",
    "surfaceLight": "#304385",
    "surfaceHover": "#3d55a6",
    "primary": "#f8fafc",
    "secondary": "#eab308",
    "onPrimary": "#0a0f24",
    "keyAttr": "#eab308",
    "prefAttr": "#93c5fd"
  },
  {
    "slug": "atletico-madrid",
    "name": "Atlético Madrid",
    "subtitle": "Riyadh Air Metropolitano • Rojiblanco & Navy",
    "category": "club",
    "league": "la-liga",
    "bgDark": "#10060c",
    "bg": "#1a0b16",
    "surfaceDark": "#261122",
    "surface": "#341830",
    "surfaceRaised": "#452140",
    "surfaceLight": "#592c54",
    "surfaceHover": "#703869",
    "primary": "#ef4444",
    "secondary": "#60a5fa",
    "onPrimary": "#ffffff",
    "keyAttr": "#f87171",
    "prefAttr": "#60a5fa"
  },
  {
    "slug": "real-betis",
    "name": "Real Betis",
    "subtitle": "Benito Villamarín • Verdiblanco Emerald & Gold",
    "category": "club",
    "league": "la-liga",
    "bgDark": "#041009",
    "bg": "#071c10",
    "surfaceDark": "#0c2b19",
    "surface": "#133e25",
    "surfaceRaised": "#1b5433",
    "surfaceLight": "#246e43",
    "surfaceHover": "#2f8a55",
    "primary": "#22c55e",
    "secondary": "#facc15",
    "onPrimary": "#04120a",
    "keyAttr": "#22c55e",
    "prefAttr": "#facc15"
  },
  {
    "slug": "athletic-bilbao",
    "name": "Athletic Club",
    "subtitle": "San Mamés • Leones Red & White",
    "category": "club",
    "league": "la-liga",
    "bgDark": "#140507",
    "bg": "#1f080c",
    "surfaceDark": "#2e0d14",
    "surface": "#3d131d",
    "surfaceRaised": "#521a27",
    "surfaceLight": "#692333",
    "surfaceHover": "#802d40",
    "primary": "#dc2626",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#f87171",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "fc-barcelona",
    "name": "FC Barcelona",
    "subtitle": "Spotify Camp Nou • Blaugrana Crimson & Gold",
    "category": "club",
    "league": "la-liga",
    "bgDark": "#0c0514",
    "bg": "#160a24",
    "surfaceDark": "#211036",
    "surface": "#2e164a",
    "surfaceRaised": "#3e1f63",
    "surfaceLight": "#522a80",
    "surfaceHover": "#67369e",
    "primary": "#f59e0b",
    "secondary": "#e11d48",
    "onPrimary": "#12061c",
    "keyAttr": "#f59e0b",
    "prefAttr": "#fb7185"
  },
  {
    "slug": "flamengo",
    "name": "Flamengo",
    "subtitle": "Maracanã • Rubro-Negro Crimson & Obsidian",
    "category": "club",
    "league": "brasileirao",
    "bgDark": "#120405",
    "bg": "#1c0709",
    "surfaceDark": "#290c10",
    "surface": "#381217",
    "surfaceRaised": "#4c1920",
    "surfaceLight": "#63222b",
    "surfaceHover": "#7a2c37",
    "primary": "#ef4444",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#f87171",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "cruzeiro",
    "name": "Cruzeiro",
    "subtitle": "Mineirão • Celeste Royal Blue & White",
    "category": "club",
    "league": "brasileirao",
    "bgDark": "#040a18",
    "bg": "#08142e",
    "surfaceDark": "#0e2047",
    "surface": "#152f66",
    "surfaceRaised": "#1e418a",
    "surfaceLight": "#2855b3",
    "surfaceHover": "#356bd9",
    "primary": "#3b82f6",
    "secondary": "#f8fafc",
    "onPrimary": "#ffffff",
    "keyAttr": "#60a5fa",
    "prefAttr": "#f8fafc"
  },
  {
    "slug": "corinthians",
    "name": "Corinthians",
    "subtitle": "Neo Química Arena • Timão Black, White & Gold",
    "category": "club",
    "league": "brasileirao",
    "bgDark": "#060709",
    "bg": "#0c0e12",
    "surfaceDark": "#14171f",
    "surface": "#1d212b",
    "surfaceRaised": "#282e3b",
    "surfaceLight": "#353d4f",
    "surfaceHover": "#444e66",
    "primary": "#f8fafc",
    "secondary": "#ef4444",
    "onPrimary": "#090b0f",
    "keyAttr": "#f8fafc",
    "prefAttr": "#f87171"
  },
  {
    "slug": "ec-bahia",
    "name": "Bahia",
    "subtitle": "Arena Fonte Nova • Tricolor Blue, Red & White",
    "category": "club",
    "league": "brasileirao",
    "bgDark": "#050a16",
    "bg": "#0a132b",
    "surfaceDark": "#111f42",
    "surface": "#182d5e",
    "surfaceRaised": "#223e80",
    "surfaceLight": "#2d52a6",
    "surfaceHover": "#3a68cc",
    "primary": "#38bdf8",
    "secondary": "#ef4444",
    "onPrimary": "#071124",
    "keyAttr": "#38bdf8",
    "prefAttr": "#f87171"
  },
  {
    "slug": "palmeiras",
    "name": "Palmeiras",
    "subtitle": "Allianz Parque • Verdão Emerald & White",
    "category": "club",
    "league": "brasileirao",
    "bgDark": "#041009",
    "bg": "#071c10",
    "surfaceDark": "#0d2c1a",
    "surface": "#144026",
    "surfaceRaised": "#1c5735",
    "surfaceLight": "#257045",
    "surfaceHover": "#308c57",
    "primary": "#22c55e",
    "secondary": "#f8fafc",
    "onPrimary": "#04120a",
    "keyAttr": "#22c55e",
    "prefAttr": "#f8fafc"
  }
];

const MOCK_COMPETITIONS = [
  { id: "130286", name: "Turkish Super Lig", accent: "#e30a17", hasCustomImage: false },
  { id: "11", name: "Premier League", accent: "#3d195b", hasCustomImage: false },
  { id: "67", name: "LaLiga", accent: "#ff4b44", hasCustomImage: false },
  { id: "32", name: "Serie A", accent: "#024494", hasCustomImage: false },
  { id: "22", name: "Bundesliga", accent: "#d20515", hasCustomImage: false },
  { id: "16", name: "Ligue 1", accent: "#091c3e", hasCustomImage: false },
  { id: "1301426", name: "FA Cup", accent: "#b91c1c", hasCustomImage: false },
  { id: "40", name: "MLS", accent: "#1d4ed8", hasCustomImage: false },
];

function wait(ms: number) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function emptySlot(kind: GraphicsSlotKind): GraphicsSlotStatus {
  return {
    kind,
    path: null,
    packRoot: null,
    configPath: null,
    recoveryConfigPath: null,
    linkRoot: null,
    skinFallbackRoot: null,
    engineReadable: kind === "trophy",
    fallback: kind !== "trophy",
    images: 0,
    mapped: 0,
    unresolved: 0,
    conflicting: 0,
    conflictUnresolved: 0,
    nativeBackgrounds: 0,
    state: "empty",
    duplicateStadiumConfig: false,
    message: null,
    warnings: [],
  };
}

export function mockApi(): Api {
  const params = new URLSearchParams(window.location.search);
  let state: HomeState = (params.get("state") as HomeState) || "notInstalled";
  const mac = params.get("platform") === "mac";
  let activeVariant = "hollyman-crown-gold";
  let fixtureArtEnabled = true;
  let quickAdvanceEnabled = false;
  let quickAdvance7d = true;
  let quickAdvance30d = true;
  let quickAdvanceMatch = true;
  let skinInstalled = state === "upToDate" || state === "updateAvailable" || state === "repair";

  let progressListener: ((p: Progress) => void) | null = null;
  let logListener: ((line: string) => void) | null = null;

  const userDir = mac
    ? "/Users/hollyman/Library/Application Support/Sports Interactive/Football Manager 27"
    : "C:\\Users\\Hollyman\\Documents\\Sports Interactive\\Football Manager 27";
  const gameRoot = mac
    ? "/Users/hollyman/Library/Application Support/Steam/steamapps/common/Football Manager 27/fm.app"
    : "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Football Manager 27";

  let trophyFolders: TrophyFolder[] = [
    {
      path: `${userDir}${mac ? "/" : "\\"}graphics${mac ? "/" : "\\"}trophy`,
      state: "missing",
      trophies: 0,
      pending: 0,
      unmatched: 0,
      canUndo: false,
      isDefault: true,
      inGraphics: true,
      badName: false,
    },
  ];

  const makeSnapshot = (): Snapshot => ({
    appVersion: "1.0.0",
    platform: mac ? "mac" : "win",
    home: state,
    game:
      state === "needsFolders"
        ? null
        : {
            root: gameRoot,
            bundleDir: `${gameRoot}/fm_Data/StreamingAssets/aa/StandaloneWindows64`,
            store: "steam",
            protected: false,
            steamAppId: "4530370",
            version: "27.2.0",
          },
    gameCandidates: [],
    userDir: state === "needsFolders" ? null : userDir,
    userCandidates: [userDir],
    gameRunning: params.get("running") === "1",
    installedVersion: skinInstalled ? "1.0.0" : null,
    latestVersion: "1.0.0",
    releaseDate: "2026-12-11",
    notesUrl: `${BRAND.repoUrl}/releases/tag/v1.0.0`,
    gameBuilds: ["27.2.0"],
    gameVersion: "27.2.0",
    compatibility: "supported",
    minApp: "1.0.0",
    manifestError: null,
    manifestStale: false,
    downloadBytes: 2_450_000,
    bundles: [],
    skin: skinInstalled ? "current" : "notInstalled",
    blocked: [],
    missing: [],
    changelog: [
      {
        version: "1.0.0",
        date: "2026-12-11",
        sections: [
          {
            title: "Added",
            items: [
              "Pure-skin Windows & macOS architecture (zero game bundle overrides, update-safe).",
              "16 curated colour & club themes including Hollyman Crown Gold, Super Lig clubs, Premier League clubs and GTA VI editions.",
              "Built-in Trophy Pack manager with automatic config.xml generation and full undo.",
              "25-league Fixture Art stylesheet including Turkish Super Lig (130286).",
            ],
          },
        ],
      },
    ],
    backup: { path: `${userDir}/backups`, bytes: 0, files: 0 },
    logDir: `${userDir}/logs`,
    recovered: false,
    activeVariant,
  });

  let activePitch = "pitch-1";
  let mockSlots: GraphicsSlotStatus[] = (["stadiumBg", "stadiumIn", "city", "trophy"] as GraphicsSlotKind[]).map(emptySlot);

  const makeVariants = (): VariantStatus => ({
    active: activeVariant,
    activePitch,
    skinInstalled,
    variants: MOCK_VARIANTS,
  });

  const makeFixtureArt = (): FixtureArtStatus => ({
    enabled: fixtureArtEnabled,
    skinInstalled,
    folder: `${userDir}${mac ? "/" : "\\"}skins${mac ? "/" : "\\"}${BRAND.skinFolder}${mac ? "/" : "\\"}assets${mac ? "/" : "\\"}competitions`,
    customImages: 0,
    competitions: MOCK_COMPETITIONS,
  });

  const runFakeInstall = async () => {
    logListener?.(`Installing ${BRAND.skinName} 1.0.0...`);
    progressListener?.({ step: "staging", label: "Preparing skin", detail: "hollyman-27", percent: 45, cancellable: true });
    await wait(350);
    progressListener?.({ step: "swapping", label: "Installing", detail: "hollyman-27", percent: 85, cancellable: false });
    await wait(250);
    progressListener?.({ step: "finishing", label: "Finishing up", detail: "", percent: 100, cancellable: false });
    skinInstalled = true;
    state = "upToDate";
    return { version: "1.0.0", replaced: [], skipped: [], skinReplaced: true, skinDevCopy: false };
  };

  return {
    snapshot: async () => makeSnapshot(),
    install: runFakeInstall,
    installBundled: runFakeInstall,
    installSkinZip: async (_zipPath: string) => runFakeInstall(),
    cancel: async () => {},
    restoreBundles: async () => ({ restored: [], leftAlone: [], missingBackup: [], skinFilesRemoved: 0, skinLeftAlone: false }),
    uninstall: async (_restoreGraphics: boolean, _preserveHmChannels: boolean) => {
      skinInstalled = false;
      state = "notInstalled";
      return { restored: [], leftAlone: [], missingBackup: [], skinFilesRemoved: 24, skinLeftAlone: false };
    },
    setGameDir: async () => {
      if (state === "needsFolders") state = "notInstalled";
    },
    setUserDir: async () => {
      if (state === "needsFolders") state = "notInstalled";
    },
    listVariants: async () => makeVariants(),
    applyVariant: async (slug) => {
      activeVariant = slug;
      return makeVariants();
    },
    applyPitch: async (pitch) => {
      activePitch = pitch;
      return makeVariants();
    },
    fixtureArtStatus: async () => makeFixtureArt(),
    setFixtureArt: async (enabled) => {
      fixtureArtEnabled = enabled;
      return makeFixtureArt();
    },
    quickAdvanceStatus: async (): Promise<QuickAdvanceStatus> => ({
      enabled: quickAdvanceEnabled,
      show7d: quickAdvance7d,
      show30d: quickAdvance30d,
      showMatch: quickAdvanceMatch,
      gameDetected: true,
      skinInstalled,
      deltaAvailable: true,
      canRestore: quickAdvanceEnabled,
    }),
    setQuickAdvanceEnabled: async (enabled): Promise<QuickAdvanceStatus> => {
      quickAdvanceEnabled = enabled;
      return {
        enabled: quickAdvanceEnabled,
        show7d: quickAdvance7d,
        show30d: quickAdvance30d,
        showMatch: quickAdvanceMatch,
        gameDetected: true,
        skinInstalled,
        deltaAvailable: true,
        canRestore: quickAdvanceEnabled,
      };
    },
    setQuickAdvanceButtons: async (show7d, show30d, showMatch): Promise<QuickAdvanceStatus> => {
      quickAdvance7d = show7d;
      quickAdvance30d = show30d;
      quickAdvanceMatch = showMatch;
      return {
        enabled: quickAdvanceEnabled,
        show7d: quickAdvance7d,
        show30d: quickAdvance30d,
        showMatch: quickAdvanceMatch,
        gameDetected: true,
        skinInstalled,
        deltaAvailable: true,
        canRestore: quickAdvanceEnabled,
      };
    },
    pickFolder: async () => userDir,
    pickFile: async () => `${userDir}/trophies.zip`,
    openFolder: async () => {},
    trophies: async (): Promise<TrophyStatus> => ({ defaultDir: trophyFolders[0].path, folders: trophyFolders }),
    inspectTrophies: async (path) => ({
      path,
      state: "needsSetup",
      trophies: 120,
      pending: 120,
      unmatched: 0,
      canUndo: false,
      isDefault: false,
      inGraphics: true,
      badName: false,
    }),
    installTrophies: async () => {
      trophyFolders = [{ ...trophyFolders[0], state: "ready", trophies: 320, pending: 0, canUndo: true }];
      return { path: trophyFolders[0].path, copied: 320, trophies: 320, renamed: 320, unmatched: 0 };
    },
    setupTrophies: async (path) => {
      trophyFolders = trophyFolders.map((f) => (f.path === path ? { ...f, state: "ready", pending: 0, canUndo: true } : f));
      return { path, copied: 0, trophies: 320, renamed: 320, unmatched: 0 };
    },
    undoTrophies: async (path) => {
      trophyFolders = trophyFolders.map((f) => (f.path === path ? { ...f, state: "needsSetup", pending: f.trophies, canUndo: false } : f));
      return { path, renamed: 320, configs: 1 };
    },
    openTrophyFolder: async () => {},
    stadiums: async (): Promise<StadiumStatus> => ({
      defaultDir: `${userDir}/graphics/Stadium`,
      folders: [
        {
          path: `${userDir}/graphics/Stadium`,
          state: "ready",
          images: 7915,
          mappedClubs: 11341,
          canUndo: true,
          isDefault: true,
        },
      ],
    }),
    inspectStadiums: async (path): Promise<StadiumFolder> => ({
      path,
      state: "needsSetup",
      images: 7915,
      mappedClubs: 11341,
      canUndo: false,
      isDefault: false,
    }),
    setupStadiums: async (path) => ({ path, images: 7915, mappedClubs: 11341 }),
    undoStadiums: async (path) => ({ path, restoredBackup: true }),
    openStadiumFolder: async () => {},
    graphicsSlots: async () => mockSlots,
    selectGraphicsSlot: async (kind, path) => {
      const trophy = kind === "trophy";
      mockSlots = mockSlots.map((slot) =>
        slot.kind === kind
          ? {
              ...slot,
              path,
              images: 120,
              mapped: 117,
              unresolved: 3,
              conflicting: 0,
              engineReadable: trophy,
              fallback: !trophy,
              state: trophy ? "ready" : "warning",
              linkRoot: trophy ? null : `${userDir}/../HollymanSkin/2.0.0-alpha.13/links/${kind === "city" ? "city" : "stadium"}`,
              skinFallbackRoot: trophy ? null : `${userDir}/skins/hollyman-27/_links/${kind === "city" ? "city" : "stadium"}`,
              message: trophy ? null : "Stored outside FM's graphics folder: FM27 cannot load external link roots.",
            }
          : slot,
      );
      return mockSlots;
    },
    clearGraphicsSlot: async (kind) => {
      mockSlots = mockSlots.map((slot) => (slot.kind === kind ? emptySlot(kind) : slot));
      return mockSlots;
    },
    selectGraphicsSlotConfig: async (kind, configPath) => {
      const packRoot = configPath.replace(/[\\/][^\\/]*$/, "");
      const next: GraphicsSlotStatus = {
        ...emptySlot(kind),
        path: packRoot,
        packRoot,
        configPath,
        images: 120,
        mapped: 117,
        unresolved: 3,
        state: kind === "trophy" ? "ready" : "warning",
        message: kind === "trophy" ? null : "Stored outside FM's graphics folder: FM27 cannot load external link roots.",
      };
      mockSlots = mockSlots.map((slot) => (slot.kind === kind ? next : slot));
      return next;
    },
    selectGraphicsSlotRecovery: async (kind, configPath) => {
      const next: GraphicsSlotStatus = {
        ...(mockSlots.find((slot) => slot.kind === kind) ?? emptySlot(kind)),
        recoveryConfigPath: configPath,
      };
      mockSlots = mockSlots.map((slot) => (slot.kind === kind ? next : slot));
      return next;
    },
    cleanupLegacyVersions: async (): Promise<CleanupReport> => ({
      exeBackupsRemoved: 0,
      linkArchivesRemoved: 0,
      linkFarmsRemoved: 0,
      legacyStateFieldsCleared: 0,
      slotEntriesCleared: 0,
      bytesFreed: 0,
      failed: 0,
    }),
    openLink: async (url) => {
      window.open(url, "_blank", "noopener,noreferrer");
    },
    relaunchElevated: async () => {},
    verifyGameFiles: async () => {},
    skinFontStatus: async (): Promise<FontStatus> => ({ ...mockFont }),
    setSkinFont: async (font): Promise<FontStatus> => {
      mockFont.active = font;
      return { ...mockFont };
    },
    startupBoostStatus: async (): Promise<StartupBoostStatus> => ({ ...mockStartup }),
    setStartupBoost: async (enabled): Promise<StartupBoostStatus> => {
      mockStartup.installed = enabled;
      mockStartup.canRestore = enabled;
      return { ...mockStartup };
    },
    checkAppUpdate: async () => null,
    onProgress: async (h) => {
      progressListener = h;
      return () => {
        progressListener = null;
      };
    },
    onLog: async (h) => {
      logListener = h;
      return () => {
        logListener = null;
      };
    },
    minimise: async () => {},
    toggleMaximise: async () => {},
    onMaximised: async () => () => {},
    close: async () => {},
  };
}
