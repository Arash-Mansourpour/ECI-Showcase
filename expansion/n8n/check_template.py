"""Check the inactive sample workflow offline without executing node code.

Run python check_template.py [workflow.json]. Exit status 1 means invalid input.
"""

import argparse
import json
import sys
from pathlib import Path


def validate(workflow):
    if not isinstance(workflow, dict) or workflow.get("active") is not False:
        raise ValueError("Expected an inactive workflow")
    nodes = workflow.get("nodes")
    if not isinstance(nodes, list) or not nodes:
        raise ValueError("Expected a nonempty nodes list")
    names, ids, triggers = set(), set(), []
    for node in nodes:
        if not isinstance(node, dict) or not all(
            isinstance(node.get(k), str) and node[k].strip() for k in ("name", "id", "type")
        ):
            raise ValueError("Every node needs a name, id and type")
        if node["name"] in names or node["id"] in ids:
            raise ValueError(f"Duplicate node name or id at {node['name']}")
        names.add(node["name"])
        ids.add(node["id"])
        if node["type"] == "n8n-nodes-base.manualTrigger":
            triggers.append(node["name"])
    if len(triggers) != 1:
        raise ValueError("Expected one manual trigger")

    graph = {name: [] for name in names}
    connections = workflow.get("connections")
    if not isinstance(connections, dict):
        raise ValueError("Expected a connections object")
    for source, ports in connections.items():
        if source not in names or not isinstance(ports, dict) or not isinstance(ports.get("main"), list):
            raise ValueError(f"Invalid source or main output at {source}")
        for output in ports["main"]:
            if not isinstance(output, list):
                raise ValueError(f"Invalid connection list at {source}")
            for edge in output:
                target = edge.get("node") if isinstance(edge, dict) else None
                if not isinstance(target, str) or target not in graph:
                    raise ValueError(f"Unknown destination from {source}")
                graph[source].append(target)

    visited = set()
    pending = triggers.copy()
    while pending:
        name = pending.pop()
        if name not in visited:
            visited.add(name)
            pending.extend(graph[name])
    if names - visited:
        raise ValueError(f"Unreachable nodes: {sorted(names - visited)}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("path", type=Path, nargs="?",
                        default=Path(__file__).with_name("eci-bank-recon-template.json"))
    path = parser.parse_args().path
    try:
        validate(json.loads(path.read_text(encoding="utf-8")))
    except (OSError, ValueError) as error:
        sys.exit(f"{path}: {error}")
    print(f"OK {path.name}")
