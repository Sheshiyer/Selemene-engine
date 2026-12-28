# selemene-local

Run the Selemene Rust engines on your own machine. One binary, `selemene`, with a command line and a stdio MCP server. It needs no key and no server, makes no network call and stores nothing: the date, time and place you give it stay in the process that computes them.

Eleven engines run this way: `panchanga`, `numerology`, `biorhythm`, `human-design`, `gene-keys`, `vimshottari`, `transits`, `nadabrahman`, `vedic-clock`, `biofield` and `financial-biosensor`.

## Install

Build from the repository root (Rust 1.88 or newer):

```bash
cargo build --release -p selemene-local
```

Put the binary and the Swiss Ephemeris data files side by side, then link the binary onto your `PATH`:

```bash
mkdir -p ~/.local/share/selemene/data ~/.local/bin
cp target/release/selemene ~/.local/share/selemene/
cp -R data/ephemeris ~/.local/share/selemene/data/
ln -sf ~/.local/share/selemene/selemene ~/.local/bin/selemene
```

The data folder is found in this order: `--ephe-path <dir>`, the `SELEMENE_EPHE_PATH` environment variable, `data/ephemeris` beside the binary. Without the files the engines fall back to a built-in approximation and mark each result `fallback_used`; `selemene engines` prints which folder is in use. The files in this repository cover the years 1800 to 2399.

## The three commands

**List the engines and what each one reads.** Add `--json` for a machine-readable list.

```bash
selemene engines
```

**Calculate.** The body is the one the hosted `POST /api/v1/engines/{id}/calculate` route accepts, and the output is the JSON that route returns. Use `-` to read the body from standard input.

```bash
selemene calc human-design --input moment.json
```

`moment.json`, a made-up moment:

```json
{
  "birth_data": {
    "name": "Example Person",
    "date": "2000-01-01",
    "time": "12:00",
    "latitude": 0.0,
    "longitude": 0.0,
    "timezone": "UTC"
  },
  "current_time": "2026-06-15T12:00:00Z"
}
```

A refused or failed calculation prints `{"error": {"error_code": ..., "message": ...}}` on standard error and exits with status 1.

**Serve the engines to an agent.** `selemene mcp` speaks MCP over stdio and offers two tools, `list_engines` and `calculate`.

```bash
selemene mcp
```

In an MCP host's configuration:

```json
{
  "mcpServers": {
    "selemene": { "command": "/absolute/path/to/selemene", "args": ["mcp"] }
  }
}
```

## Level

On the hosted API a key carries a level from 0 to 5. It decides which engines the key may run and shapes a few results (the witness prompt, and the suggested frequency in `gene-keys`). There is no key here, so `selemene` runs at level 5, which opens every engine. Pass `--level <0-5>` to get the result a lower level would get. As on the hosted API, a `consciousness_level` inside the body does not change the level.

## What is not here

- `face-reading` needs a Python computer-vision service, and `biofield-capture` needs a database. Neither can run from this binary.
- The six TypeScript engines (`tarot`, `i-ching`, `enneagram`, `sacred-geometry`, `sigil-forge`, `raaga`).
- The Vedic chart and Vedic lineage routes (`/api/v1/charts/vedic`, `/api/v1/charts/vedic-lineage`).
- Workflows, saved readings and anything else that belongs to an account.

## Licence

The source in this crate is MIT, like the rest of the repository. A built binary also contains the Swiss Ephemeris, which Astrodienst offers under the GNU AGPL or a paid professional licence, and the `.se1` data files are theirs. Read their terms before you pass a built binary on: <https://www.astro.com/swisseph/swephinfo_e.htm>.
