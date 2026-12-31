#!/usr/bin/env node
// tool/ting_gate.sh's node step: prints tingScenario's answer and exits with its code. A verb it leaves to
// tool/ting.sh exits 10 with no output; 10 is outside the adapter's own codes (tool/tool.sh lists 0-4).
import { tingScenario } from './ting_scenario.mjs';

const result = tingScenario(process.argv.slice(2)) ?? { code: 10, stdout: '', stderr: '' };
process.stdout.write(result.stdout);
process.stderr.write(result.stderr);
process.exitCode = result.code;
