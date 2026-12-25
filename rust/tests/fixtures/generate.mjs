// Records rotation results from the built npm library, for tests/rotation.rs to replay.
// From the repo root: npm run build && node rust/tests/fixtures/generate.mjs
import { writeFileSync } from "node:fs";
import { nextInjectionSite } from "../../../dist/index.js";

let state = 1;
const below = (n) => {
  state = (state * 48271) % 2147483647;
  return state % n;
};
const names = ["left thigh", "Right Thigh", "left abdomen", "right abdomen", "Left Arm", "right arm", "Élan"];
const spell = [(s) => s, (s) => s.toUpperCase(), (s) => " " + s + " "];
const day = (n) => new Date(n * 86400000).toISOString().slice(0, 10);

const lines = [];
for (let i = 0; i < 300; i++) {
  const start = below(names.length);
  const sites = [...names.slice(start), ...names.slice(0, start)].slice(0, 1 + below(6));
  const todayNumber = -30000 + below(90000);
  const span = [5, 60, 3000][below(3)];
  const log = Array.from({ length: below(12) }, () => ({
    site: spell[below(3)](names[below(names.length)]),
    date: day(todayNumber - below(span)),
  }));
  const today = day(todayNumber);
  const result = nextInjectionSite(sites, log, { today });
  lines.push(
    [
      today,
      sites.join("|"),
      log.map((e) => e.site + "@" + e.date).join("|"),
      result.next,
      result.sites.map((s) => [s.site, s.lastUsed ?? "-", s.restedDays ?? "-"].join("@")).join("|"),
      result.ignoredSites.join("|"),
    ].join("\t"),
  );
}
writeFileSync(new URL("rotations.tsv", import.meta.url), lines.join("\n") + "\n");
