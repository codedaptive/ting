// Allow 20 s for both roles' identity proofs and a fresh retry together; switching roles never resets it.
// Tests may supply a clock to exclude a scheduler stall; the default reads the current global performance
// on every call, unbound. process_snapshot defaults to a 2 s cap on each ps child's real timeout.
export function stop_budget(milliseconds = 20000, now = () => performance.now()) {
  const deadline = now() + milliseconds;
  return (cap = Infinity) => {
    const remaining = Math.floor(deadline - now());
    if (remaining < 1) throw new Error('stop deadline exhausted');
    return Math.min(cap, remaining);
  };
}
