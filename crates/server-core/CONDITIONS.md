# Server core

This crate defines no functions or trait methods. Callers import [tool interfaces](../tool-protocol/CONDITIONS.md),
[registration](../server-core-tools/CONDITIONS.md) and [wire replies](../server-core-wire/CONDITIONS.md) directly.

These checks exercise the services passed to the shared interfaces. The implementation-specific cases are listed in
[projects](../server-core-projects/CONDITIONS.md), [policy](../server-core-allowlist/CONDITIONS.md) and
[admission](../server-core-anchor/CONDITIONS.md).
