# injection-site-rotator

Which spot is next? Give this package the body sites you rotate through and a log of when each was used. It answers with the site that has rested longest and the number of days every site has rested.

It works as a small TypeScript library and as an MCP server for AI assistants. It handles site rotation and nothing else.

**This is not medical advice.** The package only sorts the sites you give it by date. Which sites are suitable for you, and how long they should rest, are questions for your clinician.

## Install

```sh
npm install injection-site-rotator
```

Needs Node 18 or later.

## Use it in code

```ts
import { nextInjectionSite } from "injection-site-rotator";

const result = nextInjectionSite(
  ["left abdomen", "right abdomen", "left thigh"],
  [
    { site: "left abdomen", date: "2026-03-01" },
    { site: "right abdomen", date: "2026-03-08" },
    { site: "left thigh", date: "2026-03-15" },
  ],
  { today: "2026-03-20" },
);

result.next; // "left abdomen"
result.sites[0]; // { site: "left abdomen", lastUsed: "2026-03-01", restedDays: 19 }
```

### How a site is chosen

1. Sites with no log entry come first. Their `lastUsed` and `restedDays` are `null`.
2. After that, the site with the most days since its latest entry wins.
3. If two sites are level, the one earlier in your list wins, so the same input always gives the same answer.

### Good to know

- Dates are calendar days written `YYYY-MM-DD`. The log can be in any order.
- `today` is optional and defaults to the computer's local date.
- Site names match regardless of capitals and surrounding spaces. Logged names that are not in your list are left out of the ranking and returned in `ignoredSites`, which makes typos easy to spot.
- Empty or duplicate sites, malformed dates and dates after `today` throw an error.

## Use it from an AI assistant (MCP)

Add this to your MCP client's configuration:

```json
{
  "mcpServers": {
    "injection-site-rotator": {
      "command": "npx",
      "args": ["-y", "injection-site-rotator"]
    }
  }
}
```

The server runs locally over stdio, makes no network calls and stores nothing. It has one tool, `next_injection_site`.

Input:

```json
{
  "sites": ["left thigh", "right thigh"],
  "log": [
    { "site": "left thigh", "date": "2026-03-15" },
    { "site": "right thigh", "date": "2026-03-08" }
  ],
  "today": "2026-03-20"
}
```

Output:

```json
{
  "next": "right thigh",
  "sites": [
    { "site": "right thigh", "lastUsed": "2026-03-08", "restedDays": 12 },
    { "site": "left thigh", "lastUsed": "2026-03-15", "restedDays": 5 }
  ],
  "ignoredSites": []
}
```

## Use with pi

The package is also an extension for the [pi](https://pi.dev) coding agent:

```sh
pi install npm:injection-site-rotator
```

pi then has `next_injection_site` as a tool of its own, with no MCP configuration. Give it your sites and your log in a message, and ask which site has rested longest. Input and output are the same as above. It is still only date sorting, not medical advice.

## License

MIT. Built by the people who make Kincurve (https://kincurve.com/).
