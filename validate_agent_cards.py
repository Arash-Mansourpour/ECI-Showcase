"""Run python validate_agent_cards.py to check both published card formats offline."""

import json
import sys
from pathlib import Path
from urllib.parse import urlsplit


def require(condition, field):
    if not condition:
        raise ValueError(f"Missing or invalid {field}")


def validate(card, *, discovery):
    require(isinstance(card, dict), "card")
    for key in ("name", "version", "description"):
        require(isinstance(card.get(key), str) and card[key].strip(), key)
    require(isinstance(card.get("capabilities"), dict), "capabilities")
    skills = card.get("skills")
    require(isinstance(skills, list) and skills, "skills")
    seen = set()
    for i, skill in enumerate(skills):
        require(isinstance(skill, dict), f"skills[{i}]")
        for key in ("id", "name", "description"):
            require(isinstance(skill.get(key), str) and skill[key].strip(), f"skills[{i}].{key}")
        require(skill["id"] not in seen, f"duplicate skill {skill['id']}")
        seen.add(skill["id"])

    endpoints = card.get("supportedInterfaces") if discovery else [card]
    require(isinstance(endpoints, list) and endpoints, "supportedInterfaces")
    for i, endpoint in enumerate(endpoints):
        require(isinstance(endpoint, dict), f"interface {i}")
        url = endpoint.get("url")
        require(isinstance(url, str), "url")
        parsed = urlsplit(url)
        require(parsed.scheme in {"http", "https"} and parsed.hostname, f"url {url!r}")


if __name__ == "__main__":
    root = Path(__file__).resolve().parent
    failed = False
    for path in (root / "agent-card.json", root / ".well-known/agent-card.json"):
        try:
            validate(json.loads(path.read_text(encoding="utf-8")), discovery=path.parent != root)
        except (ValueError, OSError) as error:
            print(f"{path}: {error}", file=sys.stderr)
            failed = True
        else:
            print(f"OK {path.relative_to(root)}")
    sys.exit(int(failed))
