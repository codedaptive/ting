# PoolClock

Both implementations run this suite from their own tests/clock.rs.

- now starts at the clock’s creation → src/contracts.rs::check
- successive now readings never decrease → src/contracts.rs::check
- skip of zero returns the clock’s wait policy → src/contracts.rs::check
- the simulated clock accepts and adds nanoseconds and repeated waits exactly → src/contracts.rs::check
- the real clock declines waits without adding their durations → src/contracts.rs::check
- elapsed wall time advances only the real clock → src/contracts.rs::check
