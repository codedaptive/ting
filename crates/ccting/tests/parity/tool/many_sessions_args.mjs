// The options of tool/many_sessions.mjs, read from its argv: which side, how many sessions, the corpus and the query,
// where the JSON goes, and the timing knobs with their defaults. Throws an Error whose message is the usage problem;
// the CLI turns it into exit 2. The environment each side needs is side_launch's to check.
import path from 'node:path';
import { parseArgs } from 'node:util';

const SIDES = ['ting', 'fork', 'upstream'];

// Each numeric option with its default and the least value it accepts: an interval, a poll and a deadline must be
// positive; the settle wait may be 0.
const NUMBERS = {
  sessions: [undefined, 1],
  'interval-ms': ['500', 1],
  'settle-ms': ['30000', 0],
  'deadline-s': ['1800', 1],
  'poll-ms': ['2000', 1],
};

// The text a side answers with while its index is still building: Ting's building note says "is building the index
// for <root>. It is not ready yet".
const PENDING = 'building the index|not ready yet';

function number(values, name) {
  const [fallback, least] = NUMBERS[name];
  const value = values[name] ?? fallback;
  if (value === undefined || !/^\d+$/.test(value) || Number(value) < least) {
    throw new Error(`--${name} needs an integer of at least ${least}`);
  }
  return Number(value);
}

function pattern(source) {
  try {
    return new RegExp(source, 'i');
  } catch (error) {
    throw new Error(`--pending is not a regular expression: ${error.message}`);
  }
}

export function many_sessions_args(argv) {
  const strings = ['side', 'corpus', 'query', 'out', 'pending', ...Object.keys(NUMBERS)];
  const { values } = parseArgs({
    args: argv,
    options: {
      ...Object.fromEntries(strings.map((name) => [name, { type: 'string' }])),
      init: { type: 'boolean' },
    },
  });
  if (!SIDES.includes(values.side)) throw new Error(`--side must be one of ${SIDES.join(', ')}`);
  for (const name of ['corpus', 'query', 'out']) {
    if (!values[name]) throw new Error(`--${name} is required`);
  }
  return {
    side: values.side,
    sessions: number(values, 'sessions'),
    corpus: path.resolve(values.corpus),
    query: values.query,
    out: path.resolve(values.out),
    intervalMs: number(values, 'interval-ms'),
    settleMs: number(values, 'settle-ms'),
    deadlineMs: number(values, 'deadline-s') * 1000,
    pollMs: number(values, 'poll-ms'),
    pending: pattern(values.pending ?? PENDING),
    init: values.init === true,
  };
}
