# injection-site-rotator

An MCP server in a container. Hand it the injection sites you rotate through and the dates you used them, and it ranks them by days of rest, with the longest-rested site on top.

It covers site rotation only and **is not medical advice**. Your clinician decides which sites are right for you and how long each one should rest.

> `<namespace>` in the commands below is the Docker ID this image is published under.

## Run it

```sh
docker run -i --rm <namespace>/injection-site-rotator
```

The server talks JSON-RPC over stdin and stdout, so `-i` is required. On its own the command just waits for input; normally your MCP client starts it.

## Client configuration

```json
{
  "mcpServers": {
    "injection-site-rotator": {
      "command": "docker",
      "args": ["run", "-i", "--rm", "<namespace>/injection-site-rotator"]
    }
  }
}
```

## The tool

`next_injection_site` accepts:

- `sites`: your list, in the order you prefer. The order settles ties.
- `log`: past use as `{ "site": "left thigh", "date": "2026-03-15" }` entries. Optional.
- `today`: the day to count from. Optional.

A container's clock runs on UTC. If you leave `today` out, add your time zone to the `docker run` arguments so that the day changes at your midnight: `-e TZ=Europe/Berlin`.

## About the image

Tags: `0.1.0`, `latest`. It holds Alpine Linux, Node.js and the npm package of the same name, and runs as an unprivileged user. It is built for linux/amd64 only, so an arm64 computer such as an Apple Silicon Mac has to emulate it: add `--platform linux/amd64` after `docker run`. Your log is not kept: each call works only with what it is sent.

Source: https://github.com/kincurve/injection-site-rotator

License: MIT

From the makers of Kincurve: https://kincurve.com/
