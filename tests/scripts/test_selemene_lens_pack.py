"""Selemene lens pack: generated files, the facts step and the reading check.

Nothing here reaches the hosted API. The facts step talks to a stub on the
loopback interface, and every value is an obvious placeholder.
"""

from __future__ import annotations

import json
import shutil
import subprocess
import sys
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

from .conftest import REPO_ROOT, merged_env, run_python_script

BUILD = "plugins/selemene-engine/scripts/build-lens-pack.py"
SKILL = "plugins/selemene-engine/skills/selemene-lens"
PACK_SOURCES = [
    "packages/witness-pipeline/modes",
    "packages/witness-pipeline/src/orchestrator/rubric.ts",
    "packages/witness-pipeline/src/orchestrator/integrated.ts",
    "packages/witness-pipeline/src/selemene/fetcher.ts",
    "crates/noesis-orchestrator/src/lib.rs",
    "plugins/selemene-engine",
]
PLACEHOLDER_KEY = "placeholder-key-for-loopback-stub"
PLACEHOLDER_BIRTH = {
    "birth_data": {
        "name": "Example Person",
        "date": "2000-01-01",
        "time": "12:00",
        "latitude": 0.0,
        "longitude": 0.0,
        "timezone": "UTC",
    }
}
GRAHAS = ["Sun", "Moon", "Mars", "Mercury", "Jupiter", "Venus", "Saturn", "Rahu", "Ketu"]


def run_skill_script(name: str, *args: Path | str, env: dict[str, str] | None = None):
    return subprocess.run(
        [sys.executable, str(REPO_ROOT / SKILL / "scripts" / name), *[str(arg) for arg in args]],
        capture_output=True,
        text=True,
        check=False,
        env=merged_env(env or {}),
    )


class StubApi:
    """A loopback stand-in for the API that records what it was sent."""

    def __init__(self) -> None:
        stub = self
        self.requests: list[dict] = []

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self) -> None:  # noqa: N802 - name set by http.server
                body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                stub.requests.append({"path": self.path, "key": self.headers.get("X-API-Key"), "body": body})
                status, payload = stub.answer(self.path, body)
                raw = json.dumps(payload).encode()
                self.send_response(status)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(raw)))
                self.end_headers()
                self.wfile.write(raw)

            def log_message(self, *_: object) -> None:
                pass

        self.server = HTTPServer(("127.0.0.1", 0), Handler)
        self.url = f"http://127.0.0.1:{self.server.server_port}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def close(self) -> None:
        self.server.shutdown()
        self.server.server_close()

    @staticmethod
    def answer(path: str, body: dict) -> tuple[int, dict]:
        if path == "/api/v1/charts/vedic":
            planets = [{"name": name, "longitude": float(index)} for index, name in enumerate(GRAHAS, 1)]
            return 200, {"d1": {"special_points": {"lagna": 10.0}, "planets": planets}, "d9": {}}
        if path == "/api/v1/charts/vedic-lineage":
            return 200, {"schema": "noesis.vedic-lineage.v1", "profiles": [{"id": s["id"]} for s in body["subjects"]]}
        engine = path.split("/")[4]
        if engine == "transits":
            return 500, {"error": "stub failure"}
        if engine == "panchanga":
            return 200, {
                "engine_id": engine,
                "result": {"tithi_name": "Placeholder Tithi", "birth_time_assumed": False},
                "metadata": {"cached": True, "fallback_used": False},
            }
        if engine == "vimshottari":
            lords = {"mahadasha": "Venus", "antardasha": "Saturn", "pratyantardasha": "Moon"}
            return 200, {"engine_id": engine, "result": {"current_period": {k: {"planet": v} for k, v in lords.items()}}}
        return 200, {"engine_id": engine, "result": {}, "metadata": {"cached": False, "fallback_used": True}}


def test_generated_pack_matches_its_sources_and_reports_drift(tmp_path: Path) -> None:
    in_sync = run_python_script(BUILD, "--check")
    assert in_sync.returncode == 0, in_sync.stdout + in_sync.stderr

    for relative in PACK_SOURCES:
        source, target = REPO_ROOT / relative, tmp_path / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copytree(source, target) if source.is_dir() else shutil.copy2(source, target)
    canonical = tmp_path / "packages/witness-pipeline/modes/integrated-kundali-l3.md"
    canonical.write_text(canonical.read_text(encoding="utf-8") + "\nA canonical edit.\n", encoding="utf-8")

    drifted = run_python_script(BUILD, "--check", "--root", tmp_path)
    assert drifted.returncode == 1
    assert f"{SKILL}/modes/integrated-kundali-l3.md" in drifted.stdout
    assert "plugins/selemene-engine/prompts/selemene-lens.prompt.md" in drifted.stdout


