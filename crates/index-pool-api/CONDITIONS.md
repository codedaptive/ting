# PoolEvents

The extraction sink and in-memory recorder run this suite.

- budget for an unlimited item → no deadline: src/contracts.rs::check
- budget for a timed item → preserve positive and zero limits: src/contracts.rs::check
- arrived → report the later item without advancing the handed count: src/contracts.rs::check
- late → report the head item without consuming it: src/contracts.rs::check
- abandoned → substitute the right item with its full elapsed duration: src/contracts.rs::check
- take a result → advance the count and allow another item: src/contracts.rs::check
- take at the stop boundary → report the last result and stop: src/contracts.rs::check
