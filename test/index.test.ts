import { afterEach, describe, expect, it, vi } from "vitest";
import { nextInjectionSite } from "../src/index.js";

const sites = ["left abdomen", "right abdomen", "left thigh", "right thigh"];
const today = "2026-03-20";

afterEach(() => vi.useRealTimers());

describe("nextInjectionSite", () => {
  it("starts with the first listed site when the log is empty", () => {
    const result = nextInjectionSite(sites, [], { today });
    expect(result.next).toBe("left abdomen");
    expect(result.sites.map((s) => s.site)).toEqual(sites);
    expect(result.sites[0]).toEqual({ site: "left abdomen", lastUsed: null, restedDays: null });
  });

  it("puts never-used sites ahead of rested ones", () => {
    const log = [
      { site: "left abdomen", date: "2025-01-01" },
      { site: "right abdomen", date: "2026-03-13" },
      { site: "right thigh", date: "2026-03-06" },
    ];
    expect(nextInjectionSite(sites, log, { today }).next).toBe("left thigh");
  });

  it("picks the longest rested site and ranks the rest", () => {
    const log = [
      { site: "right thigh", date: "2026-03-18" },
      { site: "left abdomen", date: "2026-02-25" },
      { site: "left thigh", date: "2026-03-11" },
      { site: "right abdomen", date: "2026-03-04" },
    ];
    const result = nextInjectionSite(sites, log, { today });
    expect(result.next).toBe("left abdomen");
    expect(result.sites.map((s) => [s.site, s.restedDays])).toEqual([
      ["left abdomen", 23],
      ["right abdomen", 16],
      ["left thigh", 9],
      ["right thigh", 2],
    ]);
  });

  it("uses the latest entry per site whatever the log order", () => {
    const log = [
      { site: "a", date: "2026-03-19" },
      { site: "a", date: "2026-01-01" },
      { site: "b", date: "2026-03-10" },
    ];
    const result = nextInjectionSite(["a", "b"], log, { today });
    expect(result.next).toBe("b");
    expect(result.sites[1]).toEqual({ site: "a", lastUsed: "2026-03-19", restedDays: 1 });
  });

  it("breaks ties by the order of the site list, not the log", () => {
    const log = [
      { site: "b", date: "2026-03-10" },
      { site: "a", date: "2026-03-10" },
    ];
    expect(nextInjectionSite(["a", "b"], log, { today }).next).toBe("a");
    expect(nextInjectionSite(["b", "a"], log, { today }).next).toBe("b");
  });

  it("matches names ignoring case and spaces, and reports unknown ones once", () => {
    const log = [
      { site: " Left Abdomen ", date: today },
      { site: "left arm", date: "2026-03-01" },
      { site: "Left Arm", date: "2026-03-02" },
    ];
    const result = nextInjectionSite(sites, log, { today });
    expect(result.next).toBe("right abdomen");
    expect(result.sites.at(-1)).toEqual({ site: "left abdomen", lastUsed: today, restedDays: 0 });
    expect(result.ignoredSites).toEqual(["left arm"]);
  });

  it("counts calendar days across a leap day", () => {
    const result = nextInjectionSite(["a"], [{ site: "a", date: "2028-02-28" }], { today: "2028-03-01" });
    expect(result.sites[0].restedDays).toBe(2);
  });

  it("defaults today to the local calendar date", () => {
    vi.useFakeTimers();
    vi.setSystemTime(new Date(2026, 2, 20, 23, 30));
    expect(nextInjectionSite(["a"], [{ site: "a", date: "2026-03-15" }]).sites[0].restedDays).toBe(5);
  });

  it("does not change its inputs", () => {
    const list = Object.freeze([...sites]);
    const log = Object.freeze([Object.freeze({ site: "left thigh", date: "2026-03-01" })]);
    expect(() => nextInjectionSite(list, log, { today })).not.toThrow();
  });

  it.each([
    ["empty site list", [], []],
    ["blank site", ["a", " "], []],
    ["duplicate site", ["a", "A "], []],
    ["blank log site", ["a"], [{ site: "", date: "2026-03-01" }]],
    ["wrong date format", ["a"], [{ site: "a", date: "03/01/2026" }]],
    ["impossible date", ["a"], [{ site: "a", date: "2026-02-30" }]],
    ["future date", ["a"], [{ site: "a", date: "2026-03-21" }]],
  ])("rejects: %s", (_name, badSites, badLog) => {
    expect(() => nextInjectionSite(badSites, badLog, { today })).toThrow();
  });

  it("rejects an invalid today", () => {
    expect(() => nextInjectionSite(["a"], [], { today: "tomorrow" })).toThrow(/today/);
  });
});