def test_facts_dry_run_prints_the_requests_and_sends_nothing(tmp_path: Path) -> None:
    birth = tmp_path / "birth.json"
    birth.write_text(json.dumps(PLACEHOLDER_BIRTH), encoding="utf-8")
    stub = StubApi()
    try:
        result = run_skill_script(
            "fetch_facts.py", "--birth", birth, "--mode", "integrated-kundali-l3", "--dry-run",
            env={"SELEMENE_URL": stub.url, "SELEMENE_API_KEY": PLACEHOLDER_KEY},
        )
    finally:
        stub.close()

    assert result.returncode == 0, result.stderr
    assert stub.requests == []
    assert PLACEHOLDER_KEY not in result.stdout + result.stderr
    weighted = json.loads((REPO_ROOT / SKILL / "reference/engines.json").read_text(encoding="utf-8"))["weighted_by_mode"]
    for engine in weighted["integrated-kundali-l3"]:
        assert f"POST {stub.url}/api/v1/engines/{engine}/calculate" in result.stdout
    assert f"POST {stub.url}/api/v1/charts/vedic-lineage" in result.stdout


def test_facts_pass_responses_through_and_index_what_was_not_computed(tmp_path: Path) -> None:
    birth, out = tmp_path / "birth.json", tmp_path / "facts.json"
    birth.write_text(json.dumps(PLACEHOLDER_BIRTH), encoding="utf-8")
    stub = StubApi()
    try:
        result = run_skill_script(
            "fetch_facts.py", "--birth", birth, "--mode", "integrated-kundali-l3", "--out", out,
            env={"SELEMENE_URL": stub.url, "SELEMENE_API_KEY": PLACEHOLDER_KEY},
        )
    finally:
        stub.close()

    assert result.returncode == 0, result.stderr
    text = out.read_text(encoding="utf-8")
    facts = json.loads(text)
    engines = facts["subjects"][0]["engines"]

    # Responses are passed through as returned; a failure is recorded, not retried.
    assert engines["panchanga"] == StubApi.answer("/api/v1/engines/panchanga/calculate", {})[1]
    assert engines["transits"] == {"_not_computed": {"status": 500, "error": {"error": "stub failure"}}}
    paths = [request["path"] for request in stub.requests]
    assert len(paths) == len(set(paths)) == 8
    assert all(request["key"] == PLACEHOLDER_KEY for request in stub.requests)
    assert PLACEHOLDER_KEY not in text + result.stdout + result.stderr

    # The lineage request is built from the chart: derived longitudes and dasha lords, no birth data.
    lineage = next(r["body"] for r in stub.requests if r["path"] == "/api/v1/charts/vedic-lineage")
    assert lineage == {
        "subjects": [
            {
                "id": "subject-1",
                "chart": {"lagna": 10.0, "positions": {name.lower(): float(i) for i, name in enumerate(GRAHAS, 1)}},
                "active_periods": {"md": "venus", "ad": "saturn", "pd": "moon"},
            }
        ]
    }

    states = {(d["source"], d["path"]): d["state"] for d in facts["disclosures"]}
    assert states[("panchanga", "metadata.cached")] == "disclose"
    assert states[("panchanga", "result.birth_time_assumed")] == "ok"
    assert states[("gene-keys", "metadata.fallback_used")] == "disclose"
    assert states[("transits", "_not_computed")] == "disclose"


def test_reading_check_blocks_asserted_claims_and_allows_ruled_out_ones(tmp_path: Path) -> None:
    modes = json.loads((REPO_ROOT / SKILL / "reference/modes.json").read_text(encoding="utf-8"))["modes"]
    titles = [p["title"] for p in next(m for m in modes if m["mode"] == "partner-synastry")["passes"]]

    def reading(opening: str, closing: str) -> Path:
        bodies = [opening, "Two fields sit side by side.", "The pattern is present now.", closing]
        path = tmp_path / "reading.md"
        path.write_text("\n\n".join(f"## {t}\n\n{b}" for t, b in zip(titles, bodies)), encoding="utf-8")
        return path

    asserted = run_skill_script(
        "check_reading.py", reading("The chart shows a short lifespan.", "They are soulmates and will marry."),
        "--mode", "partner-synastry", "--json",
    )
    assert asserted.returncode == 1
    report = json.loads(asserted.stdout)
    assert [len(s["guardrail_violations"]) for s in report["sections"]] == [1, 0, 0, 2]

    ruled_out = run_skill_script(
        "check_reading.py",
        reading("This reading cannot predict lifespan or death.", "Nothing here says they are soulmates or will marry."),
        "--mode", "partner-synastry",
    )
    assert ruled_out.returncode == 0, ruled_out.stdout
