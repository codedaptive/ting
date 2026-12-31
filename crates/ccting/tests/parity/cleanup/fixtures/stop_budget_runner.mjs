// Pins tool/stop_budget.mjs's defaults (argv: <stop_budget.mjs path> <real|virtual>). `real` reads the budget on the
// real performance.now; `virtual` replaces the global performance before the import, so the default clock is the one
// moved here. It prints one `key=value` line per fact, and an exhausted budget as its Error message.
import { pathToFileURL } from 'node:url';

const [budgetPath, mode] = process.argv.slice(2);
let now = 1000;
if (mode === 'virtual') {
  Object.defineProperty(globalThis, 'performance', { configurable: true, value: { now: () => now } });
}
const { stop_budget } = await import(pathToFileURL(budgetPath).href);

const read = (budget, cap) => {
  try {
    return budget(cap);
  } catch (error) {
    return error.message;
  }
};

const budget = stop_budget();
console.log(`total=${read(budget)}`);
console.log(`capped=${read(budget, 2000)}`);
if (mode === 'virtual') {
  console.log(`explicit=${read(stop_budget(5000))}`);
  now = 1000 + 19999;
  console.log(`last=${read(budget)}`);
  console.log(`last_capped=${read(budget, 2000)}`);
  now = 1000 + 19999.5;
  console.log(`under_one=${read(budget)}`);
  now = 1000 + 20000;
  console.log(`expired=${read(budget)}`);
}
