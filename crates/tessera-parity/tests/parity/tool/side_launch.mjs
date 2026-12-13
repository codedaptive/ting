// How tool/many_sessions.mjs starts one side's processes: the program and the arguments before the verb, the
// environment every process of the side gets, the paths the RSS sampler matches the side's processes by, and the
// index folders whose presence in the corpus means it is not cold. Each side gets the sandbox HOME, its own state dir
// (so it never joins a live server on this machine), no telemetry, no update check and no colour, as tool/fork.sh
// runs the fork. Ting also gets XDG_CONFIG_HOME under the sandbox HOME (where its config, the tokens-saved off switch
// in it, is read), no CODETEAM_SESSION (it would turn the tokens-saved line on and name the session in Ting's savings
// record) and no CCTING_TOKENS_SAVED (it would turn the line on; server spec rules 27, 28 and 30).
// Throws an Error naming a missing or unusable variable; the CLI turns it into exit 2.
import fs from 'node:fs';
import path from 'node:path';

const NEEDS = { ting: 'TESSERA_BIN', fork: 'PARITY_FORK', upstream: 'PARITY_UPSTREAM' };

function codegraphEnv(env) {
  return {
    ...env,
    HOME: env.PARITY_HOME,
    CODEGRAPH_STATE_DIR: env.PARITY_STATE,
    CODEGRAPH_TELEMETRY: '0',
    DO_NOT_TRACK: '1',
    CODEGRAPH_NO_UPDATE_CHECK: '1',
    CODEGRAPH_ALLOW_UNSAFE_NODE: '1',
    NO_COLOR: '1',
  };
}

function ting(env) {
  const bin = env.TESSERA_BIN;
  const { CODETEAM_SESSION, CCTING_TOKENS_SAVED, ...rest } = env;
  return {
    program: bin,
    prefix: [],
    env: {
      ...rest,
      HOME: env.PARITY_HOME,
      XDG_CONFIG_HOME: `${env.PARITY_HOME}/.config`,
      CCTING_STATE_DIR: env.PARITY_STATE,
      CCTING_TELEMETRY: '0',
      CCTING_NO_UPDATE_CHECK: '1',
      DO_NOT_TRACK: '1',
      NO_COLOR: '1',
    },
    // The server runs as the binary's canonical path, a session as the path it was started by.
    match: [...new Set([bin, fs.realpathSync(bin)])],
    indexDirs: ['.ccting'],
  };
}

export function side_launch(side, env) {
  for (const name of ['PARITY_STATE', 'PARITY_HOME', NEEDS[side]]) {
    if (!env[name]) throw new Error(`${name} is not set; the ${side} side needs it`);
  }
  if (!path.isAbsolute(env.PARITY_STATE)) throw new Error(`PARITY_STATE must be absolute: ${env.PARITY_STATE}`);
  switch (side) {
    case 'ting':
      return ting(env);
    case 'fork':
      return {
        program: process.execPath,
        prefix: [path.join(env.PARITY_FORK, 'dist/bin/codegraph.js')],
        env: codegraphEnv(env),
        match: [env.PARITY_FORK],
        indexDirs: ['.codegraph'],
      };
    default:
      return {
        program: process.execPath,
        prefix: [path.join(env.PARITY_UPSTREAM, 'node_modules/@colbymchenry/codegraph/npm-shim.js')],
        // The shim downloads a Node runtime when its bundled one is missing; a measurement never downloads.
        env: { ...codegraphEnv(env), CODEGRAPH_NO_DOWNLOAD: '1' },
        match: [env.PARITY_UPSTREAM],
        indexDirs: ['.codegraph'],
      };
  }
}
