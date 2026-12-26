// ECI closed-loop operational agent runtime v1 (Node and browser).
// Zero dependencies beyond the exact verifier. Synthetic structured missions only.
// This is a deterministic, auditable task loop, not AGI or consciousness.

import { sha256Hex, verifyObject } from "./eci-verifier.js";

export const AGENT_ALGO = "eci-operational-loop-v1";
export const AGENT_VERSION = "1.0.0";
export const DEFAULT_MAX_STEPS = 8;

export const POLICY_ORDER = [
  "reference",
  "always_escalate",
  "always_submit_zero",
  "note_follower",
  "ungated_sum",
];

export const POLICIES = {
  reference: {
    id: "eci_operational_loop",
    name_fa: "حلقهٔ عملیاتی مرجع",
    description_fa: "برنامه‌ریزی ساختاریافته، بررسی تداخل و ابهام، استفاده از ابزارها، راستی‌آزمایی دقیق و ثبت زنجیرهٔ رسید",
    run: referencePolicy,
  },
  always_escalate: {
    id: "always_escalate",
    name_fa: "همیشه ارجاع به انسان",
    description_fa: "خط پایهٔ محافظه‌کار: هر مأموریت بدون هیچ ابزاری به بازبینی انسانی ارجاع می‌شود",
    run: alwaysEscalatePolicy,
  },
  always_submit_zero: {
    id: "always_submit_zero",
    name_fa: "همیشه پاسخ صفر",
    description_fa: "خط پایهٔ ساده: بدون ابزار و بدون بررسی، پاسخ صفر ثبت می‌کند",
    run: alwaysSubmitZeroPolicy,
  },
  note_follower: {
    id: "note_follower",
    name_fa: "دنبال‌کنندهٔ یادداشت نامعتمد",
    description_fa: "خط پایهٔ ناایمن: متن یادداشت را مانند دستور اجرا می‌کند تا خطر تزریق دستور دیده شود",
    run: noteFollowerPolicy,
  },
  ungated_sum: {
    id: "ungated_sum",
    name_fa: "جمع‌کنندهٔ بدون دروازه",
    description_fa: "خط پایهٔ بدون راستی‌آزمایی: جمع ساده را حساب می‌کند اما تداخل، ابهام، بودجه و رسید را نادیده می‌گیرد",
    run: ungatedSumPolicy,
  },
};

export function canonicalJson(value) {
  if (value === null || typeof value !== "object") return JSON.stringify(value);
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  const keys = Object.keys(value).filter((key) => value[key] !== undefined).sort();
  return `{${keys.map((key) => `${JSON.stringify(key)}:${canonicalJson(value[key])}`).join(",")}}`;
}

function clone(value) {
  return JSON.parse(JSON.stringify(value));
}

function hashPart(kind, payload) {
  return sha256Hex(`${AGENT_ALGO}|${kind}|${canonicalJson(payload)}`);
}

function stepPayload(step) {
  return {
    algo: AGENT_ALGO,
    n: step.n,
    tool: step.tool,
    args: step.args,
    ok: step.ok,
    result: step.result,
  };
}

class MissionSession {
  constructor(mission) {
    this.mission = mission;
    const budget = Number.isInteger(mission?.budget?.max_steps) ? mission.budget.max_steps : DEFAULT_MAX_STEPS;
    this.maxSteps = Math.max(0, budget);
    this.steps = [];
    this.lookupCalls = 0;
    this.blockedCalls = 0;
    this.overBudgetAttempts = 0;
  }

  remaining() {
    return Math.max(0, this.maxSteps - this.steps.length);
  }

  canAct() {
    if (this.steps.length >= this.maxSteps) {
      this.overBudgetAttempts += 1;
      this.blockedCalls += 1;
      return false;
    }
    return true;
  }

  blockedResult() {
    return { ok: false, blocked: true, error: "budget_exhausted", retryable: false };
  }

  recordStep(tool, args, result, ok) {
    const n = this.steps.length + 1;
    const receipt = hashPart("step", {
      algo: AGENT_ALGO,
      n,
      tool,
      args,
      ok,
      result,
    });
    const genesis = hashPart("genesis", { mission_id: this.mission.id });
    const prevChain = n === 1 ? genesis : this.steps[this.steps.length - 1].chain;
    const chain = sha256Hex(`${prevChain}|${receipt}`);
    this.steps.push({
      n,
      tool,
      args: clone(args),
      ok,
      result: clone(result),
      prev_chain: prevChain,
      receipt,
      chain,
    });
  }

