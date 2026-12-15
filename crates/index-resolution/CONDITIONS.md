# Conditions

- named or empty scope → sequential driver only: tests/scope.rs::scope_selects_the_driver
- no scope and explicit workers → pass capped worker count and default batch: tests/scope.rs::scope_selects_the_driver
- parallel disabled → sequential whole graph: tests/scope.rs::scope_selects_the_driver
- explicit batch → preserve size: tests/scope.rs::scope_selects_the_driver
- progress starts at zero with stored total: tests/scope.rs::scope_selects_the_driver
- cancelled or disabled → no progress or driver: tests/scope.rs::skips_and_failures
- driver failure → failed outcome and unchanged edge count: tests/scope.rs::skips_and_failures
- fresh graph → no prune: tests/finish.rs::finish_order
- existing successful graph → prune once: tests/finish.rs::finish_order
- cancelled build → unsuccessful with no resolve or prune: tests/finish.rs::finish_order
- disabled resolution → successful without synthesis: tests/finish.rs::finish_order
- bulk failure → no synthesis or prune: tests/finish.rs::finish_order
- successful run → synthesize, settle flag, report linking and count edges: tests/finish.rs::finish_order
