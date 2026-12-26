export function runs_in_state_dir(environment, stateDir) {
  return ` ${environment} `.includes(` CCTING_STATE_DIR=${stateDir} `);
}
