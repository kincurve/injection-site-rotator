import { expect, it } from "vitest";
import extension from "../src/pi.js";

const tools: any[] = [];
extension({ registerTool: (tool) => tools.push(tool) });
const [tool] = tools;

it("registers next_injection_site and nothing else", () => {
  expect(tools.map((t) => t.name)).toEqual(["next_injection_site"]);
  expect(tool.description).toMatch(/not medical advice/);
  expect(tool.parameters).toMatchObject({ type: "object", required: ["sites"] });
});

it("returns the longest-rested site", async () => {
  const log = [
    { site: "left thigh", date: "2026-03-15" },
    { site: "right thigh", date: "2026-03-08" },
  ];
  const { content } = await tool.execute("1", { sites: ["left thigh", "right thigh"], log, today: "2026-03-20" });
  expect(JSON.parse(content[0].text)).toMatchObject({ next: "right thigh", ignoredSites: [] });
});

it("works without a log and rejects an empty site list", async () => {
  expect((await tool.execute("1", { sites: ["left thigh"] })).details.next).toBe("left thigh");
  await expect(tool.execute("1", { sites: [] })).rejects.toThrow();
});
