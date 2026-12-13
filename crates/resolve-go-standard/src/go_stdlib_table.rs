//! `GO_STDLIB_TABLE`: the methods of the standard-library types Go code embeds (fork 4fdda779,
//! go-stdlib-methods.ts:1-225, `GO_STDLIB_METHODS`), split by package group across `go_stdlib_table_io`,
//! `go_stdlib_table_net` and `go_stdlib_table_other` to keep each file readable.

use crate::go_stdlib_table_io::GO_STDLIB_IO;
use crate::go_stdlib_table_net::GO_STDLIB_NET;
use crate::go_stdlib_table_other::GO_STDLIB_OTHER;

/// Every row, `(import path, type name, methods)`, with the methods space-separated as `name:params/results`: the
/// counts `go_signature_arity` reads off a stored signature, so the arity gate holds a project method answering one
/// to the same counts. An embedded type from outside the index (`io.Closer`, `*os.File`) resolves to nothing, so
/// without this an interface embedding `testing.TB` asks only for its own methods and a struct embedding `*os.File`
/// has no `Read`.
///
/// An interface lists every method, embedded ones included, and so does a struct with those its embedded fields
/// promote. Unexported names are kept where an interface requires one: `testing.TB`'s `private` and `reflect.Type`'s
/// `common` and `uncommon` are why only an embedding satisfies those outside their own package. The fork read the
/// table from Go's own source (go1.27.3); a struct whose methods would answer one of these interfaces' names with
/// another signature (`http.Header.Write`, `sync.WaitGroup.Done`) is left out.
pub(crate) const GO_STDLIB_TABLE: [&[(&str, &str, &str)]; 3] = [GO_STDLIB_IO, GO_STDLIB_NET, GO_STDLIB_OTHER];
