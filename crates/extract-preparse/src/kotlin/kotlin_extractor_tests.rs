// codechi:test rit
//! Kotlin walker cases from the fork at 4fdda779. They run the whole walker, so they are integration tests.

use super::KotlinExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind, Visibility};

mod integration {
    use super::*;

    fn call_owners<'a>(result: &'a ExtractionResult, name: &str) -> Vec<&'a str> {
        let mut owners: Vec<_> = result.unresolved_references.iter()
            .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls) && r.reference_name == name)
            .map(|r| result.nodes.iter().find(|n| n.id == r.from_node_id).unwrap().name.as_str())
            .collect();
        owners.sort_unstable();
        owners
    }

    // __tests__/extraction.test.ts:2438
    #[test]
    fn zit_kotlin_class_declaration() {
        let result = extract_tree_sitter("UserRepository.kt", "class UserRepository(private val database: Database) {\n    fun findById(id: String): User? {\n        return database.query(id)\n    }\n}\n", &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.name == "UserRepository"));
    }

    // __tests__/extraction.test.ts:2473
    #[test]
    fn zit_kotlin_suspend_is_async() {
        let result = extract_tree_sitter("loader.kt", "suspend fun loadData(): List<String> {\n    delay(1000)\n    return listOf(\"a\", \"b\", \"c\")\n}\n", &KotlinExtractor);
        let f = result.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "loadData").unwrap();
        assert_eq!(f.is_async, Some(true));
    }

    // __tests__/extraction.test.ts:2487
    #[test]
    fn zit_kotlin_fun_interface_and_method() {
        let result = extract_tree_sitter("listener.kt", "\nfun interface OnObjectRetainedListener {\n  fun onObjectRetained()\n}\n", &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "OnObjectRetainedListener"));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.qualified_name == "OnObjectRetainedListener::onObjectRetained"));
    }

    // __tests__/kernel-kotlin-parity.test.ts:120
    #[test]
    fn zit_kotlin_fun_interface_does_not_swallow_following_interface() {
        let source = "package p\n\nfun interface Transformer {\n    fun transform(x: Int): Int\n}\n\n/** Next. */\ninterface Sink {\n    fun put(x: Int)\n}\n\nfun after() { work() }\n";
        let result = extract_tree_sitter("src/FunIface.kt", source, &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Transformer"));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Sink"));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.qualified_name.ends_with("Sink::put")));
    }

    // __tests__/extraction.test.ts:2550
    #[test]
    fn zit_kotlin_fun_interface_with_annotated_method() {
        let source = "\nimport java.io.IOException\n\nfun interface Interceptor {\n  @Throws(IOException::class)\n  fun intercept(chain: Chain): Response\n}\n";
        let result = extract_tree_sitter("interceptor.kt", source, &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Interceptor"));
    }

    // __tests__/extraction.test.ts:2569
    #[test]
    fn zit_kotlin_parent_interface_keeps_methods_with_nested_fun_interface() {
        let source = "\ninterface WebSocket {\n  fun request(): Request\n  fun send(text: String): Boolean\n  fun cancel()\n  fun interface Factory {\n    fun newWebSocket(request: Request): WebSocket\n  }\n}\n";
        let result = extract_tree_sitter("websocket.kt", source, &KotlinExtractor);
        for name in ["request", "send", "cancel"] {
            assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Method && n.name == name && n.qualified_name.starts_with("WebSocket::")), "{name}");
        }
    }

    // __tests__/extraction.test.ts:2594
    #[test]
    fn zit_kotlin_package_qualifies_declarations() {
        let source = "\npackage com.example.foo\n\nclass Bar {\n  fun greet(): String = \"hi\"\n}\n\nfun util(): Int = 42\n";
        let result = extract_tree_sitter("Bar.kt", source, &KotlinExtractor);
        for (kind, name, qualified) in [(NodeKind::Namespace, "com.example.foo", "com.example.foo"), (NodeKind::Class, "Bar", "com.example.foo::Bar"), (NodeKind::Method, "greet", "com.example.foo::Bar::greet"), (NodeKind::Function, "util", "com.example.foo::util")] {
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name && n.qualified_name == qualified), "{name}");
        }
    }

    // __tests__/extraction.test.ts:2630
    #[test]
    fn zit_kotlin_no_package_has_no_namespace() {
        let result = extract_tree_sitter("Bar.kt", "\nclass Bar {\n  fun greet() = \"hi\"\n}\n", &KotlinExtractor);
        assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Namespace));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Class && n.qualified_name == "Bar"));
    }

    // __tests__/extraction.test.ts:3254
    #[test]
    fn zit_kotlin_simple_import_signature() {
        let result = extract_tree_sitter("Main.kt", "import java.io.IOException", &KotlinExtractor);
        let n = result.nodes.iter().find(|n| n.kind == NodeKind::Import).unwrap();
        assert_eq!(n.name, "java.io.IOException");
        assert_eq!(n.signature.as_deref(), Some("import java.io.IOException"));
    }

    // __tests__/extraction.test.ts:3264
    #[test]
    fn zit_kotlin_aliased_import() {
        let result = extract_tree_sitter("Utils.kt", "import okhttp3.Request.Builder as RequestBuilder", &KotlinExtractor);
        let n = result.nodes.iter().find(|n| n.kind == NodeKind::Import).unwrap();
        assert_eq!(n.name, "okhttp3.Request.Builder");
        assert!(n.signature.as_deref().unwrap().contains("as RequestBuilder"));
    }

    // __tests__/extraction.test.ts:3274
    #[test]
    fn zit_kotlin_wildcard_import() {
        let result = extract_tree_sitter("Time.kt", "import java.util.concurrent.TimeUnit.*", &KotlinExtractor);
        let n = result.nodes.iter().find(|n| n.kind == NodeKind::Import).unwrap();
        assert_eq!(n.name, "java.util.concurrent.TimeUnit");
        assert!(n.signature.as_deref().unwrap().contains(".*"));
    }

    // __tests__/kernel-kotlin-parity.test.ts:108; __tests__/fixtures/kernel-parity/torture.kt:49
    // src/extraction/languages/kotlin.ts:92
    #[test]
    fn zit_kotlin_property_kind_follows_enclosing_scope() {
        let source = "val topVal: Int = 3\nvar topVar = 1\nclass WidgetK {\n    val area: Int = 3\n    var label: String? = null\n    companion object {\n        val SHARED = 1\n        var count = 0\n    }\n}\nobject Registry {\n    val instances = 1\n    var count = 0\n}\n";
        let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
        for (kind, qn) in [(NodeKind::Constant, "topVal"), (NodeKind::Variable, "topVar"), (NodeKind::Field, "WidgetK::area"), (NodeKind::Field, "WidgetK::label")] {
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.qualified_name == qn), "{qn}");
        }
        for (kind, name) in [(NodeKind::Constant, "SHARED"), (NodeKind::Constant, "instances"), (NodeKind::Variable, "count")] {
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name), "{name}");
        }
        assert_eq!(result.nodes.iter().filter(|n| n.kind == NodeKind::Variable && n.name == "count").count(), 2);
    }

    // __tests__/extraction.test.ts:2728; src/extraction/languages/kotlin.ts:92
    #[test]
    fn zit_kotlin_destructuring_and_locals_mint_no_nodes() {
        let source = "\npackage p\n\nclass C {\n    init { val q = initCall() }\n    val (a, b) = makePair()\n}\n\nval (t1, t2) = topMakePair()\n";
        let result = extract_tree_sitter("C.kt", source, &KotlinExtractor);
        for name in ["q", "a", "b", "t1", "t2"] {
            assert!(!result.nodes.iter().any(|n| n.name == name), "{name}");
        }
    }

    // __tests__/extraction.test.ts:2728
    #[test]
    fn zit_kotlin_destructuring_and_init_calls_belong_to_enclosing_scope() {
        let source = "\npackage p\n\nclass C {\n    init { val q = initCall() }\n    val (a, b) = makePair()\n}\n\nval (t1, t2) = topMakePair()\n";
        let result = extract_tree_sitter("C.kt", source, &KotlinExtractor);
        assert_eq!(call_owners(&result, "initCall"), ["C"]);
        assert_eq!(call_owners(&result, "makePair"), ["C"]);
        assert_eq!(call_owners(&result, "topMakePair"), ["p"]);
    }

    // __tests__/extraction.test.ts:2696
    #[test]
    fn zit_kotlin_accessors_attribute_calls_to_property() {
        let source = "\npackage p\n\nclass C {\n    val sameLine: Int get() = compute()\n    val nextLine: Int\n        get() = compute()\n    var written: Int = 0\n        set(v) { store(v) }\n    private fun compute(): Int = 1\n    private fun store(v: Int) {}\n}\n";
        let result = extract_tree_sitter("C.kt", source, &KotlinExtractor);
        assert_eq!(call_owners(&result, "compute"), ["nextLine", "sameLine"]);
        assert_eq!(call_owners(&result, "store"), ["written"]);
        for name in ["sameLine", "nextLine", "written"] {
            assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Field && n.name == name));
        }
    }

    // __tests__/extraction.test.ts:2678
    #[test]
    fn zit_kotlin_property_initializer_calls_belong_to_property() {
        let source = "\npackage repro\n\nclass Repro {\n    private val fieldLambda: () -> Unit = { target() }\n    private val samField = Runnable { target() }\n    private val plain = target()\n    private val delegated by lazy { target() }\n    private val anonObject = object : Runnable { override fun run() { target() } }\n    fun directCall() { target() }\n    fun lambdaInMethod() { run { target() } }\n    private fun target() {}\n}\n";
        let result = extract_tree_sitter("Repro.kt", source, &KotlinExtractor);
        assert_eq!(call_owners(&result, "target"), ["delegated", "directCall", "fieldLambda", "lambdaInMethod", "plain", "run", "samField"]);
    }

    // __tests__/kernel-kotlin-parity.test.ts:108; __tests__/fixtures/kernel-parity/torture.kt:116
    // src/extraction/languages/kotlin.ts:462
    #[test]
    fn zit_kotlin_classifies_interface_enum_and_class() {
        let source = "interface Drawable {\n    fun draw()\n}\nenum class Color {\n    RED, GREEN, BLUE\n}\ndata class DataK(val a: Int, val b: String)\n";
        let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
        for (kind, name) in [(NodeKind::Interface, "Drawable"), (NodeKind::Enum, "Color"), (NodeKind::Class, "DataK")] {
            assert!(result.nodes.iter().any(|n| n.kind == kind && n.name == name), "{name}");
        }
    }

    // __tests__/kernel-kotlin-parity.test.ts:108; __tests__/fixtures/kernel-parity/torture.kt:16
    // src/extraction/languages/kotlin.ts:476
    #[test]
    fn zit_kotlin_extension_receiver_qualifies_function() {
        let source = "fun WidgetK.extend(n: Int): Int {\n    render()\n    return n\n}\n";
        let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.name == "extend" && n.qualified_name == "WidgetK::extend"));
    }

    // __tests__/fixtures/kernel-parity/torture.kt:11; src/extraction/languages/kotlin.ts:20,497
    #[test]
    fn zit_kotlin_function_signature_and_return_type() {
        let source = "fun topLevel(x: Int, s: String): WidgetK {\n    return WidgetK(x)\n}\n";
        let result = extract_tree_sitter("torture.kt", source, &KotlinExtractor);
        let n = result.nodes.iter().find(|n| n.name == "topLevel").unwrap();
        assert_eq!(n.signature.as_deref(), Some("(x: Int, s: String): WidgetK"));
        assert_eq!(n.return_type.as_deref(), Some("WidgetK"));
    }

    // __tests__/fixtures/kernel-parity/torture.kt:28; src/extraction/languages/kotlin.ts:5
    #[test]
    fn zit_kotlin_property_visibility() {
        let result = extract_tree_sitter("torture.kt", "private val hiddenTop = 1\ninternal var sharedTop = 2\n", &KotlinExtractor);
        assert_eq!(result.nodes.iter().find(|n| n.name == "hiddenTop").unwrap().visibility, Some(Visibility::Private));
        assert_eq!(result.nodes.iter().find(|n| n.name == "sharedTop").unwrap().visibility, Some(Visibility::Internal));
    }

    // __tests__/extraction.test.ts:6363
    #[test]
    fn zit_kotlin_expect_actual_decorators() {
        let expected = extract_tree_sitter("common/SystemProps.kt", "package demo.internal\n\nexpect fun systemProp(name: String): String?\n", &KotlinExtractor);
        let actual = extract_tree_sitter("jvm/SystemProps.kt", "package demo.internal\n\nactual fun systemProp(name: String): String? = System.getProperty(name)\n", &KotlinExtractor);
        let a = expected.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "systemProp").unwrap();
        let b = actual.nodes.iter().find(|n| n.kind == NodeKind::Function && n.name == "systemProp").unwrap();
        assert!(a.decorators.as_ref().unwrap().iter().any(|d| d == "expect"));
        assert!(b.decorators.as_ref().unwrap().iter().any(|d| d == "actual"));
    }

    // __tests__/kotlin-newer-syntax.test.ts:67
    #[test]
    fn zit_kotlin_new_syntax_rewrites_preserve_enclosing_methods() {
        let source = "package app\n\nclass Dialect(private val mode: Int) {\n    fun sql(value: Any?): String = when (value) {\n        is String if mode == 2 -> \"text\"\n        is Int if (\n            mode > 0\n        ) -> \"int\"\n        is Long -> if (mode == 1) \"long\" else \"big\"\n        else -> \"other\"\n    }\n\n    fun ranges(n: Int) {\n        for (i in 0..<n) println(i)\n    }\n\n    fun path(team: String) = $$\"?(@.user.team == $team)\"\n\n    fun adjust(body: Op<Boolean>?.() -> Op<Boolean>): Dialect = this\n\n    fun after(): Int = 1\n}\n\nclass Op<T>\n";
        let result = extract_tree_sitter("src/Dialect.kt", source, &KotlinExtractor);
        let mut methods: Vec<_> = result.nodes.iter().filter(|n| n.kind == NodeKind::Method).map(|n| n.qualified_name.as_str()).collect();
        methods.sort_unstable();
        assert_eq!(methods, ["app::Dialect::adjust", "app::Dialect::after", "app::Dialect::path", "app::Dialect::ranges", "app::Dialect::sql"]);
    }

    // __tests__/kotlin-split-constructor-std-chain.test.ts:64
    #[test]
    fn zit_kotlin_split_constructor_rewrite_keeps_method_owner() {
        let source = "package okio\n\nexpect open class ByteString\n// Trusted internal constructor doesn't clone data.\ninternal constructor(data: ByteArray) : Comparable<ByteString> {\n  fun hex(): String\n  fun toByteArray(): ByteArray\n}\n";
        let result = extract_tree_sitter("src/commonMain/kotlin/okio/ByteString.kt", source, &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.name == "hex" && n.qualified_name == "okio::ByteString::hex"));
    }

    // __tests__/kotlin-infix-e-parse.test.ts:51
    #[test]
    fn zit_kotlin_infix_e_call_preserves_enclosing_methods() {
        let source = "package app\n\ninfix fun Int.eq(other: Int): Boolean = this == other\n\nclass Ops {\n    fun same(a: Int, b: Int): Boolean = a eq b\n\n    fun found(id1: Int): Int = listOf(1).filter { it eq id1 }.single()\n}\n";
        let result = extract_tree_sitter("src/Ops.kt", source, &KotlinExtractor);
        let mut names: Vec<_> = result.nodes.iter().filter(|n| n.qualified_name.starts_with("app::Ops::")).map(|n| n.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, ["found", "same"]);
    }
}
