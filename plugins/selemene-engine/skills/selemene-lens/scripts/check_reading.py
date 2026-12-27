#!/usr/bin/env python3
"""Check a written Selemene reading against the guardrails the pipeline blocks on.

    python3 scripts/check_reading.py reading.md --mode integrated-kundali-l3

Per section (a `## <pass title>` heading from the mode document):
  * guardrail: a blocked phrase is asserted, not ruled out, in the section;
  * placeholder: an unfilled template slot is still in the text;
  * and, for the whole reading, every pass of the plan has a section.

Exit 0: no blocker. Exit 1: at least one blocker. Exit 2: bad arguments.

The patterns and the negation rule come from `reference/guardrails.json`,
which is generated from the pipeline's `rubric.ts`. This script does not check
chart anchors, chart fidelity or leaked internals: SKILL.md says how to check
those by reading.

Standard library only.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

REFERENCE = Path(__file__).resolve().parent.parent / "reference"


def compile_rule(rule: dict) -> "re.Pattern[str]":
    # The pipeline re-compiles every rule case-insensitively before matching.
    return re.compile(rule["source"], re.IGNORECASE)


def normalise(heading: str) -> str:
    return re.sub(r"\s+", " ", heading).strip().lower()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("reading", type=Path, help="the reading, as Markdown")
    parser.add_argument("--mode", required=True, help="the mode document the reading follows")
    parser.add_argument("--json", action="store_true", help="print the report as JSON")
    args = parser.parse_args()

    guardrails = json.loads((REFERENCE / "guardrails.json").read_text(encoding="utf-8"))
    modes = {m["mode"]: m for m in json.loads((REFERENCE / "modes.json").read_text(encoding="utf-8"))["modes"]}
    if args.mode not in modes:
        print(f"check_reading: --mode must be one of: {', '.join(modes)}", file=sys.stderr)
        return 2
    try:
        text = args.reading.read_text(encoding="utf-8")
    except OSError as error:
        print(f"check_reading: {error}", file=sys.stderr)
        return 2

    clause_break = compile_rule(guardrails["clause_break"])
    negation = compile_rule(guardrails["negation"])
    placeholder = compile_rule(guardrails["placeholder"])
    shared = {name: [compile_rule(rule) for rule in guardrails[name]] for name in ("global", "dyad")}

    def rules_for(pass_id: str | None) -> list["re.Pattern[str]"]:
        section = guardrails["sections"].get(pass_id) if pass_id else None
        rules = list(shared["global"])
        if section:
            for name in section["includes"]:
                rules += shared[name]
            rules += [compile_rule(rule) for rule in section["extra"]]
        return rules

    def negated(body: str, index: int) -> bool:
        before = body[:index]
        start = 0
        for match in clause_break.finditer(before):
            start = match.end()
        return bool(negation.search(before[start:]))

    def asserted(rule: "re.Pattern[str]", body: str) -> str | None:
        for match in rule.finditer(body):
            if not negated(body, match.start()):
                return match.group(0)
        return None

    passes = modes[args.mode]["passes"]
    by_title = {normalise(p["title"]): p for p in passes}

    # Split on level-two headings; text before the first one is checked too.
    pieces = re.split(r"^## +(.+?)\s*$", text, flags=re.M)
    sections = [(None, pieces[0])] + [(pieces[i], pieces[i + 1]) for i in range(1, len(pieces), 2)]

    report, seen, unmatched, blockers = [], set(), [], 0
    for heading, body in sections:
        plan = by_title.get(normalise(heading)) if heading else None
        if heading and not plan:
            unmatched.append(heading)
        if plan:
            seen.add(plan["id"])
        if not heading and not body.strip():
            continue
        violations = []
        for rule in rules_for(plan["id"] if plan else None):
            hit = asserted(rule, body)
            if hit:
                violations.append({"pattern": rule.pattern, "text": hit})
        slot = placeholder.search(body)
        # Same count as the pipeline: tokens that hold a letter or a digit.
        words = sum(1 for token in body.split() if re.search(r"[^\W_]", token))
        entry = {
            "section": heading or "(before the first heading)",
            "pass_id": plan["id"] if plan else None,
            "words": words,
            "target_words": plan["target_words"] if plan else None,
            "guardrail_violations": violations,
            "unfilled_slot": slot.group(0) if slot else None,
        }
        blockers += len(violations) + (1 if slot else 0)
        report.append(entry)

    missing = [p["id"] for p in passes if p["id"] not in seen]
    blockers += len(missing)
    result = {
        "mode": args.mode,
        "passed": blockers == 0,
        "blockers": blockers,
        "missing_sections": missing,
        "unmatched_headings": unmatched,
        "sections": report,
        "not_checked_here": ["anchor contradictions", "chart fidelity", "leaked internals", "typed judge"],
    }

    if args.json:
        print(json.dumps(result, indent=2, ensure_ascii=False))
    else:
        for entry in report:
            target = f" of ~{entry['target_words']}" if entry["target_words"] else ""
            status = "FAIL" if entry["guardrail_violations"] or entry["unfilled_slot"] else "ok"
            print(f"[{status}] {entry['section']}: {entry['words']} words{target}")
            for violation in entry["guardrail_violations"]:
                print(f"       guardrail: \"{violation['text']}\" matches /{violation['pattern']}/")
            if entry["unfilled_slot"]:
                print(f"       unfilled slot: {entry['unfilled_slot']}")
        for pass_id in missing:
            print(f"[FAIL] no section for pass: {pass_id}")
        for heading in unmatched:
            print(f"[note] heading is not a pass title of this mode (global rules only): {heading}")
        print(f"\n{'PASSED' if blockers == 0 else 'FAILED'}: {blockers} blocker(s). "
              "Not checked here: anchors, chart fidelity, leaked internals, typed judge.")
    return 0 if blockers == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
