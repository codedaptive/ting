// Give real ps calls and stand-ins time to spawn under load; the clipped clock limits how much synchronous ps waits charge to the 20 s budget.
export { now } from './stall_tolerant_clock.mjs';
export const ps_cap_ms = 10000;
