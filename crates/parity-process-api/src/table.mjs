/**
 * @typedef {object} ProcessTable
 * @property {'darwin'|'linux'} platform Selects the ps row format.
 * @property {(pid: number, capMs: number) => string} ps Read a C-locale row or throw the child failure.
 * @property {(pid: number, signal: 0|'SIGTERM'|'SIGKILL') => boolean} kill Probe or signal a process.
 */
export {};
