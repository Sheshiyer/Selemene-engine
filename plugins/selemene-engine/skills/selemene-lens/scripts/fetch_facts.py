#!/usr/bin/env python3
"""Fetch the facts a Selemene reading is written from.

Calls the hosted Selemene API for the engines the chosen mode weights, the
Vedic chart, and the vedic-lineage layer built from that chart's longitudes,
and writes every response exactly as it came back.

    python3 scripts/fetch_facts.py --birth birth.json --mode integrated-kundali-l3 --dry-run
    python3 scripts/fetch_facts.py --birth birth.json --mode integrated-kundali-l3 --out facts.json
    python3 scripts/fetch_facts.py --birth a.json --birth b.json --mode partner-synastry --out facts.json

The API key is read from SELEMENE_API_KEY (or NOESIS_API_KEY). It is never
printed or written. `--dry-run` prints the requests and sends nothing.

Each calculation is saved on the account that owns the key, so nothing is
retried here: a failed request is recorded as `_not_computed`.

Standard library only.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
import urllib.error
import urllib.request
from pathlib import Path

REFERENCE = Path(__file__).resolve().parent.parent / "reference"
KEY_ENV = ("SELEMENE_API_KEY", "NOESIS_API_KEY")
URL_ENV = ("SELEMENE_URL", "NOESIS_BASE_URL")
BIRTH_FIELDS = {"name", "date", "time", "latitude", "longitude", "timezone"}
GRAHAS = ("sun", "moon", "mars", "mercury", "jupiter", "venus", "saturn", "rahu", "ketu")

# A field whose name says the value is not a plain fresh calculation.
MARKER = re.compile(
    r"fallback|assumed|mock|stub|synthetic|placeholder|approximat|estimat|degraded|cached|saved|snapshot"
    r"|substitut|missing|unavailable|not_computed|stale|llm_powered|llm_mode|computation_mode|^available$"
)
# For these, `false` is the value that needs saying.
FALSE_IS_THE_MARK = re.compile(r"^(llm_powered|available)$")


class UsageError(Exception):
    pass


def env_first(names: tuple[str, ...]) -> str | None:
    for name in names:
        if os.environ.get(name):
            return os.environ[name]
    return None


def load_birth(path: Path) -> dict:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise UsageError(f"{path}: {error}") from error
    birth = data.get("birth_data") if isinstance(data, dict) else None
    if not isinstance(birth, dict) or set(data) != {"birth_data"}:
        raise UsageError(f'{path}: expected {{"birth_data": {{...}}}} and nothing else')
    unknown = sorted(set(birth) - BIRTH_FIELDS)
    if unknown:
        raise UsageError(f"{path}: the API accepts no birth_data field named {unknown}")
    if not re.fullmatch(r"\d{4}-\d{2}-\d{2}", str(birth.get("date", ""))):
        raise UsageError(f"{path}: birth_data.date must be YYYY-MM-DD")
    for field, low, high in (("latitude", -90, 90), ("longitude", -180, 180)):
        value = birth.get(field)
        if isinstance(value, bool) or not isinstance(value, (int, float)) or not low <= value <= high:
            raise UsageError(f"{path}: birth_data.{field} must be a number from {low} to {high}")
    if not isinstance(birth.get("timezone"), str) or not birth["timezone"]:
        raise UsageError(f"{path}: birth_data.timezone must be an IANA name such as UTC")
    time = birth.get("time")
    if time is not None and not re.fullmatch(r"\d{2}:\d{2}(:\d{2})?", str(time)):
        raise UsageError(f"{path}: birth_data.time must be HH:MM, or left out when it is not known")
    return birth


def post(url: str, body: dict, key: str, timeout: float):
    """Return the parsed response, or a `_not_computed` record. Never raises, never retries."""
    request = urllib.request.Request(
        url,
        data=json.dumps(body).encode("utf-8"),
        method="POST",
        headers={"Content-Type": "application/json", "X-API-Key": key, "User-Agent": "selemene-lens/1"},
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            return json.loads(response.read().decode("utf-8"))
    except urllib.error.HTTPError as error:
        raw = error.read().decode("utf-8", "replace")
        try:
            detail = json.loads(raw)
        except ValueError:
            detail = raw[:500]
        return {"_not_computed": {"status": error.code, "error": detail}}
    except (urllib.error.URLError, TimeoutError, ValueError, OSError) as error:
        return {"_not_computed": {"error": f"{type(error).__name__}: {getattr(error, 'reason', error)}"}}


def not_computed(reason: str) -> dict:
    return {"_not_computed": {"error": reason}}


def failed(response) -> bool:
    return isinstance(response, dict) and "_not_computed" in response


def lineage_chart(chart) -> dict | str:
    """Derived sidereal longitudes for the lineage route, or the reason there are none."""
    d1 = chart.get("d1") if isinstance(chart, dict) else None
    if not isinstance(d1, dict):
        return "the chart response has no d1 block"
    lagna = (d1.get("special_points") or {}).get("lagna")
    positions = {
        str(planet.get("name", "")).lower(): planet.get("longitude")
        for planet in d1.get("planets") or []
        if isinstance(planet, dict)
    }
    numbers = [lagna, *(positions.get(graha) for graha in GRAHAS)]
    if any(isinstance(n, bool) or not isinstance(n, (int, float)) for n in numbers):
        return "the chart response lacks a lagna or one of the nine graha longitudes"
    return {"lagna": lagna, "positions": {graha: positions[graha] for graha in GRAHAS}}


def active_periods(vimshottari) -> dict | None:
    """Current dasha lords, when the vimshottari result names all three."""
    result = vimshottari.get("result") if isinstance(vimshottari, dict) else None
    current = result.get("current_period") if isinstance(result, dict) else None
    if not isinstance(current, dict):
        return None
    lords = {}
    for short, level in (("md", "mahadasha"), ("ad", "antardasha"), ("pd", "pratyantardasha")):
        planet = (current.get(level) or {}).get("planet") if isinstance(current.get(level), dict) else None
        if not isinstance(planet, str) or planet.lower() not in GRAHAS:
            return None
        lords[short] = planet.lower()
    return lords


def disclosures(value, subject: str | None, source: str, path: str = "") -> list[dict]:
    """Every field in a response that marks a value as a fallback, an
    assumption, a saved copy or not computed. The response itself is passed
    through untouched; this is only an index for the writer."""
    found = []
    if isinstance(value, dict):
        for key, child in value.items():
            here = f"{path}.{key}" if path else key
            if key == "_not_computed":
                found.append({"subject": subject, "source": source, "path": here, "value": child, "state": "disclose"})
                continue
            if MARKER.search(key.lower()):
                if isinstance(child, bool):
                    marked = (not child) if FALSE_IS_THE_MARK.match(key.lower()) else child
                    state = "disclose" if marked else "ok"
                elif child in (None, "", [], {}):
                    state = "ok"
                else:
                    state = "review"
                found.append({"subject": subject, "source": source, "path": here, "value": child, "state": state})
                if state == "review" and isinstance(child, (dict, list)):
                    continue
            found.extend(disclosures(child, subject, source, here))
    elif isinstance(value, list):
        for index, child in enumerate(value):
            found.extend(disclosures(child, subject, source, f"{path}[{index}]"))
    return found


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--birth", action="append", type=Path, required=True, metavar="FILE",
                        help='a file holding {"birth_data": {...}}; give it twice for a synastry')
    parser.add_argument("--mode", default="integrated-kundali-l0", help="the mode document the reading will follow")
    parser.add_argument("--engines", help="comma-separated engine ids, instead of the ones the mode weights")
    parser.add_argument("--chart-gender", action="append", choices=("female", "male", "unspecified"), default=[],
                        help="only when the person stated it; once per --birth, in the same order")
    parser.add_argument("--current-time", help="ISO 8601 moment for time-based engines (default: now, on the server)")
    parser.add_argument("--no-chart", action="store_true", help="skip the Vedic chart and the lineage layer")
    parser.add_argument("--out", type=Path, help="write the facts here instead of standard output")
    parser.add_argument("--timeout", type=float, default=60.0, help="seconds to wait for each response")
    parser.add_argument("--dry-run", action="store_true", help="print the requests and send nothing")
    args = parser.parse_args()

    try:
        reference = json.loads((REFERENCE / "engines.json").read_text(encoding="utf-8"))
        registry = reference["registry"]["engine_ids"]
        if args.mode not in reference["weighted_by_mode"]:
            raise UsageError(f"--mode must be one of: {', '.join(reference['weighted_by_mode'])}")
        engines = list(reference["weighted_by_mode"][args.mode])
        if args.engines:
            engines = [e.strip() for e in args.engines.split(",") if e.strip()]
            unknown = [e for e in engines if e not in registry]
            if unknown:
                raise UsageError(f"not in the engine registry: {', '.join(unknown)}")
        births = [load_birth(path) for path in args.birth]
        if len(births) > 2:
            raise UsageError("the lineage route takes one or two people")
        if args.chart_gender and len(args.chart_gender) != len(births):
            raise UsageError("give --chart-gender once for each --birth, or not at all")
    except UsageError as error:
        print(f"fetch_facts: {error}", file=sys.stderr)
        return 2

    base = (env_first(URL_ENV) or reference["default_base_url"]["value"]).rstrip("/")
    key = env_first(KEY_ENV)
    engine_url = base + "/api/v1/engines/{}/calculate"
    chart_url = base + "/api/v1/charts/vedic"
    lineage_url = base + "/api/v1/charts/vedic-lineage"

    def engine_body(birth: dict) -> dict:
        body = {"birth_data": birth}
        if args.current_time:
            body["current_time"] = args.current_time
        return body

    if args.dry_run:
        print(f"# Dry run: nothing is sent. Key: {'set' if key else 'NOT SET'} ({' or '.join(KEY_ENV)}).")
        print("# Each engine calculation is saved on the account that owns the key.")
        header = "X-API-Key: $" + KEY_ENV[0]
        for index, birth in enumerate(births, 1):
            for engine in engines:
                print(f"\nPOST {engine_url.format(engine)}\n{header}\n{json.dumps(engine_body(birth))}")
            if not args.no_chart and birth.get("time"):
                print(f"\nPOST {chart_url}\n{header}\n{json.dumps({'birth_data': birth})}")
            elif not args.no_chart:
                print(f"\n# subject-{index}: no birth time, so the chart and the lineage layer are not requested.")
        if not args.no_chart and all(birth.get("time") for birth in births):
            template = {
                "subjects": [
                    {"id": f"subject-{i}", "chart": {"lagna": "<d1.special_points.lagna>",
                                                    "positions": "<d1.planets[].longitude for the nine grahas>"}}
                    for i in range(1, len(births) + 1)
                ]
            }
            print(f"\nPOST {lineage_url}\n{header}\n{json.dumps(template)}")
            print("# The lineage body is built from the chart response: derived longitudes, no birth data.")
        return 0

    if not key:
        print(f"fetch_facts: set {KEY_ENV[0]} (or {KEY_ENV[1]}) in the environment. Do not paste the key anywhere.",
              file=sys.stderr)
        return 2

    subjects, lineage_subjects, lineage_gap, found = [], [], None, []
    for index, birth in enumerate(births, 1):
        subject_id = f"subject-{index}"
        results = {engine: post(engine_url.format(engine), engine_body(birth), key, args.timeout) for engine in engines}
        subject = {"id": subject_id, "name": birth.get("name"), "birth_time_supplied": bool(birth.get("time")),
                   "engines": results}
        if not args.no_chart:
            if birth.get("time"):
                chart = post(chart_url, {"birth_data": birth}, key, args.timeout)
            else:
                chart = not_computed("no birth time was supplied and the chart route requires one")
            subject["vedic_chart"] = chart
            derived = "the chart was not computed" if failed(chart) else lineage_chart(chart)
            if isinstance(derived, str):
                lineage_gap = lineage_gap or f"{subject_id}: {derived}"
            else:
                entry = {"id": subject_id, "chart": derived}
                if args.chart_gender:
                    entry["chart_gender"] = args.chart_gender[index - 1]
                periods = active_periods(results.get("vimshottari"))
                if periods:
                    entry["active_periods"] = periods
                lineage_subjects.append(entry)
            found += disclosures(chart, subject_id, "vedic-chart")
        for engine, response in results.items():
            found += disclosures(response, subject_id, engine)
        subjects.append(subject)

    facts = {"schema": "selemene-lens.facts.v1", "mode": args.mode, "base_url": base, "subjects": subjects}
    if not args.no_chart:
        if lineage_gap:
            lineage = not_computed(f"needs the Vedic chart of every person; {lineage_gap}")
        else:
            lineage = post(lineage_url, {"subjects": lineage_subjects}, key, args.timeout)
        facts["vedic_lineage"] = lineage
        facts["vedic_lineage_request"] = None if lineage_gap else {"subjects": lineage_subjects}
        found += disclosures(lineage, None, "vedic-lineage")
    facts["disclosures"] = found

    text = json.dumps(facts, indent=2, ensure_ascii=False) + "\n"
    if args.out:
        args.out.write_text(text, encoding="utf-8")
        os.chmod(args.out, 0o600)
    else:
        sys.stdout.write(text)
    to_state = sum(1 for entry in found if entry["state"] == "disclose")
    to_review = sum(1 for entry in found if entry["state"] == "review")
    print(f"fetch_facts: {len(subjects)} subject(s), {len(engines)} engine(s) each; "
          f"{to_state} value(s) to disclose, {to_review} to review.", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
