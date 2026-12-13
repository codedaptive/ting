// Map neutral parity query arguments to the fork's MCP schema. Unrepresentable CLI flags produce a skip;
// projectPath stays anchored at the corpus clone.
import { resolve } from 'node:path';

const common = { '-p': 'projectPath', '--path': 'projectPath', '--checkpoint': 'checkpoint', '--fresh': 'fresh' };
const file = { '-f': 'file', '--file': 'file' };
const limit = { '-l': 'limit', '--limit': 'limit' };
const flags = {
  status: common,
  files: { ...common, '--filter': 'path', '--pattern': 'pattern', '--format': 'format',
    '--max-depth': 'maxDepth', '--no-metadata': 'includeMetadata' },
  search: { ...common, ...limit, '-k': 'kind', '--kind': 'kind' },
  callers: { ...common, ...file, ...limit },
  callees: { ...common, ...file, ...limit },
  impact: { ...common, ...file, '-d': 'depth', '--depth': 'depth' },
  node: { ...common, ...file, '--offset': 'offset', '--limit': 'limit', '--symbols-only': 'symbolsOnly' },
  explore: { ...common, '--max-files': 'maxFiles' },
  grep: { ...common, '--in': 'in', '--fixed': 'fixed', '-i': 'ignore_case', '--ignore-case': 'ignore_case',
    '--strict': 'strict', '--json': 'json' },
  blast: { ...common, '-b': 'base', '--base': 'base', '-d': 'depth', '--depth': 'depth',
    '-f': 'format', '--format': 'format', '--strict': 'strict' },
  orphans: { ...common, '-b': 'base', '--base': 'base', '--json': ['format', 'json'] },
  suspects: { ...common, ...limit, '-e': 'maxEdgesPerTarget', '--edges': 'maxEdgesPerTarget',
    '--json': ['format', 'json'] },
};
const numeric = new Set(['limit', 'depth', 'offset', 'maxDepth', 'maxFiles', 'maxEdgesPerTarget']);
const booleans = { checkpoint: true, symbolsOnly: true, includeMetadata: false, fresh: true,
  fixed: true, ignore_case: true, strict: true, json: true };

export function mcpArgs(tool, tokens, projectPath) {
  if (!Object.hasOwn(flags, tool)) return { skip: `no MCP tool: ${tool}` };
  const unsupported = tokens.find((token) => token.startsWith('-') && !Object.hasOwn(flags[tool], token.split('=')[0]));
  if (unsupported) return { skip: `no MCP form: ${unsupported.split('=')[0]}` };
  const { args, positional } = parseTokens(tool, tokens, projectPath);
  if (args.projectPath !== projectPath && resolve(projectPath, args.projectPath) !== resolve(projectPath)) {
    throw new Error('query project path must be the corpus clone');
  }
  args.projectPath = projectPath;
  applyPositional(tool, positional, args);
  return { arguments: args };
}

function parseTokens(tool, tokens, projectPath) {
  const args = { projectPath };
  const positional = [];
  for (let i = 0; i < tokens.length; i++) {
    const token = tokens[i];
    if (!token.startsWith('-')) {
      positional.push(token);
      continue;
    }
    const equal = token.indexOf('=');
    const key = flags[tool][equal < 0 ? token : token.slice(0, equal)];
    if (Array.isArray(key)) {
      args[key[0]] = key[1];
      continue;
    }
    if (Object.hasOwn(booleans, key)) {
      args[key] = booleans[key];
      continue;
    }
    const value = equal < 0 ? tokens[++i] : token.slice(equal + 1);
    if (value === undefined) throw new Error(`${token} needs a value`);
    args[key] = numeric.has(key) ? number(value, token) : value;
  }
  return { args, positional };
}

function number(value, flag) {
  if (!Number.isFinite(Number(value))) throw new Error(`${flag} needs a number`);
  return Number(value);
}

function applyPositional(tool, positional, args) {
  if (positional.length > 1) throw new Error(`${tool} takes at most one positional argument`);
  const value = positional[0];
  if (tool === 'status') {
    if (value && resolve(args.projectPath, value) !== resolve(args.projectPath)) {
      throw new Error('status project path must be the corpus clone');
    }
    return;
  }
  if (tool === 'files' || ['blast', 'orphans', 'suspects'].includes(tool)) {
    if (value) throw new Error(`${tool} takes flags, not a positional argument`);
    return;
  }
  if (tool === 'node') {
    nodePositional(value, args);
    return;
  }
  if (!value) throw new Error(`${tool} needs a symbol or query`);
  const key = tool === 'grep' ? 'pattern' : ['search', 'explore'].includes(tool) ? 'query' : 'symbol';
  args[key] = value;
}

function nodePositional(value, args) {
  if (args.file) {
    if (value && value !== args.file) args.symbol = value;
  } else if (value?.includes('/') || value?.includes('\\')) {
    args.file = value.replace(/\\/g, '/');
  } else if (value) {
    args.symbol = value;
  }
  if (args.symbol) args.includeCode = true;
  if (!args.symbol && !args.file) throw new Error('node needs a symbol or file');
}
