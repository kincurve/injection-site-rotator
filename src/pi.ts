import { z } from "zod";
import { nextInjectionSite } from "./index.js";

/** The one part of pi's ExtensionAPI used here; typed locally so the package does not have to depend on pi. */
interface Pi {
  registerTool(tool: object): void;
}

const parameters = z.object({
  sites: z.array(z.string()).min(1).describe("Body sites in the user's preferred order; the order breaks ties"),
  log: z
    .array(z.object({ site: z.string(), date: z.string().describe("YYYY-MM-DD") }))
    .default([])
    .describe("Past use, in any order"),
  today: z.string().optional().describe("Date to count from, YYYY-MM-DD; defaults to the current local date"),
});

/** pi extension: registers next_injection_site, the same tool the MCP server offers. */
export default function (pi: Pi): void {
  pi.registerTool({
    name: "next_injection_site",
    label: "Next injection site",
    description:
      "Given the user's own list of body sites and a log of past use, return the site that has rested longest " +
      "(never-used sites first) and the days each site has rested. Logged names that match no listed site are not counted " +
      "and come back in ignoredSites; point them out to the user. Site rotation only; not medical advice.",
    parameters: z.toJSONSchema(parameters, { io: "input" }),
    annotations: { readOnlyHint: true, openWorldHint: false },
    async execute(_toolCallId: string, params: unknown) {
      const { sites, log, today } = parameters.parse(params);
      const result = nextInjectionSite(sites, log, { today });
      return { content: [{ type: "text", text: JSON.stringify(result, null, 2) }], details: result };
    },
  });
}
