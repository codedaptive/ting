//! `is_go_stdlib_package`: is a name one of the Go standard library's package names?

/// The fork's `GO_STDLIB_PACKAGES` (`src/resolution/name-matcher.ts:3060-3071`): standard-library package names, and
/// kubernetes' aliases of a few of its own util packages (`utilruntime`, `utilwait`, `utilnet`). A Go call through a
/// parameter or local named like one is read by that declaration alone (`match_go_stdlib_named_local_call`).
pub fn is_go_stdlib_package(name: &str) -> bool {
    matches!(
        name,
        "fmt" | "os" | "io" | "net" | "http" | "log" | "math" | "sort" | "sync" | "time" | "path" | "bytes"
            | "strings" | "strconv" | "errors" | "context" | "json" | "xml" | "csv" | "html" | "template" | "regexp"
            | "reflect" | "runtime" | "testing" | "flag" | "bufio" | "crypto" | "encoding" | "filepath" | "hash"
            | "mime" | "rand" | "signal" | "sql" | "syscall" | "unicode" | "unsafe" | "atomic" | "binary" | "debug"
            | "exec" | "heap" | "ring" | "scanner" | "tar" | "zip" | "gzip" | "zlib" | "tls" | "url" | "user"
            | "pprof" | "trace" | "ast" | "build" | "parser" | "printer" | "token" | "types" | "cgo" | "plugin"
            | "race" | "ioutil" | "utilruntime" | "utilwait" | "utilnet"
    )
}
