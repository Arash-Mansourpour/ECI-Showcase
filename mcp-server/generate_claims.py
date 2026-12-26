"""Print synthetic MCP requests. Try python generate_claims.py | python eci_verify_server.py."""

import argparse
import json
import random


def requests(count, seed):
    """Alternate correct answers and off-by-one answers, starting with a correct sum."""
    rng = random.Random(seed)
    for index in range(count):
        left, right = rng.randrange(100), rng.randrange(100)
        arguments = {"claim": f"{left} + {right}", "expected": str(left + right + index % 2)}
        yield {
            "jsonrpc": "2.0",
            "id": index + 1,
            "method": "tools/call",
            "params": {"name": "eci_verify", "arguments": arguments},
        }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, default=4)
    parser.add_argument("--seed", type=int, default=42)
    args = parser.parse_args()
    if args.count < 1:
        parser.error("--count must be positive")
    for request in requests(args.count, args.seed):
        print(json.dumps(request))
