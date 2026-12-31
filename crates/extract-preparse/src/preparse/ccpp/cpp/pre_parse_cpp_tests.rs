// codechi:test zut
use super::pre_parse_cpp;

fn run(s: &str, path: &str) -> String {
    String::from_utf16_lossy(&pre_parse_cpp(&s.encode_utf16().collect::<Vec<u16>>(), path))
}

#[test]
fn the_protobuf_attribute_shapes_lose_their_macros() {
    // The fork's kernel-ccpp-parity `any.pb.h` source.
    for eol in ["\n", "\r\n"] {
        let src = [
            "class PROTOBUF_EXPORT  PROTOBUF_FUTURE_ADD_EARLY_WARN_UNUSED Any final : public ::google::protobuf::Message",
            " public:",
            "  ~Any() PROTOBUF_FINAL;",
            "  [[nodiscard]] static const ::google::protobuf::Descriptor* PROTOBUF_NONNULL",
            "  GetDescriptor() {",
            "  PROTOBUF_FUTURE_ADD_EARLY_NODISCARD absl::string_view name() const { return name_; }",
            "  void Swap(Any* PROTOBUF_RESTRICT PROTOBUF_NONNULL other) { InternalSwap(other); }",
            "  int count_ GUARDED_BY(mu_);",
            "};",
            "",
        ]
        .join(eol);
        let out = run(&src, "any.pb.h");
        assert_eq!(out.len(), src.len());
        for gone in ["PROTOBUF_EXPORT", "WARN_UNUSED", "PROTOBUF_FINAL", "NONNULL", "NODISCARD", "RESTRICT", "GUARDED_BY"] {
            assert!(!out.contains(gone), "{gone}");
        }
        assert!(out.contains("Any final : public"));
    }
}

#[test]
fn metal_and_cuda_are_gated_on_the_extension_or_content() {
    let metal = "struct V {\n  float3 position [[attribute(0)]];\n};\n";
    assert!(!run(metal, "shader.metal").contains("[["));
    assert!(run(metal, "shader.cpp").contains("[[attribute(0)]]"));
    let cuda = "void launch(float *d) { step<<<1, 256>>>(d); }\n";
    assert!(!run(cuda, "kern.cu").contains("<<<"));
    assert!(run(cuda, "kern.cpp").contains("<<<"));
    assert!(!run(&format!("__global__ void k();\n{cuda}"), "kern.h").contains("<<<"));
}

#[test]
fn directives_and_raw_strings_come_back() {
    let src = "#define FMT_API FMT_VISIBILITY(\"default\")\nFMT_API void f();\n";
    assert!(run(src, "a.h").starts_with("#define FMT_API FMT_VISIBILITY(\"default\")\n"));
    // The fork's cpp-raw-string-preparse-1505 scaffold: unchanged.
    let scaffold = "#include <string>\n\nnamespace {\nconst char* kTpl = R\"GEN(\nDECLARE_THING(\nstruct Ignored { int v; };\n\
                    int nested_fn() { return 1; }\n)GEN\";\n}\n\nint create_scaffold(int x) {\n  return x;\n}\n";
    assert_eq!(run(scaffold, "scaffold.cpp"), scaffold);
    let raw = "const auto* text = u8R\"TAG(\nclass EXAMPLE_API Example {\nFORCEINLINE int example() {}\n};\nFMT_BEGIN_NAMESPACE\n)TAG\";\n";
    assert_eq!(run(raw, "template.cpp"), raw);
}
