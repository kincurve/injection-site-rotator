export interface LogEntry {
  /** Body site, matched to the site list ignoring case and surrounding spaces. */
  site: string;
  /** Calendar date, YYYY-MM-DD. */
  date: string;
}

export interface SiteRest {
  site: string;
  /** Most recent date in the log, or null if the site was never used. */
  lastUsed: string | null;
  /** Whole days since lastUsed, or null if the site was never used. */
  restedDays: number | null;
}

export interface RotationResult {
  /** The site to use next. */
  next: string;
  /** Every site in rotation order: never used first, then longest rested. */
  sites: SiteRest[];
  /** Site names found in the log but not in the site list (typos, retired sites). */
  ignoredSites: string[];
}

export interface RotationOptions {
  /** Date to count from, YYYY-MM-DD. Defaults to the current local date. */
  today?: string;
}

const DAY_MS = 86_400_000;

function toDayNumber(date: string, label: string): number {
  if (typeof date === "string" && /^\d{4}-\d{2}-\d{2}$/.test(date)) {
    const ms = Date.parse(date + "T00:00:00Z");
    // The round trip rejects impossible dates such as 2026-02-30.
    if (!Number.isNaN(ms) && new Date(ms).toISOString().startsWith(date)) return ms / DAY_MS;
  }
  throw new RangeError(`${label} must be a real date in YYYY-MM-DD form, got ${JSON.stringify(date)}`);
}

function localToday(): string {
  const now = new Date();
  const month = String(now.getMonth() + 1).padStart(2, "0");
  const day = String(now.getDate()).padStart(2, "0");
  return `${now.getFullYear()}-${month}-${day}`;
}

const keyOf = (site: string) => site.trim().toLowerCase();

/**
 * Choose the next site: never-used sites first, then the longest rested.
 * Ties go to whichever site comes first in `sites`.
 */
export function nextInjectionSite(
  sites: readonly string[],
  log: readonly LogEntry[] = [],
  options: RotationOptions = {},
): RotationResult {
  if (!Array.isArray(sites) || sites.length === 0) {
    throw new TypeError("sites must be a list with at least one body site");
  }
  if (!Array.isArray(log)) throw new TypeError("log must be a list of { site, date } entries");

  const bySite = new Map<string, SiteRest>();
  for (const site of sites) {
    if (typeof site !== "string" || site.trim() === "") {
      throw new TypeError("every site must be a non-empty string");
    }
    if (bySite.has(keyOf(site))) throw new TypeError(`site listed twice: ${JSON.stringify(site.trim())}`);
    bySite.set(keyOf(site), { site: site.trim(), lastUsed: null, restedDays: null });
  }

  const today = options.today ?? localToday();
  const todayNumber = toDayNumber(today, "today");
  const ignored = new Map<string, string>();

  log.forEach((entry, i) => {
    if (typeof entry?.site !== "string" || entry.site.trim() === "") {
      throw new TypeError(`log[${i}].site must be a non-empty string`);
    }
    const restedDays = todayNumber - toDayNumber(entry.date, `log[${i}].date`);
    if (restedDays < 0) throw new RangeError(`log[${i}].date ${entry.date} is after today (${today})`);

    const rest = bySite.get(keyOf(entry.site));
    if (!rest) {
      if (!ignored.has(keyOf(entry.site))) ignored.set(keyOf(entry.site), entry.site.trim());
    } else if (rest.restedDays === null || restedDays < rest.restedDays) {
      rest.lastUsed = entry.date;
      rest.restedDays = restedDays;
    }
  });

  // Array.prototype.sort is stable, so ties keep the order of `sites`.
  const ranked = [...bySite.values()].sort((a, b) => {
    if (a.restedDays === b.restedDays) return 0;
    if (a.restedDays === null) return -1;
    if (b.restedDays === null) return 1;
    return b.restedDays - a.restedDays;
  });

  return { next: ranked[0].site, sites: ranked, ignoredSites: [...ignored.values()] };
}