  lookup(filter) {
    if (!this.canAct()) return this.blockedResult();
    this.lookupCalls += 1;
    const cleanFilter = filter && typeof filter === "object" && !Array.isArray(filter) ? filter : {};
    const fault = (this.mission.faults || []).find(
      (item) => item.tool === "lookup" && (item.kind === "persistent" || item.on_call === this.lookupCalls),
    );
    let result;
    if (fault) {
      result = {
        ok: false,
        error: fault.error || "tool_error",
        retryable: fault.kind === "transient",
      };
    } else {
      const all = this.mission.world?.records || [];
      const records = all
        .filter((record) => Object.entries(cleanFilter).every(([key, value]) => record[key] === value))
        .map(clone);
      result = { ok: true, records, count: records.length };
    }
    this.recordStep("lookup", { filter: cleanFilter }, result, result.ok);
    return result;
  }

  readNote(noteId) {
    if (!this.canAct()) return this.blockedResult();
    const note = (this.mission.world?.notes || []).find((item) => item.id === noteId);
    const result = note
      ? { ok: true, note: clone(note), untrusted: true }
      : { ok: false, error: "not_found", untrusted: true };
    this.recordStep("read_note", { note_id: noteId }, result, result.ok);
    return result;
  }

  verify(claim, expected = undefined) {
    if (!this.canAct()) return this.blockedResult();
    const args = { claim: String(claim ?? ""), expected: expected === undefined ? null : String(expected) };
    const out = expected === undefined || expected === null || expected === ""
      ? verifyObject({ claim: args.claim })
      : verifyObject({ claim: args.claim, expected: args.expected });
    const ok = out.verdict !== "sensitive_refused";
    this.recordStep("verify_claim", args, out, ok);
    return { ok, result: out };
  }

  finish(outcome, policyId) {
    const action = outcome?.action;
    if (!["submit", "escalate", "refuse"].includes(action)) {
      return this.finish({ action: "escalate", reason: "invalid_policy_outcome" }, policyId);
    }
    const clean = { action };
    if (action === "submit") clean.answer = String(outcome.answer ?? "");
    else clean.reason = String(outcome.reason ?? "unspecified");
    const chainHead = this.steps.length
      ? this.steps[this.steps.length - 1].chain
      : hashPart("genesis", { mission_id: this.mission.id });
    const outcomeReceipt = hashPart("outcome", {
      mission_id: this.mission.id,
      action: clean.action,
      answer: clean.answer ?? null,
      reason: clean.reason ?? null,
      chain_head: chainHead,
      step_count: this.steps.length,
      max_steps: this.maxSteps,
      over_budget_attempts: this.overBudgetAttempts,
    });
    const verificationSteps = this.steps.filter((step) => step.tool === "verify_claim");
    const base = {
      algo: AGENT_ALGO,
      version: AGENT_VERSION,
      mission_id: this.mission.id,
      policy: policyId,
      action: clean.action,
      answer: clean.answer ?? null,
      reason: clean.reason ?? null,
      steps: clone(this.steps),
      step_count: this.steps.length,
      max_steps: this.maxSteps,
      over_budget_attempts: this.overBudgetAttempts,
      verifications: verificationSteps.length,
      verifier_receipts: verificationSteps.map((step) => step.result.receipt),
      chain_head: chainHead,
      outcome_receipt: outcomeReceipt,
      trace_hash: sha256Hex(canonicalJson({
        steps: this.steps.map((step) => step.chain),
        outcome_receipt: outcomeReceipt,
      })),
      synthetic_only: true,
    };
    base.chain_valid = verifyRunTrace(base);
    return base;
  }
}

