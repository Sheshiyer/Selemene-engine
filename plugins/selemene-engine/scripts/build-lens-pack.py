#!/usr/bin/env python3
"""Build the Selemene lens pack from the repository's canonical sources.

Every derived file of ``plugins/selemene-engine/skills/selemene-lens`` and the
single-file copy prompt comes from this one script, so the pack never carries a
hand copy of a mode document, a guardrail list or an engine list.

    python3 plugins/selemene-engine/scripts/build-lens-pack.py           # write
    python3 plugins/selemene-engine/scripts/build-lens-pack.py --check   # compare only

``--check`` writes nothing. Exit 0: in sync. Exit 1: a generated file differs
from its sources (each one is named). Exit 2: a source no longer has the shape
this script reads, which needs a person to look.

Standard library only. Reads files; never opens a network connection.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

PLUGIN_DIR = "plugins/selemene-engine"
SKILL_DIR = f"{PLUGIN_DIR}/skills/selemene-lens"
PROMPT_FILE = f"{PLUGIN_DIR}/prompts/selemene-lens.prompt.md"
SELF = f"{PLUGIN_DIR}/scripts/build-lens-pack.py"

MODES_SRC = "packages/witness-pipeline/modes"
RUBRIC_SRC = "packages/witness-pipeline/src/orchestrator/rubric.ts"
ORCHESTRATOR_SRC = "packages/witness-pipeline/src/orchestrator/integrated.ts"
FETCHER_SRC = "packages/witness-pipeline/src/selemene/fetcher.ts"
REGISTRY_SRC = "crates/noesis-orchestrator/src/lib.rs"

# The documents this pack carries: the integrated kundali at each depth and
# the two-person synastry. Order is the order they are listed to the writer.
KUNDALI_MODES = [f"integrated-kundali-l{level}" for level in range(6)]
SYNASTRY_MODE = "partner-synastry"
MODES = [*KUNDALI_MODES, SYNASTRY_MODE]

GRAHAS = ["sun", "moon", "mars", "mercury", "jupiter", "venus", "saturn", "rahu", "ketu"]


class SourceShapeError(Exception):
    """A canonical source no longer matches what this script knows how to read."""


def fail(message: str) -> "None":
    raise SourceShapeError(message)


# --- mode documents ---------------------------------------------------------

KEY_RE = re.compile(r"^([A-Za-z_][A-Za-z0-9_-]*):(?:\s+(.*))?$")


def parse_scalar(text: str):
    text = text.strip()
    if text.startswith('"'):
        return json.loads(text)
    if len(text) >= 2 and text[0] == "'" and text[-1] == "'":
        return text[1:-1].replace("''", "'")
    if text.startswith("[") and text.endswith("]"):
        inner = text[1:-1].strip()
        return [parse_scalar(part) for part in inner.split(",")] if inner else []
    if re.fullmatch(r"-?\d+", text):
        return int(text)
    if re.fullmatch(r"-?\d+\.\d+", text):
        return float(text)
    return text


def parse_frontmatter(text: str, where: str):
    """Read the small YAML subset the mode documents use: nested maps, lists of
    scalars or maps, inline lists and double-quoted strings. Anything else is an
    error, not a guess."""
    rows = []
    for number, raw in enumerate(text.split("\n"), 1):
        if not raw.strip():
            continue
        if "\t" in raw or raw.lstrip().startswith("#"):
            fail(f"{where}:{number}: tabs and comments are outside the frontmatter subset")
        rows.append([len(raw) - len(raw.lstrip(" ")), raw.strip(), number])
    if not rows:
        fail(f"{where}: empty frontmatter")

    def node(i: int, indent: int):
        return sequence(i, indent) if rows[i][1].startswith("- ") else mapping(i, indent)

    def mapping(i: int, indent: int):
        out = {}
        while i < len(rows) and rows[i][0] == indent and not rows[i][1].startswith("- "):
            match = KEY_RE.match(rows[i][1])
            if not match:
                fail(f"{where}:{rows[i][2]}: expected `key: value`")
            key, rest = match.group(1), match.group(2)
            if key in out:
                fail(f"{where}:{rows[i][2]}: duplicate key {key}")
            i += 1
            if rest:
                out[key] = parse_scalar(rest)
            elif i < len(rows) and rows[i][0] > indent:
                out[key], i = node(i, rows[i][0])
            else:
                out[key] = None
        if i < len(rows) and rows[i][0] > indent:
            fail(f"{where}:{rows[i][2]}: unexpected indentation")
        return out, i

    def sequence(i: int, indent: int):
        out = []
        while i < len(rows) and rows[i][0] == indent and rows[i][1].startswith("- "):
            item = rows[i][1][2:].strip()
            if item[:1] not in ('"', "'", "[") and KEY_RE.match(item):
                rows[i] = [indent + 2, item, rows[i][2]]
                value, i = mapping(i, indent + 2)
            else:
                value, i = parse_scalar(item), i + 1
            out.append(value)
        if i < len(rows) and rows[i][0] > indent:
            fail(f"{where}:{rows[i][2]}: unexpected indentation")
        return out, i

    value, end = node(0, rows[0][0])
    if end != len(rows):
        fail(f"{where}:{rows[end][2]}: could not read this line")
    return value


def read_mode(root: Path, mode: str) -> dict:
    where = f"{MODES_SRC}/{mode}.md"
    text = (root / where).read_text(encoding="utf-8")
    match = re.match(r"^---\n(.*?)\n---\n(.*)$", text, re.S)
    if not match:
        fail(f"{where}: no frontmatter block")
    front = parse_frontmatter(match.group(1), where)
    sections = set(re.findall(r"^## (\S+)\s*$", match.group(2), re.M))

    def number_range(value, label):
        if not (isinstance(value, dict) and isinstance(value.get("min"), int) and isinstance(value.get("max"), int)):
            fail(f"{where}: {label} needs integer min and max")
        return {"min": value["min"], "max": value["max"]}

    if front.get("mode") != mode:
        fail(f"{where}: frontmatter mode is {front.get('mode')!r}")
    passes = front.get("pass_plan")
    if not isinstance(passes, list) or not passes:
        fail(f"{where}: pass_plan is missing")
    for entry in passes:
        if not (
            isinstance(entry, dict)
            and all(isinstance(entry.get(key), str) for key in ("id", "title", "template"))
            and isinstance(entry.get("target_words"), int)
        ):
            fail(f"{where}: a pass needs id, title, template and integer target_words")
        if entry["template"] not in sections:
            fail(f"{where}: pass {entry['id']} names template {entry['template']}, which has no section")
    weights = front.get("engine_overlay_weights")
    if not isinstance(weights, dict) or not all(isinstance(v, (int, float)) for v in weights.values()):
        fail(f"{where}: engine_overlay_weights is missing or not numeric")
    mandates = front.get("bridge_mandates")
    if not isinstance(mandates, list) or not all(isinstance(m, str) for m in mandates):
        fail(f"{where}: bridge_mandates must be a list of strings")
    if "overlay-rules" not in sections:
        fail(f"{where}: no overlay-rules section")

    variants = {}
    for band, variant in (front.get("register_variants") or {}).items():
        overrides = variant.get("overrides") or []
        for override in overrides:
            if override.get("template") not in sections:
                fail(f"{where}: register {band} overrides to a template with no section")
        variants[band] = {
            "target_words": number_range(variant.get("target_words"), f"register_variants.{band}.target_words"),
            "overrides": [{"pass_id": o["pass_id"], "template": o["template"]} for o in overrides],
        }

    return {
        "mode": mode,
        "file": f"modes/{mode}.md",
        "report_level": front.get("report_level"),
        "subjects": number_range(front.get("subject_count"), "subject_count"),
        "roles": front.get("roles") or [],
        "relationship_types": front.get("relationship_types") or [],
        # The orchestrator falls back to `descriptive` when a document names no policy.
        "voice_policy": front.get("jev_guardrail") or "descriptive",
        "target_words": number_range(front.get("target_words"), "target_words"),
        "register_variants": variants,
        "house_overlay": front.get("house_overlay") or [],
        "engine_overlay_weights": weights,
        "passes": [
            {"id": p["id"], "title": p["title"], "target_words": p["target_words"], "template": p["template"]}
            for p in passes
        ],
        "_text": text,
    }


# --- guardrails and voice rules, read from the pipeline's TypeScript -------


def read_regex_literal(text: str, start: int, where: str):
    """`text[start]` is the opening slash of a JavaScript regex literal."""
    i, in_class = start + 1, False
    while i < len(text):
        char = text[i]
        if char == "\\":
            i += 2
            continue
        if char == "\n":
            break
        if char == "[":
            in_class = True
        elif char == "]":
            in_class = False
        elif char == "/" and not in_class:
            end = i + 1
            while end < len(text) and text[end].isalpha():
                end += 1
            return {"source": text[start + 1 : i], "flags": text[i + 1 : end]}, end
        i += 1
    fail(f"{where}: unterminated regex literal near offset {start}")


def read_regex_array(text: str, i: int, where: str):
    """`i` is just past the opening bracket. Items are regex literals or `...NAME`."""
    items = []
    while i < len(text):
        if text[i] in " \t\r\n,":
            i += 1
        elif text.startswith("//", i):
            i = text.index("\n", i)
        elif text[i] == "]":
            return items, i + 1
        elif text.startswith("...", i):
            match = re.compile(r"\.\.\.([A-Z_][A-Z0-9_]*)").match(text, i)
            if not match:
                fail(f"{where}: unreadable spread near offset {i}")
            items.append({"spread": match.group(1)})
            i = match.end()
        elif text[i] == "/":
            literal, i = read_regex_literal(text, i, where)
            items.append(literal)
        else:
            fail(f"{where}: unexpected {text[i]!r} in a guardrail list near offset {i}")
    fail(f"{where}: guardrail list never closes")


def const_start(text: str, pattern: str, where: str) -> int:
    match = re.search(pattern, text)
    if not match:
        fail(f"{where}: could not find /{pattern}/")
    return match.end()


def python_check(literal: dict, where: str) -> dict:
    """The shipped checker runs these in Python: refuse syntax it would read differently."""
    source = literal["source"]
    if re.search(r"\(\?<[A-Za-z]|\\p\{|\\u\{|\\k<", source):
        fail(f"{where}: /{source}/ uses syntax Python's re module reads differently")
    try:
        re.compile(source)
    except re.error as error:
        fail(f"{where}: /{source}/ does not compile in Python: {error}")
    return literal


def read_guardrails(root: Path) -> dict:
    rubric = (root / RUBRIC_SRC).read_text(encoding="utf-8")
    orchestrator = (root / ORCHESTRATOR_SRC).read_text(encoding="utf-8")

    def array(name: str):
        start = const_start(rubric, rf"const {name}: RegExp\[\] = \[", RUBRIC_SRC)
        items, _ = read_regex_array(rubric, start, RUBRIC_SRC)
        if not items or any("spread" in item for item in items):
            fail(f"{RUBRIC_SRC}: {name} should be a plain list of regex literals")
        return [python_check(item, RUBRIC_SRC) for item in items]

    def single(name: str):
        start = const_start(rubric, rf"const {name} = (?=/)", RUBRIC_SRC)
        literal, _ = read_regex_literal(rubric, start, RUBRIC_SRC)
        return python_check(literal, RUBRIC_SRC)

    shared = {"GLOBAL_GUARDRAILS": "global", "DYAD_SYNASTRY_GUARDRAILS": "dyad"}
    lists = {label: array(name) for name, label in shared.items()}

    sections = {}
    i = const_start(rubric, r"const GUARDRAILS: Record<string, RegExp\[\]> = \{", RUBRIC_SRC)
    entry = re.compile(r"\s*(?:'([^']+)'|([A-Za-z_][A-Za-z0-9_]*)):\s*\[")
    while True:
        closing = re.compile(r"\s*\};").match(rubric, i)
        if closing:
            break
        match = entry.match(rubric, i)
        if not match:
            fail(f"{RUBRIC_SRC}: unreadable GUARDRAILS entry near offset {i}")
        items, i = read_regex_array(rubric, match.end(), RUBRIC_SRC)
        includes, extra = [], []
        for item in items:
            if "spread" in item:
                if item["spread"] not in shared:
                    fail(f"{RUBRIC_SRC}: GUARDRAILS spreads unknown list {item['spread']}")
                includes.append(shared[item["spread"]])
            else:
                extra.append(python_check(item, RUBRIC_SRC))
        sections[match.group(1) or match.group(2)] = {"includes": includes, "extra": extra}
        i = re.compile(r"\s*,?").match(rubric, i).end()
    if not sections:
        fail(f"{RUBRIC_SRC}: GUARDRAILS has no entries")

    voice = re.search(
        r"export const VOICE_RULES[^=]*=\s*\{\s*descriptive:\s*`(.*?)`,\s*'forecast-allowed':\s*`(.*?)`,\s*\};",
        orchestrator,
        re.S,
    )
    if not voice or "${" in voice.group(1) + voice.group(2):
        fail(f"{ORCHESTRATOR_SRC}: VOICE_RULES is not two plain template strings")
    disciplines = re.findall(r"^((?:Evidence|Date|Depth) discipline: .+)$", orchestrator, re.M)
    if [line.split(":")[0] for line in disciplines] != ["Evidence discipline", "Date discipline", "Depth discipline"]:
        fail(f"{ORCHESTRATOR_SRC}: expected the Evidence, Date and Depth discipline lines, in that order")
    if any("${" in line for line in disciplines):
        fail(f"{ORCHESTRATOR_SRC}: a discipline line now interpolates a value")

    return {
        "generated_by": SELF,
        "sources": [RUBRIC_SRC, ORCHESTRATOR_SRC],
        "voice_rules": {"descriptive": voice.group(1), "forecast-allowed": voice.group(2)},
        "disciplines": disciplines,
        "clause_break": single("CLAUSE_BREAK_RE"),
        "negation": single("NEGATION_RE"),
        "placeholder": single("PLACEHOLDER_RE"),
        "global": lists["global"],
        "dyad": lists["dyad"],
        "sections": sections,
    }


# --- engine list ------------------------------------------------------------


def read_engines(root: Path, modes: list[dict]) -> dict:
    registry = (root / REGISTRY_SRC).read_text(encoding="utf-8")
    match = re.search(r"pub const SUPPORTED_ENGINE_IDS: \[&str; (\d+)\] = \[(.*?)\];", registry, re.S)
    if not match:
        fail(f"{REGISTRY_SRC}: SUPPORTED_ENGINE_IDS not found")
    engine_ids = re.findall(r'"([^"]+)"', match.group(2))
    if len(engine_ids) != int(match.group(1)) or len(set(engine_ids)) != len(engine_ids):
        fail(f"{REGISTRY_SRC}: SUPPORTED_ENGINE_IDS does not hold {match.group(1)} distinct ids")

    fetcher = (root / FETCHER_SRC).read_text(encoding="utf-8")
    base = re.search(r"export const SELEMENE_BASE_URL = '(https://[^']+)';", fetcher)
    if not base:
        fail(f"{FETCHER_SRC}: SELEMENE_BASE_URL not found")

    weighted = {}
    for mode in modes:
        unknown = [e for e in mode["engine_overlay_weights"] if e not in engine_ids]
        if unknown:
            fail(f"{MODES_SRC}/{mode['mode']}.md weights engines the registry does not list: {unknown}")
        weighted[mode["mode"]] = mode["engine_overlay_weights"]
    kundali_sets = {tuple(weighted[mode]) for mode in KUNDALI_MODES}
    if len(kundali_sets) != 1:
        fail("the integrated kundali documents no longer weight the same engines; decide which list the facts step uses")

    return {
        "generated_by": SELF,
        "registry": {
            "source": REGISTRY_SRC,
            "symbol": "SUPPORTED_ENGINE_IDS",
            "engine_ids": engine_ids,
        },
        "default_base_url": {"source": FETCHER_SRC, "symbol": "SELEMENE_BASE_URL", "value": base.group(1)},
        "weighted_by_mode": weighted,
    }


# --- rendering --------------------------------------------------------------


def dump(value) -> str:
    return json.dumps(value, indent=2, ensure_ascii=False) + "\n"


def code(source: str) -> str:
    fence = "``" if "`" in source else "`"
    return f"{fence}{source}{fence}"


def thousands(n: int) -> str:
    return f"{n:,}"


def render_depths(modes: list[dict]) -> str:
    lines = [
        "| Depth | Mode document | People | Words for the whole reading (by register band where it differs) | Passes | Voice policy |",
        "|---|---|---|---|---|---|",
    ]
    for mode in modes:
        people = mode["subjects"]["min"] if mode["subjects"]["min"] == mode["subjects"]["max"] else (
            f"{mode['subjects']['min']} to {mode['subjects']['max']}"
        )
        words = f"{thousands(mode['target_words']['min'])} to {thousands(mode['target_words']['max'])}"
        bands = [
            f"{band}: {thousands(v['target_words']['min'])} to {thousands(v['target_words']['max'])}"
            for band, v in mode["register_variants"].items()
            if v["target_words"] != mode["target_words"]
        ]
        if bands:
            words += " (" + "; ".join(bands) + ")"
        label = mode["report_level"] if mode["mode"] in KUNDALI_MODES else f"Synastry ({mode['report_level']})"
        lines.append(
            f"| {label} | `{mode['file']}` | {people} | {words} | {len(mode['passes'])} | {mode['voice_policy']} |"
        )
    overrides = sorted(
        {
            (band, o["pass_id"], o["template"])
            for mode in modes
            for band, v in mode["register_variants"].items()
            for o in v["overrides"]
        }
    )
    if overrides:
        lines.append("")
        lines.append("Register overrides declared by these documents:")
        for band, pass_id, template in overrides:
            users = [m["report_level"] for m in modes if any(
                o["pass_id"] == pass_id and o["template"] == template
                for o in m["register_variants"].get(band, {}).get("overrides", [])
            )]
            lines.append(
                f"- register `{band}`, pass `{pass_id}`: use the section `## {template}` ({', '.join(users)})."
            )
    return "\n".join(lines)


def render_engines(engines: dict) -> str:
    kundali = engines["weighted_by_mode"][KUNDALI_MODES[0]]
    synastry = engines["weighted_by_mode"][SYNASTRY_MODE]
    registry = engines["registry"]

    def weights(mapping: dict) -> str:
        return ", ".join(f"`{engine}` {weight}" for engine, weight in mapping.items())

    return "\n".join(
        [
            f"- Integrated kundali, L0 to L5 ({len(kundali)} engines, with the weight each document gives): {weights(kundali)}.",
            f"- Partner synastry ({len(synastry)} engines, fetched for each person): {weights(synastry)}.",
            f"- Every engine id in the code registry ({len(registry['engine_ids'])}), read from `{registry['symbol']}` in "
            f"`{registry['source']}`: " + ", ".join(f"`{e}`" for e in registry["engine_ids"]) + ".",
        ]
    )


def render_curl(engines: dict) -> str:
    kundali = " ".join(engines["weighted_by_mode"][KUNDALI_MODES[0]])
    base = engines["default_base_url"]["value"]
    positions = ", ".join(f'"{graha}": 0.0' for graha in GRAHAS)
    return f"""```bash
# birth.json holds only the person's own details, for example (made-up placeholder values):
#   {{"birth_data": {{"name": "Example Person", "date": "2000-01-01", "time": "12:00",
#                   "latitude": 0.0, "longitude": 0.0, "timezone": "UTC"}}}}
# SELEMENE_API_KEY must already be set in the environment. Never type the key into a chat or a file.
SELEMENE_URL="${{SELEMENE_URL:-{base}}}"

for engine in {kundali}; do
  curl -sS -X POST "$SELEMENE_URL/api/v1/engines/$engine/calculate" \\
    -H "X-API-Key: $SELEMENE_API_KEY" -H "Content-Type: application/json" \\
    --data @birth.json -o "facts-$engine.json"
done

# The Vedic chart supplies the derived longitudes the lineage route needs. It requires a birth time.
curl -sS -X POST "$SELEMENE_URL/api/v1/charts/vedic" \\
  -H "X-API-Key: $SELEMENE_API_KEY" -H "Content-Type: application/json" \\
  --data @birth.json -o facts-vedic-chart.json

# lineage.json carries derived longitudes only, never birth data. Shape (placeholder numbers):
#   {{"subjects": [{{"id": "subject-1", "chart": {{"lagna": 0.0, "positions": {{{positions}}}}}}}]}}
# lagna is d1.special_points.lagna; each position is that graha's d1.planets[].longitude.
jq '{{subjects: [{{id: "subject-1", chart: {{lagna: .d1.special_points.lagna,
     positions: (.d1.planets | map({{(.name | ascii_downcase): .longitude}}) | add)}}}}]}}' \\
  facts-vedic-chart.json > lineage.json

curl -sS -X POST "$SELEMENE_URL/api/v1/charts/vedic-lineage" \\
  -H "X-API-Key: $SELEMENE_API_KEY" -H "Content-Type: application/json" \\
  --data @lineage.json -o facts-vedic-lineage.json
```"""


def render_voice(guardrails: dict) -> str:
    out = []
    for policy, text in guardrails["voice_rules"].items():
        out.append(f"**Voice policy `{policy}`**")
        out.append("")
        out.extend(f"> {line}" if line else ">" for line in text.split("\n"))
        out.append("")
    out.append("**Every pass, whatever the policy**")
    out.append("")
    out.extend(f"- {line}" for line in guardrails["disciplines"])
    return "\n".join(out)


def render_guardrails(guardrails: dict) -> str:
    def bullets(items: list[dict]) -> list[str]:
        return [f"- {code(item['source'])}" for item in items]

    names = {"global": "the global list", "dyad": "the dyad list"}
    out = [
        "Patterns are regular expressions, matched without regard to case.",
        "",
        "**Global list: every section of every reading (lifespan, death, medical)**",
        "",
        *bullets(guardrails["global"]),
        "",
        "**Dyad list: two-person sections (soulmate, destiny and outcome claims)**",
        "",
        *bullets(guardrails["dyad"]),
        "",
        "**By section, on top of the global list** (the section is the pass id)",
        "",
        "| Pass id | Also blocked |",
        "|---|---|",
    ]
    for section, rule in guardrails["sections"].items():
        parts = [names[name] for name in rule["includes"]]
        parts += [code(item["source"]).replace("|", "\\|") for item in rule["extra"]]
        out.append(f"| `{section}` | {', '.join(parts)} |")
    out += [
        "",
        "**What counts as ruled out, not asserted.** A match is ignored when a negation comes before it in the",
        "same clause. A clause starts after any match of "
        f"{code(guardrails['clause_break']['source'])}; a negation is any match of",
        f"{code(guardrails['negation']['source'])}.",
        "",
        f"**Unfilled slot.** Any text matching {code(guardrails['placeholder']['source'])} fails the section.",
    ]
    return "\n".join(out)


REGION_RE = re.compile(r"(<!-- generated:([a-z-]+):start -->\n)(.*?)(<!-- generated:\2:end -->)", re.S)


def fill_regions(skill_text: str, regions: dict[str, str]) -> str:
    seen = set()

    def replace(match: "re.Match[str]") -> str:
        name = match.group(2)
        if name not in regions:
            fail(f"{SKILL_DIR}/SKILL.md: unknown generated region {name}")
        seen.add(name)
        return f"{match.group(1)}{regions[name]}\n{match.group(4)}"

    filled = REGION_RE.sub(replace, skill_text)
    missing = sorted(set(regions) - seen)
    if missing:
        fail(f"{SKILL_DIR}/SKILL.md: missing generated region markers: {missing}")
    return filled


def render_prompt(skill_text: str, modes: list[dict]) -> str:
    body = re.sub(r"^---\n.*?\n---\n", "", skill_text, count=1, flags=re.S).lstrip("\n")
    out = [
        f"<!-- Generated by {SELF} from {SKILL_DIR}/SKILL.md and {MODES_SRC}/. Do not edit by hand. -->",
        "",
        "You are given the Selemene lens pack as one file, because you take no skill folder. Wherever the text",
        "below says `modes/<name>.md`, read the block of that name in the appendix. You have no `scripts/` folder:",
        "use the `curl` form of the facts step and apply the guardrail lists yourself by reading.",
        "",
        body.rstrip("\n"),
        "",
        "## Appendix: mode documents",
        "",
        "Each block is a byte copy of the canonical document. Delete the blocks for depths you will not write if",
        "your host limits prompt size.",
    ]
    for mode in modes:
        out += ["", f'<mode-document name="{mode["file"]}">', mode["_text"].rstrip("\n"), "</mode-document>"]
    return "\n".join(out) + "\n"


# --- build ------------------------------------------------------------------


def build(root: Path) -> tuple[dict[str, str], set[str]]:
    """Return every generated file as {repo-relative path: text} and the exact
    set of files the pack's modes/ folder may hold."""
    modes = [read_mode(root, mode) for mode in MODES]
    guardrails = read_guardrails(root)
    engines = read_engines(root, modes)

    skill_path = root / SKILL_DIR / "SKILL.md"
    if not skill_path.is_file():
        fail(f"{SKILL_DIR}/SKILL.md is missing; it holds the hand-written text around the generated regions")
    skill_text = fill_regions(
        skill_path.read_text(encoding="utf-8"),
        {
            "depths": render_depths(modes),
            "engines": render_engines(engines),
            "curl": render_curl(engines),
            "voice": render_voice(guardrails),
            "guardrails": render_guardrails(guardrails),
        },
    )

    files = {f"{SKILL_DIR}/modes/{mode['mode']}.md": mode["_text"] for mode in modes}
    mode_files = set(files)
    files[f"{SKILL_DIR}/reference/modes.json"] = dump(
        {"generated_by": SELF, "source": MODES_SRC, "modes": [{k: v for k, v in m.items() if k != "_text"} for m in modes]}
    )
    files[f"{SKILL_DIR}/reference/guardrails.json"] = dump(guardrails)
    files[f"{SKILL_DIR}/reference/engines.json"] = dump(engines)
    files[f"{SKILL_DIR}/SKILL.md"] = skill_text
    files[PROMPT_FILE] = render_prompt(skill_text, modes)
    return files, mode_files


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--check", action="store_true", help="compare only; exit 1 if a generated file differs")
    parser.add_argument(
        "--root",
        type=Path,
        default=Path(__file__).resolve().parents[3],
        help="repository root (default: the one this script sits in)",
    )
    args = parser.parse_args()
    root = args.root.resolve()

    try:
        files, mode_files = build(root)
    except (SourceShapeError, OSError, ValueError) as error:
        print(f"lens pack: cannot read a source: {error}", file=sys.stderr)
        return 2

    modes_dir = root / SKILL_DIR / "modes"
    strays = sorted(
        str(path.relative_to(root)) for path in modes_dir.glob("*") if str(path.relative_to(root)) not in mode_files
    ) if modes_dir.is_dir() else []

    if args.check:
        drift = []
        for relative, text in sorted(files.items()):
            path = root / relative
            if not path.is_file():
                drift.append(f"missing: {relative}")
            elif path.read_text(encoding="utf-8") != text:
                drift.append(f"differs from its sources: {relative}")
        drift += [f"not a pack mode document: {relative}" for relative in strays]
        if drift:
            print("lens pack: out of date. Run " + SELF + " and commit the result.")
            print("\n".join(f"- {line}" for line in drift))
            return 1
        print(f"lens pack: {len(files)} generated files match their sources.")
        return 0

    for relative in strays:
        print(f"lens pack: remove {relative}: it is not one of the pack's mode documents", file=sys.stderr)
    changed = 0
    for relative, text in sorted(files.items()):
        path = root / relative
        if path.is_file() and path.read_text(encoding="utf-8") == text:
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        changed += 1
        print(f"wrote {relative}")
    print(f"lens pack: {len(files)} generated files, {changed} written.")
    return 1 if strays else 0


if __name__ == "__main__":
    sys.exit(main())
