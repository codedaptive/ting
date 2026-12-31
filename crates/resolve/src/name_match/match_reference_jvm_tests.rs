// codechi:test rit
//! JVM receiver and chained-call dispatch through `match_reference`.

mod integration {
    use crate::driver::go::GoMemo;
    use crate::name_match::{match_reference, ExactNameMemo};
    use crate::rust::RustMemo;
    use crate::swift::type_visibility::SwiftMemo;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::import_resolver::JsImportResolver;
    use ::resolve_base::test_support::{node, uref};
    use ::resolve_base::types::ResolvedBy;
    use ::shared::{EdgeKind, Language, NodeKind};

    struct Case {
        language: Language,
        source: &'static str,
        caller_class: &'static str,
        caller_name: &'static str,
        caller_signature: &'static str,
        call_line: u32,
        reference: &'static str,
        target_type: &'static str,
        target_kind: NodeKind,
        target_method: &'static str,
        field: bool,
        chain: Option<(&'static str, &'static str, &'static str)>,
        expected: Option<(&'static str, ResolvedBy, f64)>,
    }

    fn run(case: Case) {
        let mut ctx = MemoryContext::default();
        let (caller_file, target_file, decoy_file) = match case.language {
            Language::Java => ("Caller.java", "Target.java", "Decoy.java"),
            Language::Kotlin => ("Caller.kt", "Target.kt", "Decoy.kt"),
            Language::Scala => ("Caller.scala", "Target.scala", "Decoy.scala"),
            _ => unreachable!(),
        };
        ctx.add_file(caller_file, case.source);
        ctx.add_node(node("caller-class", NodeKind::Class, case.caller_class, case.caller_class, caller_file, case.language, 1));
        let mut caller = node("caller", NodeKind::Method, case.caller_name, &format!("{}::{}", case.caller_class, case.caller_name), caller_file, case.language, if case.field { 3 } else { 2 });
        caller.signature = Some(case.caller_signature.into());
        ctx.add_node(caller);
        if case.field {
            let mut field = node("field", NodeKind::Field, "out", "pkg::CodeWriter::out", caller_file, case.language, 2);
            field.signature = Some("LineWrapper out".into());
            ctx.add_node(field);
        }
        let target_source = match (case.language, case.target_type) {
            (Language::Java, "JavaFile") => "class JavaFile {\n static Builder builder(String p, Object spec) { return null; }\n static class Builder { JavaFile build() { return null; } }\n}\n".to_owned(),
            (Language::Kotlin, "Session") => "class Session {\n companion object { fun open(): Session = Session() }\n fun close() {}\n}\n".to_owned(),
            (Language::Kotlin, _) => format!("interface {} {{\n fun {}(c: Customer)\n}}\n", case.target_type, case.target_method),
            (Language::Scala, "OParser") => "object OParser {\n def builder(): OParserBuilder = new OParserBuilder\n}\nclass OParserBuilder {\n def programName(s: String): OParserBuilder = this\n}\n".to_owned(),
            (Language::Scala, _) => format!("trait {} {{\n def {}(s: String): Unit\n}}\n", case.target_type, case.target_method),
            _ => format!("class {} {{\n void {}(Object x) {{}}\n}}\n", case.target_type, case.target_method),
        };
        ctx.add_file(target_file, &target_source);
        ctx.add_node(node("target-type", case.target_kind, case.target_type, &format!("pkg::{}", case.target_type), target_file, case.language, 1));
        let target_owner = if case.language == Language::Scala && case.chain.is_some() {
            let (_, return_type, _) = case.chain.unwrap();
            ctx.add_node(node("return-type", NodeKind::Class, return_type, &format!("pkg::{return_type}"), target_file, case.language, 4));
            return_type.to_owned()
        } else if case.chain.is_some_and(|(_, _, nested)| !nested.is_empty()) {
            let (_, _, nested) = case.chain.unwrap();
            ctx.add_node(node("nested-type", NodeKind::Class, nested, &format!("pkg::{}::{nested}", case.target_type), target_file, case.language, 2));
            format!("{}::{nested}", case.target_type)
        } else {
            case.target_type.to_owned()
        };
        ctx.add_node(node("target-method", NodeKind::Method, case.target_method, &format!("pkg::{target_owner}::{}", case.target_method), target_file, case.language, if case.language == Language::Scala && case.chain.is_some() { 5 } else { 3 }));
        if let Some((name, return_type, _)) = case.chain {
            let mut start = node("chain-start", NodeKind::Method, name, &format!("pkg::{}::{name}", case.target_type), target_file, case.language, 2);
            start.return_type = Some(return_type.into());
            ctx.add_node(start);
        }
        let decoy_source = if case.language == Language::Scala {
            format!("class Decoy {{ def {}(s: String): Unit = () }}", case.target_method)
        } else {
            format!("class Decoy {{ {}() {{}} }}", case.target_method)
        };
        ctx.add_file(decoy_file, &decoy_source);
        ctx.add_node(node("decoy-class", NodeKind::Class, "Decoy", "other::Decoy", decoy_file, case.language, 1));
        ctx.add_node(node("decoy-method", NodeKind::Method, case.target_method, &format!("other::Decoy::{}", case.target_method), decoy_file, case.language, 2));
        let r = uref("caller", case.reference, EdgeKind::Calls.into(), caller_file, case.language, case.call_line);
        let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
            .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
        assert_eq!(got, case.expected.map(|(id, by, confidence)| (id.into(), by, confidence)));
    }

    macro_rules! receiver_case {
        ($test:ident, $lang:expr, $source:literal, $owner:literal, $caller:literal, $sig:literal, $line:expr, $reference:literal, $target:literal, $kind:expr, $method:literal, $field:expr, $expected:expr) => {
            #[test]
            fn $test() {
                run(Case { language: $lang, source: $source, caller_class: $owner, caller_name: $caller,
                    caller_signature: $sig, call_line: $line, reference: $reference, target_type: $target,
                    target_kind: $kind, target_method: $method, field: $field, chain: None, expected: $expected });
            }
        };
    }

    receiver_case!(zit_java_parameter, Language::Java,
        "class AnnotationSpec {\n void emitTo(CodeWriter codeWriter) {\n  codeWriter.emit(\"x\");\n }\n}",
        "AnnotationSpec", "emitTo", "void emitTo(CodeWriter codeWriter)", 3, "codeWriter.emit", "CodeWriter", NodeKind::Class, "emit", false,
        Some(("target-method", ResolvedBy::InstanceMethod, 0.9)));
    receiver_case!(zit_java_local, Language::Java,
        "class App {\n void run() {\n  LineWrapper w = new LineWrapper(out);\n  w.append(\"a\");\n }\n}",
        "App", "run", "void run()", 4, "w.append", "LineWrapper", NodeKind::Class, "append", false,
        Some(("target-method", ResolvedBy::InstanceMethod, 0.9)));
    receiver_case!(zit_java_field, Language::Java,
        "class CodeWriter {\n private final LineWrapper out;\n void wrap() {\n  out.wrappingSpace(1);\n }\n}",
        "CodeWriter", "wrap", "void wrap()", 4, "out.wrappingSpace", "LineWrapper", NodeKind::Class, "wrappingSpace", true,
        Some(("target-method", ResolvedBy::InstanceMethod, 0.9)));
    receiver_case!(zit_java_library_local, Language::Java,
        "class App {\n void run() {\n  List<String> items = new ArrayList<>();\n  items.add(\"x\");\n }\n}",
        "App", "run", "void run()", 4, "items.add", "Bag", NodeKind::Class, "add", false, None);
    receiver_case!(zit_kotlin_parameter, Language::Kotlin,
        "class CustomerService {\n fun save(repository: Repository, c: Customer) {\n  repository.save(c)\n }\n}",
        "CustomerService", "save", "fun save(repository: Repository, c: Customer)", 3, "repository.save", "Repository", NodeKind::Interface, "save", false,
        Some(("target-method", ResolvedBy::InstanceMethod, 0.9)));
    receiver_case!(zit_scala_parameter, Language::Scala,
        "object ORunner {\n def run(setup: OEffectSetup): Unit = {\n  setup.displayToOut(\"x\")\n }\n}",
        "ORunner", "run", "def run(setup: OEffectSetup): Unit", 3, "setup.displayToOut", "OEffectSetup", NodeKind::Trait, "displayToOut", false,
        Some(("target-method", ResolvedBy::InstanceMethod, 0.9)));

    macro_rules! chain_case {
        ($test:ident, $lang:expr, $source:literal, $reference:literal, $target:literal, $first:literal, $returns:literal, $nested:literal, $last:literal) => {
            #[test]
            fn $test() {
                run(Case { language: $lang, source: $source, caller_class: "App", caller_name: "run",
                    caller_signature: "run()", call_line: 3, reference: $reference, target_type: $target,
                    target_kind: NodeKind::Class, target_method: $last, field: false,
                    chain: Some(($first, $returns, $nested)), expected: Some(("target-method", ResolvedBy::InstanceMethod, 0.85)) });
            }
        };
    }

    chain_case!(zit_java_builder_chain, Language::Java,
        "class App {\n void run() {\n  JavaFile.builder(\"p\", spec).build();\n }\n}",
        "JavaFile.builder().build", "JavaFile", "builder", "Builder", "Builder", "build");
    chain_case!(zit_kotlin_session_chain, Language::Kotlin,
        "class App {\n fun run() {\n  Session.open().close()\n }\n}",
        "Session.open().close", "Session", "open", "Session", "", "close");
    chain_case!(zit_scala_factory_chain, Language::Scala,
        "object App {\n def run() = {\n  OParser.builder().programName(\"x\")\n }\n}",
        "OParser.builder().programName", "OParser", "builder", "OParserBuilder", "OParserBuilder", "programName");

    macro_rules! java_member_case {
        ($test:ident, $file:literal, $source:literal, $call_line:expr, $reference:literal, $signature:literal,
         $nodes:expr, $field:expr, $files:expr, $expected:expr) => {
            #[test]
            fn $test() {
                let mut ctx = MemoryContext::default();
                ctx.add_file($file, $source);
                for (path, content) in $files { ctx.add_file(path, content); }
                for (id, kind, name, qualified, path, line) in $nodes {
                    let mut n = node(id, kind, name, qualified, path, Language::Java, line);
                    if id == "caller" { n.signature = Some($signature.into()); }
                    ctx.add_node(n);
                }
                let (id, kind, name, qualified, path, line, signature) = $field;
                let mut field = node(id, kind, name, qualified, path, Language::Java, line);
                field.signature = Some(signature.into());
                if kind == NodeKind::Constant { field.is_static = Some(true); }
                ctx.add_node(field);
                let r = uref("caller", $reference, EdgeKind::Calls.into(), $file, Language::Java, $call_line);
                let got = match_reference(&r, &ctx, &SwiftMemo::default(), &RustMemo::default(), &ExactNameMemo::default(), &GoMemo::default(), &JsImportResolver::new())
                    .map(|m| (m.target_node_id, m.resolved_by, m.confidence));
                assert_eq!(got, $expected);
            }
        };
    }

    java_member_case!(zit_java_field_keeps_outer_class, "MethodSpec.java",
        "package com.squareup.javapoet;\nclass MethodSpec {\n static class Builder {\n  CodeBlock.Builder code;\n  void beginControlFlow(String s) {}\n  void run() {\n   code.beginControlFlow(\"x\");\n  }\n }\n}\n",
        7, "code.beginControlFlow", "void run()",
        [
            ("outer", NodeKind::Class, "MethodSpec", "com.squareup.javapoet::MethodSpec", "MethodSpec.java", 2),
            ("caller-owner", NodeKind::Class, "Builder", "com.squareup.javapoet::MethodSpec::Builder", "MethodSpec.java", 3),
            ("decoy", NodeKind::Method, "beginControlFlow", "com.squareup.javapoet::MethodSpec::Builder::beginControlFlow", "MethodSpec.java", 5),
            ("caller", NodeKind::Method, "run", "com.squareup.javapoet::MethodSpec::Builder::run", "MethodSpec.java", 6),
            ("target-outer", NodeKind::Class, "CodeBlock", "com.squareup.javapoet::CodeBlock", "CodeBlock.java", 2),
            ("target-owner", NodeKind::Class, "Builder", "com.squareup.javapoet::CodeBlock::Builder", "CodeBlock.java", 3),
            ("target", NodeKind::Method, "beginControlFlow", "com.squareup.javapoet::CodeBlock::Builder::beginControlFlow", "CodeBlock.java", 4),
        ],
        ("field", NodeKind::Field, "code", "com.squareup.javapoet::MethodSpec::Builder::code", "MethodSpec.java", 4, "CodeBlock.Builder code"),
        [("CodeBlock.java", "package com.squareup.javapoet;\nclass CodeBlock {\n static class Builder {\n  void beginControlFlow(String s) {}\n }\n}\n")],
        Some(("target".into(), ResolvedBy::InstanceMethod, 0.9)));

    java_member_case!(zit_java_imported_library_type_refused, "AnnotationSpecTest.java",
        "package com.squareup.javapoet;\nimport com.google.testing.compile.CompilationRule;\nclass AnnotationSpecTest {\n CompilationRule compilation;\n void run() {\n  compilation.getElements();\n }\n}\n",
        6, "compilation.getElements", "void run()",
        [
            ("caller-owner", NodeKind::Class, "AnnotationSpecTest", "com.squareup.javapoet::AnnotationSpecTest", "AnnotationSpecTest.java", 3),
            ("caller", NodeKind::Method, "run", "com.squareup.javapoet::AnnotationSpecTest::run", "AnnotationSpecTest.java", 5),
            ("decoy-outer", NodeKind::Class, "TypesEclipseTest", "com.squareup.javapoet::TypesEclipseTest", "TypesEclipseTest.java", 2),
            ("decoy-owner", NodeKind::Class, "CompilationRule", "com.squareup.javapoet::TypesEclipseTest::CompilationRule", "TypesEclipseTest.java", 3),
            ("decoy", NodeKind::Method, "getElements", "com.squareup.javapoet::TypesEclipseTest::CompilationRule::getElements", "TypesEclipseTest.java", 4),
        ],
        ("field", NodeKind::Field, "compilation", "com.squareup.javapoet::AnnotationSpecTest::compilation", "AnnotationSpecTest.java", 4, "CompilationRule compilation"),
        [("TypesEclipseTest.java", "package com.squareup.javapoet;\nclass TypesEclipseTest {\n static class CompilationRule {\n  void getElements() {}\n }\n}\n")],
        None);

    java_member_case!(zit_java_field_chain, "FieldSpec.java",
        "package com.squareup.javapoet;\nclass FieldSpec {\n FieldSpec(Builder builder) {\n  this.javadoc = builder.javadoc.build();\n }\n static class Builder {\n  CodeBlock.Builder javadoc;\n }\n}\n",
        4, "builder.javadoc.build", "FieldSpec(Builder builder)",
        [
            ("caller-owner", NodeKind::Class, "FieldSpec", "com.squareup.javapoet::FieldSpec", "FieldSpec.java", 2),
            ("caller", NodeKind::Method, "FieldSpec", "com.squareup.javapoet::FieldSpec::FieldSpec", "FieldSpec.java", 3),
            ("builder", NodeKind::Class, "Builder", "com.squareup.javapoet::FieldSpec::Builder", "FieldSpec.java", 6),
            ("target-outer", NodeKind::Class, "CodeBlock", "com.squareup.javapoet::CodeBlock", "CodeBlock.java", 2),
            ("target-owner", NodeKind::Class, "Builder", "com.squareup.javapoet::CodeBlock::Builder", "CodeBlock.java", 3),
            ("target", NodeKind::Method, "build", "com.squareup.javapoet::CodeBlock::Builder::build", "CodeBlock.java", 4),
            ("decoy-outer", NodeKind::Class, "JavaFile", "com.squareup.javapoet::JavaFile", "JavaFile.java", 2),
            ("decoy-owner", NodeKind::Class, "Builder", "com.squareup.javapoet::JavaFile::Builder", "JavaFile.java", 3),
            ("decoy", NodeKind::Method, "build", "com.squareup.javapoet::JavaFile::Builder::build", "JavaFile.java", 4),
        ],
        ("field", NodeKind::Field, "javadoc", "com.squareup.javapoet::FieldSpec::Builder::javadoc", "FieldSpec.java", 7, "CodeBlock.Builder javadoc"),
        [("CodeBlock.java", "package com.squareup.javapoet;\nclass CodeBlock {\n static class Builder {\n  CodeBlock build() { return null; }\n }\n}\n"),
         ("JavaFile.java", "package com.squareup.javapoet;\nclass JavaFile {\n static class Builder {\n  JavaFile build() { return null; }\n }\n}\n")],
        Some(("target".into(), ResolvedBy::InstanceMethod, 0.9)));

    java_member_case!(zit_java_static_field_call, "TypeNameTest.java",
        "package com.squareup.javapoet;\nclass TypeNameTest {\n void run() {\n  TypeName.INT.box();\n }\n}\n",
        4, "TypeName.INT.box", "void run()",
        [
            ("caller-owner", NodeKind::Class, "TypeNameTest", "com.squareup.javapoet::TypeNameTest", "TypeNameTest.java", 2),
            ("caller", NodeKind::Method, "run", "com.squareup.javapoet::TypeNameTest::run", "TypeNameTest.java", 3),
            ("target-owner", NodeKind::Class, "TypeName", "com.squareup.javapoet::TypeName", "TypeName.java", 2),
            ("target", NodeKind::Method, "box", "com.squareup.javapoet::TypeName::box", "TypeName.java", 5),
            ("decoy-owner", NodeKind::Class, "Other", "other::Other", "Other.java", 2),
            ("decoy", NodeKind::Method, "box", "other::Other::box", "Other.java", 3),
        ],
        ("constant", NodeKind::Constant, "INT", "com.squareup.javapoet::TypeName::INT", "TypeName.java", 3, "TypeName INT"),
        [("TypeName.java", "package com.squareup.javapoet;\nclass TypeName {\n public static final TypeName INT = new TypeName(\"int\");\n TypeName(String name) {}\n TypeName box() { return this; }\n}\n"),
         ("Other.java", "package other;\nclass Other {\n Object box() { return null; }\n}\n")],
        Some(("target".into(), ResolvedBy::InstanceMethod, 0.9)));
}
