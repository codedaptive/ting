# Search exports

This crate defines no functions or trait methods. The sidecar reader implements the
[corpus contract](../search-corpus-api/CONDITIONS.md). Its phrase results and
statistics live with that contract. The remaining callers of this crate depend
on its existing exports until their imports move to the owners.
