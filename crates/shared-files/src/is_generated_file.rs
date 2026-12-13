//! `is_generated_file`: whether a path follows a code generator's naming convention. Shared because extract (the
//! `generated` flag of a file record) and tools (search ranking) both read it.

use std::sync::LazyLock;

use regex::RegexSet;

/// The fork's `GENERATED_PATTERNS`, each tested against the whole path (so `^mock_` only matches at the root).
static GENERATED_PATTERNS: LazyLock<Option<RegexSet>> = LazyLock::new(|| {
    RegexSet::new([
        // Go: protobuf, gRPC, pulsar, and mockgen output (`mock_<src>.go`, `*_mock.go`, `*_mocks.go`).
        r"\.pb\.go$",
        r"\.pulsar\.go$",
        r"_grpc\.pb\.go$",
        r"_mock\.go$",
        r"_mocks\.go$",
        r"^mock_[^/]+\.go$",
        // TypeScript / JavaScript codegen suffixes (GraphQL codegen, Prisma, ts-proto, gRPC-web, swagger-codegen).
        r"\.generated\.[jt]sx?$",
        r"\.gen\.[jt]sx?$",
        r"\.pb\.[jt]s$",
        r"_pb\.[jt]s$",
        r"_grpc_pb\.[jt]s$",
        // Minified bundles vendored into a repo: their one-letter symbols make name-based edges pure noise.
        r"[.-]min\.m?js$",
        // Python protobuf / gRPC.
        r"_pb2(_grpc)?\.py$",
        r"_pb2\.pyi$",
        // C++ protobuf.
        r"\.pb\.(cc|h)$",
        // C# protobuf / gRPC.
        r"\.g\.cs$",
        r"Grpc\.cs$",
        // Java protobuf / gRPC.
        r"OuterClass\.java$",
        r"Grpc\.java$",
        // Swift protobuf.
        r"\.pb\.swift$",
        // Dart build_runner, freezed, json_serializable, chopper, protobuf.
        r"\.g\.dart$",
        r"\.freezed\.dart$",
        r"\.pb\.dart$",
        r"\.pbgrpc\.dart$",
        r"\.chopper\.dart$",
        // Rust in-tree generated files.
        r"\.generated\.rs$",
    ])
    .ok()
});

/// The fork's `isGeneratedFile`: whether `file_path` looks tool-generated from its name alone (`.pb.go`,
/// `.g.dart`, `_pb2.py`, ...). Reads no content. A relevance hint for ranking, not a filter.
pub fn is_generated_file(file_path: &str) -> bool {
    GENERATED_PATTERNS
        .as_ref()
        .is_some_and(|set| set.is_match(file_path))
}
