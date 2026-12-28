import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { verifyClaim, verifyObject, sha256Hex, ALGO } from "./eci-verifier.js";

const fixture = JSON.parse(readFileSync(new URL("../conformance/vectors.json", import.meta.url), "utf8"));
assert.equal(fixture.algo, ALGO);
const known = (s) => createHash("sha256").update(s, "utf8").digest("hex");
for (const s of ["", "abc", "سلام", "x".repeat(200), "🚀 edge"]) {
  assert.equal(sha256Hex(s), known(s), `sha256 ${JSON.stringify(s)}`);
}

let passed = 0;
for (const c of fixture.cases) {
  const got = typeof c.input === "string" ? verifyClaim(c.input) : verifyObject(c.input);
  assert.deepEqual(got, c.expected, `case ${c.id}`);
  passed += 1;
}
console.log(`JS verifier: ${passed}/${fixture.cases.length} conformance vectors passed`);
