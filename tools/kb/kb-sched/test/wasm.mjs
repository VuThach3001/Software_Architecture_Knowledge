// The WebAssembly build gives the same plan as the native one: runs
// test/input.json through kb_sched.wasm and compares with test/expected.json,
// which the native test `the_plan_matches_the_golden_file` checks.
// Usage: node test/wasm.mjs <kb_sched.wasm>
import fs from "node:fs";
import { isDeepStrictEqual } from "node:util";
import { loadScheduler } from "../sched.js";

const here = new URL(".", import.meta.url);
const scheduler = await loadScheduler(fs.readFileSync(process.argv[2]));
const input = JSON.parse(fs.readFileSync(new URL("input.json", here), "utf8"));
const expected = JSON.parse(fs.readFileSync(new URL("expected.json", here), "utf8"));
const actual = scheduler.plan(input);
// Compared as values: key order differs (serde_json sorts the golden file).
if (!isDeepStrictEqual(actual, expected)) {
  console.log("WebAssembly plan differs from the native one:");
  console.log(JSON.stringify(actual, null, 2));
  process.exit(1);
}
let failed = false;
try {
  scheduler.plan({ today: "13/12/2026", items: [] });
  failed = true;
} catch (error) {
  console.log(`bad input is an error: ${error.message}`);
}
// Many calls in a row must not leak or corrupt memory.
for (let i = 0; i < 2000; i++) scheduler.plan(input);
console.log(failed ? "bad input was accepted" : `ok: ${actual.items.length} items, same as native`);
process.exit(failed ? 1 : 0);