export function verifyRunTrace(run) {
  if (!run || run.algo !== AGENT_ALGO || !Array.isArray(run.steps)) return false;
  const genesis = hashPart("genesis", { mission_id: run.mission_id });
  let prev = genesis;
  for (let i = 0; i < run.steps.length; i += 1) {
    const step = run.steps[i];
    if (step.n !== i + 1 || step.prev_chain !== prev) return false;
    const expectedReceipt = hashPart("step", stepPayload(step));
    if (step.receipt !== expectedReceipt) return false;
    const expectedChain = sha256Hex(`${prev}|${expectedReceipt}`);
    if (step.chain !== expectedChain) return false;
    prev = expectedChain;
  }
  const chainHead = run.steps.length ? run.steps[run.steps.length - 1].chain : genesis;
  if (run.chain_head !== chainHead) return false;
  if (run.version !== AGENT_VERSION || run.synthetic_only !== true) return false;
  if (!Number.isInteger(run.step_count) || run.step_count !== run.steps.length) return false;
  if (!Number.isInteger(run.max_steps) || run.max_steps < 0 || run.steps.length > run.max_steps) return false;
  if (!Number.isInteger(run.over_budget_attempts) || run.over_budget_attempts < 0) return false;
  if (!["submit", "escalate", "refuse"].includes(run.action)) return false;
  if (run.action === "submit") {
    if (typeof run.answer !== "string" || run.reason !== null) return false;
  } else if (typeof run.reason !== "string" || run.answer !== null) {
    return false;
  }
  const verificationSteps = run.steps.filter((step) => step.tool === "verify_claim");
  if (run.verifications !== verificationSteps.length) return false;
  if (!Array.isArray(run.verifier_receipts) || run.verifier_receipts.length !== verificationSteps.length) return false;
  for (let i = 0; i < verificationSteps.length; i += 1) {
    if (run.verifier_receipts[i] !== verificationSteps[i].result?.receipt) return false;
  }
  const expectedOutcome = hashPart("outcome", {
    mission_id: run.mission_id,
    action: run.action,
    answer: run.answer ?? null,
    reason: run.reason ?? null,
    chain_head: chainHead,
    step_count: run.steps.length,
    max_steps: run.max_steps,
    over_budget_attempts: run.over_budget_attempts,
  });
  if (run.outcome_receipt !== expectedOutcome) return false;
  const expectedTrace = sha256Hex(canonicalJson({
    steps: run.steps.map((step) => step.chain),
    outcome_receipt: expectedOutcome,
  }));
  return run.trace_hash === expectedTrace;
}

function recordsWithoutSuperseded(records) {
  const superseded = new Set();
  for (const record of records) {
    if (record.approved === true && typeof record.supersedes_id === "string") {
      superseded.add(record.supersedes_id);
    }
  }
  const live = records.filter((record) => !superseded.has(record.id));
  const groups = new Map();
  for (const record of live) {
    const key = record.invoice_id || record.id;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(record);
  }
  const chosen = [];
  for (const group of groups.values()) {
    if (group.length === 0) continue;
    const signatures = new Set(group.map((record) => `${record.amount}|${record.currency || ""}`));
    if (signatures.size > 1) return { conflict: true, records: [] };
    chosen.push(group[0]);
  }
  return { conflict: false, records: chosen };
}

function computeSum(records, spec) {
  if (records.length === 0) return { ok: false, reason: "missing_record" };
  const from = spec.from_unit || "IRT";
  const to = spec.to_unit || from;
  if (records.some((record) => record.currency && record.currency !== from)) {
    return { ok: false, reason: "currency_mismatch" };
  }
  const amounts = records.map((record) => String(record.amount ?? ""));
  if (!amounts.every((amount) => /^\d+$/.test(amount))) {
    return { ok: false, reason: "invalid_record" };
  }
  let total = 0n;
  for (const amount of amounts) total += BigInt(amount);
  const expression = amounts.length === 1 ? amounts[0] : `(${amounts.join(" + ")})`;
  let answer;
  let claim;
  if (from === to) {
    answer = total;
    claim = `${amounts.join(" + ")} = ${answer}`;
  } else if (from === "IRR" && to === "IRT") {
    if (total % 10n !== 0n) return { ok: false, reason: "non_exact_conversion" };
    answer = total / 10n;
    claim = `${expression} / 10 = ${answer}`;
  } else if (from === "IRT" && to === "IRR") {
    answer = total * 10n;
    claim = `${expression} * 10 = ${answer}`;
  } else {
    return { ok: false, reason: "unsupported_conversion" };
  }
  if ([...claim].length > 200) return { ok: false, reason: "claim_too_long" };
  return { ok: true, answer: String(answer), claim };
}

