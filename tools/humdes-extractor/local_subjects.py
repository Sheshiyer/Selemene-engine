"""The two family subjects for the family extractor scripts.

They are real people, so their names, birth details and folder names are not in
the repository. Copy `subjects.example.json` to
`~/.config/selemene/humdes-subjects.json` (or point `HUMDES_SUBJECTS_FILE` at
your copy) and fill it in. Never commit the filled-in file.
"""

from __future__ import annotations

import json
import os
from pathlib import Path

DEFAULT_PATH = Path.home() / ".config/selemene/humdes-subjects.json"


def load_subjects(required: bool = True) -> tuple[dict, dict]:
    """Return (mother, father). With required=False a missing file gives two empty dicts."""
    path = Path(os.environ.get("HUMDES_SUBJECTS_FILE", DEFAULT_PATH)).expanduser()
    if not path.exists():
        if not required:
            return {}, {}
        raise SystemExit(
            f"Subjects file not found: {path}\n"
            "Copy tools/humdes-extractor/subjects.example.json there and fill it in."
        )
    data = json.loads(path.read_text())
    return data["mother"], data["father"]
