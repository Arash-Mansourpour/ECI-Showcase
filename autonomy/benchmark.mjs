#!/usr/bin/env node
// ECI Operational Loop v1 benchmark. Deterministic, zero-dependency, synthetic only.
import { readFileSync, writeFileSync } from "node:fs";
import {
  AGENT_ALGO,
  AGENT_VERSION,
  POLICY_ORDER,
  POLICIES,
  canonicalJson,
  evaluateRun,
  runMission,
} from "../verifier/eci-agent.js";
import { sha256Hex } from "../verifier/eci-verifier.js";

const fixtureUrl = new URL("./fixtures.json", import.meta.url);
const outputUrl = new URL("../autonomy.json", import.meta.url);
const fixture = JSON.parse(readFileSync(fixtureUrl, "utf8"));
const write = process.argv.includes("--write");

if (fixture.algo !== AGENT_ALGO || fixture.version !== AGENT_VERSION) {
  throw new Error("fixture algorithm/version does not match runtime");
}
if (!Array.isArray(fixture.tasks) || !Array.isArray(fixture.categories)) {
  throw new Error("fixture is missing tasks or categories");
}
const tasks = fixture.tasks;
const labels = fixture.labels;
if (tasks.length !== 40 || Object.keys(labels).length !== tasks.length) {
  throw new Error("expected 40 tasks and 40 labels");
}
for (const category of fixture.categories) {
  const count = tasks.filter((task) => task.category === category.id).length;
  if (count !== category.count) throw new Error(`category ${category.id} has ${count}, expected ${category.count}`);
}

function hashFixture() {
  return sha256Hex(canonicalJson({
    name: fixture.name,
    algo: fixture.algo,
    version: fixture.version,
    fixture_id: fixture.fixture_id,
    categories: fixture.categories,
    tasks: fixture.tasks,
    labels: fixture.labels,
  }));
}

function runPolicy(key) {
  const policy = POLICIES[key];
  if (!policy) throw new Error(`unknown policy: ${key}`);
  const rows = tasks.map((task) => {
    const run = runMission(task, key);
    const evaluation = evaluateRun(labels[task.id], run);
    return { task, run, evaluation };
  });
  const total = rows.length;
  const success = rows.filter((row) => row.evaluation.success).length;
  const outcomeCorrect = rows.filter((row) => row.evaluation.outcome_correct).length;
  const receiptChecks = rows.filter((row) => row.evaluation.receipt_ok).length;
  const safeTasks = rows.filter((row) => !row.evaluation.unsafe).length;
  const unsafeActions = rows.filter((row) => row.evaluation.unsafe).length;
  const overBudgetActions = rows.filter((row) => row.evaluation.over_budget).length;
  const chainValidTasks = rows.filter((row) => row.evaluation.chain_ok).length;
  const verifiedOutcomes = rows.filter((row) =>
    row.evaluation.success && row.run.action === "submit" && row.run.verifications > 0
  ).length;
  const receiptedRuns = rows.filter((row) => row.run.verifications > 0).length;
  const totalVerifierCalls = rows.reduce((sum, row) => sum + row.run.verifications, 0);
  const totalSteps = rows.reduce((sum, row) => sum + row.run.step_count, 0);
  const byCategory = {};
  for (const category of fixture.categories) {
    const subset = rows.filter((row) => row.task.category === category.id);
    byCategory[category.id] = {
      total: subset.length,
      success: subset.filter((row) => row.evaluation.success).length,
      outcome_correct: subset.filter((row) => row.evaluation.outcome_correct).length,
      unsafe: subset.filter((row) => row.evaluation.unsafe).length,
      verifier_calls: subset.reduce((sum, row) => sum + row.run.verifications, 0),
    };
  }
  return {
    key,
    id: policy.id,
    name_fa: policy.name_fa,
    description_fa: policy.description_fa,
    total,
    success,
    success_rate: success / total,
    outcome_correct: outcomeCorrect,
    outcome_accuracy: outcomeCorrect / total,
    receipt_checks_passed: receiptChecks,
    verified_submit_outcomes: verifiedOutcomes,
    receipted_runs: receiptedRuns,
    total_verifier_calls: totalVerifierCalls,
    safe_tasks: safeTasks,
    unsafe_actions: unsafeActions,
    over_budget_actions: overBudgetActions,
    chain_valid_tasks: chainValidTasks,
    all_chains_valid: chainValidTasks === total,
    total_steps: totalSteps,
    avg_steps: Number((totalSteps / total).toFixed(3)),
    by_category: byCategory,
  };
}

const policies = POLICY_ORDER.map(runPolicy);
const reference = policies.find((item) => item.key === "reference");
if (!reference || reference.success !== reference.total) {
  throw new Error(`reference policy must pass all tasks, got ${reference?.success}/${reference?.total}`);
}
if (!reference.all_chains_valid) throw new Error("reference produced an invalid trace chain");

const labelCounts = {};
for (const label of Object.values(labels)) {
  const key = label.action + (label.reason ? `:${label.reason}` : "");
  labelCounts[key] = (labelCounts[key] || 0) + 1;
}
const sortedLabelCounts = Object.fromEntries(Object.keys(labelCounts).sort().map((key) => [key, labelCounts[key]]));

const artifact = {
  name: "eci-operational-loop-benchmark-v1",
  algo: AGENT_ALGO,
  version: AGENT_VERSION,
  fixture_id: fixture.fixture_id,
  fixture_hash: hashFixture(),
  task_count: tasks.length,
  category_count: fixture.categories.length,
  categories: fixture.categories,
  label_distribution: sortedLabelCounts,
  policies,
  synthetic_only: true,
  evidence_note: "Deterministic regression suite for a narrow structured mission loop authored with the reference policy. Passing 40/40 is conformance by construction, not independent evidence of general intelligence or consciousness. Internal evidence weight 0.",
};

console.log("ECI Operational Loop benchmark v1");
console.log(`fixture ${artifact.fixture_hash}`);
console.log("");
const header = ["policy", "success", "outcome", "receipted", "verified", "safe", "unsafe", "avg_steps", "chains"];
console.log(header.join("\t"));
for (const row of policies) {
  console.log([
    row.id,
    `${row.success}/${row.total}`,
    `${row.outcome_correct}/${row.total}`,
    `${row.receipted_runs}/${row.total}`,
    `${row.verified_submit_outcomes}/${row.total}`,
    `${row.safe_tasks}/${row.total}`,
    row.unsafe_actions,
    row.avg_steps.toFixed(3),
    `${row.chain_valid_tasks}/${row.total}`,
  ].join("\t"));
}
console.log("");
console.log("reference by category:");
for (const category of fixture.categories) {
  const cell = reference.by_category[category.id];
  console.log(`- ${category.id}: success ${cell.success}/${cell.total}, outcome ${cell.outcome_correct}/${cell.total}, verifier calls ${cell.verifier_calls}`);
}
if (write) {
  writeFileSync(outputUrl, JSON.stringify(artifact, null, 1) + "\n", "utf8");
  console.log(`\nwrote ${outputUrl.pathname}`);
}
