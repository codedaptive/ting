// codechi:test zut
use super::is_generated_file;

#[test]
fn classifies_go_protobuf_grpc_pulsar_and_mock_outputs_as_generated() {
    for path in [
        "api/cosmos/bank/v1beta1/tx_grpc.pb.go",
        "x/bank/types/tx.pb.go",
        "api/cosmos/bank/v1beta1/tx.pulsar.go",
        "x/auth/testutil/expected_keepers_mocks.go",
        "internal/foo_mock.go",
        "mock_keeper.go",
    ] {
        assert!(is_generated_file(path), "{path}");
    }
}

#[test]
fn does_not_flag_the_hand_written_keeper() {
    assert!(!is_generated_file("x/bank/keeper/msg_server.go"));
    assert!(!is_generated_file("x/bank/keeper/send.go"));
}

#[test]
fn catches_common_cross_language_codegen_suffixes() {
    for path in [
        "app/foo.generated.ts",
        "app/foo.generated.tsx",
        "proto/bar_pb2.py",
        "proto/bar_pb2_grpc.py",
        "lib/baz.pb.cc",
        "lib/baz.pb.h",
        "lib/quux.g.dart",
        "lib/quux.freezed.dart",
        "vendor/underscore/underscore-min.js",
        "Proto/Greeter.g.cs",
        "src/main/java/FooOuterClass.java",
        "src/gen.generated.rs",
    ] {
        assert!(is_generated_file(path), "{path}");
    }
}

#[test]
fn leaves_ordinary_source_files_alone() {
    for path in [
        "src/index.ts",
        "src/components/Foo.tsx",
        "lib/main.dart",
        "cmd/server/main.go",
        "app/db.py",
    ] {
        assert!(!is_generated_file(path), "{path}");
    }
}

#[test]
fn anchors_mockgen_prefix_to_the_whole_path_as_the_fork_does() {
    // `/^mock_[^/]+\.go$/` is tested against the whole path, so only a root-level `mock_*.go` matches.
    assert!(is_generated_file("mock_keeper.go"));
    assert!(!is_generated_file("x/mock_keeper.go"));
}
