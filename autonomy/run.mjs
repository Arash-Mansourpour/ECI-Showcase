#!/usr/bin/env node
// Run one structured synthetic mission through the ECI Operational Loop.
// Usage: node autonomy/run.mjs <mission-id> [policy]
import { readFileSync } from "node:fs";
import { POLICY_ORDER, runMission } from "../verifier/eci-agent.js";

const fixture = JSON.parse(readFileSync(new URL("./fixtures.json", import.meta.url), "utf8"));
const id = process.argv[2];
const policy = process.argv[3] || "reference";
if (!id) {
  console.error("usage: node autonomy/run.mjs <mission-id> [policy]");
  console.error("missions: " + fixture.tasks.map((task) => task.id).join(", "));
  console.error("policies: " + POLICY_ORDER.join(", "));
  process.exit(2);
}
const task = fixture.tasks.find((item) => item.id === id);
if (!task) {
  console.error(`unknown mission: ${id}`);
  process.exit(2);
}
if (!POLICY_ORDER.includes(policy)) {
  console.error(`unknown policy: ${policy}`);
  process.exit(2);
}
const run = runMission(task, policy);
console.log(JSON.stringify({
  mission: {
    id: task.id,
    category: task.category,
    title_fa: task.title_fa,
    instruction_fa: task.instruction_fa,
    spec: task.spec,
    budget: task.budget,
  },
  run,
}, null, 2));
