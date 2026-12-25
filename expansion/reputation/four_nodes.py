"""Run python four_nodes.py to inspect a synthetic EigenTrust example.

A trusts B, B trusts A and C equally, C trusts A, and D trusts only D.
The seed gives A and B equal weight. D has no incoming path from either.
With alpha = 0.15, round one moves (0.5, 0.5, 0, 0) to
0.85 * (0.25, 0.5, 0.25, 0) + 0.15 * (0.5, 0.5, 0, 0).
These scores illustrate the algorithm, not real collaborators.
"""

from math import isclose

SEED = (0.5, 0.5, 0.0, 0.0)
TRUST = (
    (0, 1, 0, 0),
    (0.5, 0, 0.5, 0),
    (1, 0, 0, 0),
    (0, 0, 0, 1),
)


def step(scores, alpha=0.15):
    return tuple(
        (1 - alpha) * sum(score * weight for score, weight in zip(scores, column))
        + alpha * prior
        for column, prior in zip(zip(*TRUST), SEED)
    )


if __name__ == "__main__":
    scores = SEED
    print("round     A         B         C         D")
    for iteration in range(1, 501):
        updated = step(scores)
        assert isclose(sum(updated), 1.0) and min(updated) >= 0
        assert updated[3] == 0
        converged = max(abs(a - b) for a, b in zip(updated, scores)) < 1e-12
        if iteration <= 3 or converged:
            print(f"{iteration:5}", *(f"{value:.7f}" for value in updated))
        if converged:
            break
        scores = updated
    else:
        raise RuntimeError("No convergence after 500 rounds")
