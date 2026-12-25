#!/usr/bin/env node
import { createRequire } from "node:module";
import { McpServer } from "@modelcontextprotocol/sdk/server/mcp.js";
import { StdioServerTransport } from "@modelcontextprotocol/sdk/server/stdio.js";
import { z } from "zod";
import { nextInjectionSite } from "./index.js";

const { version } = createRequire(import.meta.url)("../package.json") as { version: string };

const server = new McpServer({ name: "injection-site-rotator", version });

server.registerTool(
  "next_injection_site",
  {
    title: "Next injection site",
    description:
      "Given the user's own list of body sites and a log of past use, return the site that has rested longest " +
      "(never-used sites first) and the days each site has rested. Logged names that match no listed site are not counted " +
      "and come back in ignoredSites; point them out to the user. Site rotation only; not medical advice.",
    inputSchema: {
      sites: z.array(z.string()).min(1).describe("Body sites in the user's preferred order; the order breaks ties"),
      log: z
        .array(z.object({ site: z.string(), date: z.string().describe("YYYY-MM-DD") }))
        .default([])
        .describe("Past use, in any order"),
      today: z.string().optional().describe("Date to count from, YYYY-MM-DD; defaults to the current local date"),
    },
    annotations: { readOnlyHint: true, openWorldHint: false },
  },
  async ({ sites, log, today }) => ({
    content: [{ type: "text", text: JSON.stringify(nextInjectionSite(sites, log, { today }), null, 2) }],
  }),
);

await server.connect(new StdioServerTransport());
