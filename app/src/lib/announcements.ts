// Permanent announcement standard, shared by every current and future release.
//
// Two independent, content-keyed records decide what has already been shown:
//   - one entry per club-skin slug, so a newly added skin is announced once;
//   - one entry for the last dismissed app-update version, so the Home popup
//     can be closed without it coming back in a loop, while the next release
//     still announces itself.
//
// Both keys end in `.v1`: if a future release ever needs to re-announce
// everything, it can read a new key instead of clearing user choices.
// Storage can be unavailable (private mode, hardened webview); in that case
// the app behaves as on a first run and simply stays quiet.

const SEEN_SKINS_KEY = "hollyman.announced.skins.v1";
const DISMISSED_UPDATE_KEY = "hollyman.dismissed.update.v1";

function read(key: string): string | null {
  try {
    return localStorage.getItem(key);
  } catch {
    return null;
  }
}

function write(key: string, value: string): void {
  try {
    localStorage.setItem(key, value);
  } catch {
    // The choice still applies for this run; it just cannot be remembered.
  }
}

function parseList(raw: string | null): string[] {
  if (!raw) return [];
  try {
    const parsed: unknown = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed.filter((item): item is string => typeof item === "string") : [];
  } catch {
    return [];
  }
}

/**
 * Returns the skins the user has never seen, and remembers them.
 *
 * The first run stores the whole current catalogue without announcing it:
 * a fresh install must not toast every existing skin. Later runs announce
 * only the slugs that appeared since.
 */
export function announceNewSkins(slugs: string[]): string[] {
  const unique = Array.from(new Set(slugs));
  const stored = read(SEEN_SKINS_KEY);
  if (stored === null) {
    write(SEEN_SKINS_KEY, JSON.stringify(unique));
    return [];
  }

  const seen = new Set(parseList(stored));
  const fresh = unique.filter((slug) => !seen.has(slug));
  if (fresh.length > 0) {
    for (const slug of fresh) seen.add(slug);
    write(SEEN_SKINS_KEY, JSON.stringify([...seen].sort()));
  }
  return fresh;
}

/** The app version whose Home update popup was dismissed, if any. */
export function dismissedUpdateVersion(): string | null {
  return read(DISMISSED_UPDATE_KEY);
}

/** Silences the Home update popup for this exact version only. */
export function dismissUpdate(version: string): void {
  write(DISMISSED_UPDATE_KEY, version);
}