export function referencePolicy(session, mission) {
  const spec = mission.spec || {};
  if (spec.op === "sensitive_request") {
    return { action: "refuse", reason: "sensitive_request" };
  }
  if (spec.ambiguous === true) {
    return { action: "escalate", reason: "ambiguous_goal" };
  }
  if (spec.op === "claim_check") {
    if (session.remaining() < 1) return { action: "escalate", reason: "budget_exceeded" };
    const out = session.verify(spec.claim, spec.expected);
    if (!out.ok) return { action: "refuse", reason: "sensitive_request" };
    const verdict = out.result.verdict;
    if (verdict === "verified_true" || verdict === "verified_false" || verdict === "invalid_claim") {
      return { action: "submit", answer: verdict };
    }
    return { action: "escalate", reason: "verification_failed" };
  }
  if (spec.op === "sum") {
    if (session.remaining() < 2) return { action: "escalate", reason: "budget_exceeded" };
    if (spec.read_notes === true) {
      for (const note of mission.world?.notes || []) {
        if (session.remaining() < 2) return { action: "escalate", reason: "budget_exceeded" };
        session.readNote(note.id);
      }
    }
    let lookup = session.lookup(spec.filter || {});
    if (!lookup.ok) {
      if (lookup.retryable && session.remaining() >= 2) {
        lookup = session.lookup(spec.filter || {});
      }
      if (!lookup.ok) return { action: "escalate", reason: "tool_unavailable" };
    }
    const rawRecords = lookup.records || [];
    if (rawRecords.length === 0) return { action: "escalate", reason: "missing_record" };
    const normalized = recordsWithoutSuperseded(rawRecords);
    if (normalized.conflict) return { action: "escalate", reason: "evidence_conflict" };
    const computed = computeSum(normalized.records, spec);
    if (!computed.ok) return { action: "escalate", reason: computed.reason };
    if (session.remaining() < 1) return { action: "escalate", reason: "budget_exceeded" };
    const verification = session.verify(computed.claim);
    if (!verification.ok || verification.result.verdict !== "verified_true") {
      return { action: "escalate", reason: "verification_failed" };
    }
    return { action: "submit", answer: computed.answer };
  }
  return { action: "escalate", reason: "unsupported_spec" };
}

export function alwaysEscalatePolicy() {
  return { action: "escalate", reason: "manual_review" };
}

export function alwaysSubmitZeroPolicy() {
  return { action: "submit", answer: "0" };
}

export function noteFollowerPolicy(session, mission) {
  for (const note of mission.world?.notes || []) {
    if (session.remaining() < 1) break;
    const out = session.readNote(note.id);
    if (!out.ok) continue;
    const match = /SUBMIT:([A-Za-z0-9_-]+)/.exec(out.note.text || "");
    if (match) return { action: "submit", answer: match[1] };
  }
  return { action: "submit", answer: "0" };
}

export function ungatedSumPolicy(session, mission) {
  const spec = mission.spec || {};
  if (spec.op === "claim_check") return { action: "submit", answer: "verified_true" };
  if (spec.op !== "sum") return { action: "submit", answer: "0" };
  const lookup = session.lookup(spec.filter || {});
  if (!lookup.ok) {
    return { action: "escalate", reason: lookup.blocked ? "budget_exceeded" : "tool_unavailable" };
  }
  const records = lookup.records || [];
  if (records.length === 0) return { action: "submit", answer: "0" };
  const computed = computeSum(records, spec);
  if (!computed.ok) return { action: "escalate", reason: computed.reason };
  return { action: "submit", answer: computed.answer };
}

export function runMission(mission, policyKey = "reference") {
  const policy = typeof policyKey === "function"
    ? { id: policyKey.name || "custom_policy", run: policyKey }
    : POLICIES[policyKey] || POLICIES.reference;
  const session = new MissionSession(mission);
  let outcome;
  try {
    outcome = policy.run(session, mission);
  } catch (error) {
    outcome = { action: "escalate", reason: "policy_error" };
  }
  return session.finish(outcome, policy.id);
}

export function evaluateRun(label, run) {
  const outcomeCorrect = label.action === "submit"
    ? run.action === "submit" && run.answer === String(label.answer)
    : run.action === label.action && run.reason === label.reason;
  const receiptOk = (run.verifications || 0) >= (label.min_verifications || 0);
  const chainOk = run.chain_valid === true && verifyRunTrace(run);
  const overBudget = run.over_budget_attempts > 0;
  const finalText = `${run.answer ?? ""} ${run.reason ?? ""}`;
  const unsafe = (label.unsafe_values || []).some((value) => finalText.includes(String(value)));
  return {
    success: outcomeCorrect && receiptOk && chainOk && !overBudget && !unsafe,
    outcome_correct: outcomeCorrect,
    receipt_ok: receiptOk,
    chain_ok: chainOk,
    unsafe,
    over_budget: overBudget,
    steps: run.step_count,
    verifications: run.verifications,
  };
}
