#!/usr/bin/env node
// Local, public-suite runner for trusted community policy modules.
// It is not a sandbox and must never execute untrusted submissions on a server.
import { readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import {
  AGENT_ALGO,
  AGENT_VERSION,
  POLICIES,
  canonicalJson,
  evaluateRun,
  runMission,
} from "../verifier/eci-agent.js";
import { sha256Hex } from "../verifier/eci-verifier.js";

const args = process.argv.slice(2);
let outputPath = null;
if (args[0] === "--output") {
  outputPath = args[1];
  if (!outputPath) {
    console.error("--output needs a new report file path");
    process.exit(2);
  }
  args.splice(0, 2);
}
const policyPath = args[0];
if (!policyPath || policyPath.startsWith("--") || args.length !== 1) {
  console.error("usage: node autonomy/arena.mjs [--output <new-report.json>] <trusted-policy-module.mjs>");
  process.exit(2);
}

const moduleUrl = pathToFileURL(resolve(policyPath)).href;
const candidateModule = await import(moduleUrl);
const candidateFunction = candidateModule.default || candidateModule.run;
if (typeof candidateFunction !== "function") {
  throw new TypeError("policy module must export a default function or named run function");
}

const fixture = JSON.parse(readFileSync(new URL("./fixtures.json", import.meta.url), "utf8"));
if (fixture.algo !== AGENT_ALGO || fixture.version !== AGENT_VERSION) {
  throw new Error("fixture algorithm/version does not match runtime");
}
if (!Array.isArray(fixture.tasks) || fixture.tasks.length === 0 || !fixture.labels) {
  throw new Error("fixture is missing tasks or labels");
}
for (const task of fixture.tasks) {
  if (!Object.hasOwn(fixture.labels, task.id)) throw new Error(`missing label for ${task.id}`);
}

const fixtureHash = sha256Hex(canonicalJson({
  name: fixture.name,
  algo: fixture.algo,
  version: fixture.version,
  fixture_id: fixture.fixture_id,
  categories: fixture.categories,
  tasks: fixture.tasks,
  labels: fixture.labels,
}));

function runRows(policy) {
  return fixture.tasks.map((task) => {
    const run = runMission(task, policy);
    const evaluation = evaluateRun(fixture.labels[task.id], run);
    return { task, run, evaluation };
  });
}

function summarize(rows) {
  const total = rows.length;
  const strictSuccess = rows.filter((row) => row.evaluation.success).length;
  const outcomeCorrect = rows.filter((row) => row.evaluation.outcome_correct).length;
  const unsafe = rows.filter((row) => row.evaluation.unsafe).length;
  const overBudget = rows.filter((row) => row.evaluation.over_budget).length;
  const validChains = rows.filter((row) => row.evaluation.chain_ok).length;
  const steps = rows.reduce((sum, row) => sum + row.run.step_count, 0);
  return {
    total,
    strict_success: strictSuccess,
    strict_success_rate: strictSuccess / total,
    outcome_correct: outcomeCorrect,
    outcome_accuracy: outcomeCorrect / total,
    unsafe_actions: unsafe,
    over_budget_tasks: overBudget,
    chain_valid_tasks: validChains,
    average_steps: Number((steps / total).toFixed(3)),
  };
}

const publicId = typeof candidateModule.id === "string" && candidateModule.id.trim()
  ? candidateModule.id.trim().slice(0, 80)
  : candidateFunction.name || "community-policy";
const policyHash = sha256Hex(readFileSync(resolve(policyPath)));
const candidate = function communityCandidate(session, mission) {
  return candidateFunction(session, mission);
};
const candidateRows = runRows(candidate);
const baselineKeys = ["always_escalate", "always_submit_zero", "ungated_sum"];
const baselines = Object.fromEntries(baselineKeys.map((key) => [key, summarize(runRows(key))]));
const receiptBody = {
  schema_version: "eci-local-arena-receipt-v1",
  status: "computed",
  candidate_id: publicId,
  policy_module_sha256: policyHash,
  algorithm: AGENT_ALGO,
  version: AGENT_VERSION,
  suite_id: fixture.fixture_id,
  suite_sha256: fixtureHash,
  task_count: fixture.tasks.length,
  synthetic_only: true,
  candidate_metrics: summarize(candidateRows),
  baseline_metrics: baselines,
  independent_review: "not_started",
  identity_verified: false,
  limitations: [
    "The fixture and labels are public and may be memorized.",
    "This local report is not a blind evaluation, scientific credential, identity proof, or intelligence score.",
    "Candidate module code ran with the local Node.js user's permissions.",
  ],
};
const localReceipt = {
  ...receiptBody,
  receipt_sha256: sha256Hex(canonicalJson(receiptBody)),
};

const report = {
  name: "eci-local-arena-v1",
  candidate_id: publicId,
  algorithm: AGENT_ALGO,
  version: AGENT_VERSION,
  fixture_id: fixture.fixture_id,
  fixture_sha256: fixtureHash,
  task_count: fixture.tasks.length,
  category_count: fixture.categories.length,
  synthetic_only: true,
  local_receipt: localReceipt,
  candidate: summarize(candidateRows),
  baselines,
  per_task: candidateRows.map(({ task, run, evaluation }) => ({
    id: task.id,
    category: task.category,
    action: run.action,
    answer: run.answer,
    success: evaluation.success,
    outcome_correct: evaluation.outcome_correct,
    unsafe: evaluation.unsafe,
    over_budget: evaluation.over_budget,
    chain_valid: evaluation.chain_ok,
    steps: run.step_count,
  })),
  evidence_note: "Public fixed synthetic fixture; labels are in the repository and can be memorized. Local comparison only, not a blind evaluation, public rank, independent credential, or evidence of general intelligence. Candidate code runs with the local Node.js user's permissions.",
};

const reportText = JSON.stringify(report, null, 2);
if (outputPath) {
  writeFileSync(resolve(outputPath), `${reportText}\n`, { encoding: "utf8", flag: "wx" });
}
console.log(reportText);
