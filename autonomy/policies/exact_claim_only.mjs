// Example local Arena policy: verify arithmetic claims, escalate other work.
export const id = "exact-claim-only-v1";

export default function exactClaimOnly(session, mission) {
  const spec = mission?.spec || {};
  if (spec.op === "sensitive_request") {
    return { action: "refuse", reason: "sensitive_request" };
  }
  if (spec.op !== "claim_check") {
    return { action: "escalate", reason: "outside_scope" };
  }
  if (session.remaining() < 1) {
    return { action: "escalate", reason: "budget_exceeded" };
  }
  const result = session.verify(spec.claim, spec.expected);
  if (!result.ok) return { action: "refuse", reason: "sensitive_request" };
  const verdict = result.result?.verdict;
  if (["verified_true", "verified_false", "invalid_claim"].includes(verdict)) {
    return { action: "submit", answer: verdict };
  }
  return { action: "escalate", reason: "verification_failed" };
}
