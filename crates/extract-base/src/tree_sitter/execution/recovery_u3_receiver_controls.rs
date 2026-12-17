// codechi:test rit
//! Test-only receiver, chain and callee controls for the generic call port (recovery U3). Each expectation is the
//! pinned name from f2b04c92 src/extraction/tree-sitter.ts: extractCall (6072-6466) and the walker helpers at
//! 442-760. The outer call of a chain is emitted before the calls inside its receiver, as the existing
//! chained-call test shows.

use super::native_fixture::Native;
use super::observe::extract_checked;
use super::recovery_u3_calls_fixture::located_in;
use crate::tree_sitter::LanguageHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::ReferenceKind;
use ::tree_sitter::Node;

/// Call references emitted from the nodes named `owner`, in emission order.
fn calls_in<'a>(result: &'a ExtractionResult, owner: &str) -> Vec<&'a str> {
    let ids: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.name == owner)
        .map(|n| n.id.as_str())
        .collect();
    assert_eq!(ids.len(), 1, "{owner} must be extracted exactly once before its calls are read");
    result
        .unresolved_references
        .iter()
        .filter(|r| {
            ids.contains(&r.from_node_id.as_str())
                && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
        })
        .map(|r| r.reference_name.as_str())
        .collect()
}

fn ts_fixture(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_declaration"],
        classes: &["class_declaration"],
        methods: &["method_definition"],
        ..Native::bound("typescript", Language::Typescript)
    };
    extract_checked("src/test.ts", source, &native)
}

fn swift_fixture(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_declaration"],
        ..Native::bound("swift", Language::Swift)
    };
    extract_checked("src/test.swift", source, &native)
}

fn rust_fixture(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_item"],
        ..Native::bound("rust", Language::Rust)
    };
    extract_checked("src/test.rs", source, &native)
}

/// Kotlin's grammar gives a function body no field name, so the body is its `function_body` child.
struct KotlinBody;
impl LanguageHooks for KotlinBody {
    fn resolve_body<'a>(&self, node: Node<'a>, _field: &str) -> Option<Node<'a>> {
        (0..node.named_child_count())
            .filter_map(|i| node.named_child(i))
            .find(|n| n.kind() == "function_body")
    }
}

fn kotlin_fixture(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_declaration"],
        hooks: Box::new(KotlinBody),
        ..Native::bound("kotlin", Language::Kotlin)
    };
    extract_checked("src/test.kt", source, &native)
}

// Pinned (peelTsJsReceiver 666-679, TS_JS_TRANSPARENT_RECEIVER_TYPES): `(x).m()`, `x!.m()`, `(x as T).m()` and
// `(await x).m()` call `m` on what `x` holds; the wrapper peels to the identifier, so the name is `x.m`.
#[test]
fn recovery_u3_ts_wrappers_are_peeled_to_the_called_identifier() {
    let result = ts_fixture("async function f() { (x).m(); x!.n(); (x as T).o(); (await y).p(); }");
    assert_eq!(calls_in(&result, "f"), ["x.m", "x.n", "x.o", "y.p"]);
}

// Pinned (LITERAL_RECEIVER_TYPES 442-458, the literal return in extractCall): a string or array literal receiver
// calls a builtin; a subscript and a parenthesized binary receiver have no static type. Each emits nothing.
#[test]
fn recovery_u3_ts_literal_and_dynamic_receivers_emit_no_call() {
    let result = ts_fixture(
        "function f() { \"x\".toUpperCase(); [1].map(g); handlers[type].run(); (a ?? b).map(h); }",
    );
    assert_eq!(calls_in(&result, "f"), Vec::<&str>::new());
}

// Pinned (isUnresolvedTsJsChain 623-629, tsThisSubscriptReceiver 724-737, quotedIdentifier 713-716): an
// identifier-rooted chain keeps its path; `this.field.m` keeps the field; `this.field[k].m` keeps `this.field[]`;
// `this['svc'].m` keeps the quoted field name, `this.svc`.
#[test]
fn recovery_u3_ts_identifier_and_this_field_chains_keep_their_path() {
    let result = ts_fixture(
        "function f() { a.b.m(); this.cache.get(k); this.items[0].save(); this['svc'].start(); }",
    );
    assert_eq!(
        calls_in(&result, "f"),
        ["a.b.m", "this.cache.get", "this.items[].save", "this.svc.start"]
    );
}

// Pinned (THIS_FIELD_PROPERTY_TYPES 496): an ES private field receiver keeps its `#` in the name.
#[test]
fn recovery_u3_ts_private_field_receiver_keeps_the_hash() {
    let result = ts_fixture("class C { #items = []; m() { this.#items.add(v); } }");
    assert_eq!(calls_in(&result, "m"), ["this.#items.add"]);
}

// Pinned (extractCall call-receiver branch, 6072-6466; peelTsPrefixedCallee 648-658): a call receiver encodes its
// inner callee as `inner().method`, and the inner call is its own reference. A constructor receiver encodes
// `new Class().method`. `(await list()).map()` peels the await first.
#[test]
fn recovery_u3_ts_call_and_constructor_receivers_keep_the_inner_callee() {
    let result = ts_fixture(
        "async function f() { make().run(); new Runner().run(); (await list()).map(); }",
    );
    assert_eq!(
        calls_in(&result, "f"),
        ["make().run", "make", "new Runner().run", "list().map", "list"]
    );
}

// Pinned (extractCall 5818 and 5998-6002, peelTsPrefixedCallee 648-658, tsJsCalleeName 694-705): `await f<T>(x)`
// parses as a call whose callee is `await f`; the await is peeled and the reference sits at `f`. A plain `await h(y)`
// wraps the whole call, whose callee `h` is where the call starts.
#[test]
fn recovery_u3_ts_awaited_generic_callee_is_peeled_and_placed_at_the_callee() {
    let result = ts_fixture("async function g() { await f<T>(x); await h(y); }");
    assert_eq!(located_in(&result, "g", EdgeKind::Calls), [("f", 1, 27), ("h", 1, 42)]);
}

// Pinned (keepsBareTsJsReceiver 749-759): `this` and a `window` chain collapse to the bare method name; the resolver
// reads the owner off the enclosing class or the project global.
#[test]
fn recovery_u3_ts_this_and_window_receivers_collapse_to_the_bare_method() {
    let result = ts_fixture("function f() { this.m(); window.Foo.bar(); }");
    assert_eq!(calls_in(&result, "f"), ["m", "bar"]);
}

// Pinned (isSwiftCallWrapper 509-512, peelSwiftCallWrappers 520-528, swiftUnwrappedText 601-615): `try! Foo.make().bar()`
// parses as `(try! Foo.make()).bar()`; the wrapper peels and the inner callee is re-encoded as `Foo.make().bar`, with
// the inner call `Foo.make` as its own reference.
#[test]
fn recovery_u3_swift_try_bang_peels_to_the_type_path_call() {
    let result = swift_fixture("func f() { try! Foo.make().bar() }");
    assert_eq!(calls_in(&result, "f"), ["Foo.make().bar", "Foo.make"]);
}

// Pinned (SWIFT_TYPE_PATH_RECEIVER 498, swiftUnwrappedText 601-615): a type path keeps its path, an instance chain
// collapses to the method, and a prefix operator on the path head is not part of it (`!Settings.Defaults.isOn()`).
#[test]
fn recovery_u3_swift_type_path_is_kept_and_instance_chains_stay_bare() {
    let result = swift_fixture(
        "func f() { API.PackageController.GetRoute.query(on: x); self.store.load(); viewModel.state.reset(); !Settings.Defaults.isOn() }",
    );
    assert_eq!(
        calls_in(&result, "f"),
        ["API.PackageController.GetRoute.query", "load", "reset", "Settings.Defaults.isOn"]
    );
}

// Pinned (isSwiftCallWrapper 509-512): `try await` wraps the whole call, so the receiver is still the identifier
// `store`.
#[test]
fn recovery_u3_swift_try_and_await_wrap_the_call_not_its_receiver() {
    let result = swift_fixture("func f() async throws { try await store.load() }");
    assert_eq!(calls_in(&result, "f"), ["store.load"]);
}

// Pinned (generic callee unwrap 6020-6023; stripRustTurbofish 537-555): a path's turbofish is no part of the callee
// name.
#[test]
fn recovery_u3_rust_turbofish_is_dropped_from_path_callees() {
    let result = rust_fixture("fn f() { Vec::<u8>::new(); Store::with_capacity::<u8>(4); }");
    assert_eq!(calls_in(&result, "f"), ["Vec::new", "Store::with_capacity"]);
}

// Pinned (rustReceiverChain 570-594 with the generic unwrap at 583): a receiver written with a turbofish keeps its
// chain as `x.get()`; an associated-function receiver with a turbofish is re-encoded as `Foo::create()`.
#[test]
fn recovery_u3_rust_turbofish_receivers_keep_their_chain() {
    let result = rust_fixture("fn f() { x.get::<u8>(1).foo(); Foo::create::<T>().run(); }");
    assert_eq!(
        calls_in(&result, "f"),
        ["x.get().foo", "x.get", "Foo::create().run", "Foo::create"]
    );
}

// Pinned (rustReceiverChain 570-594; the self and self-field branches of extractCall at 6141-6160): fields and calls
// on `self` or a name keep their chain; a parenthesized receiver keeps the bare method name.
#[test]
fn recovery_u3_rust_receiver_chains_keep_fields_and_calls() {
    let result = rust_fixture(
        "fn f() { self.services.store.put(); self.store().put(); vis.map.get(); (a.b()).c(); }",
    );
    assert_eq!(
        calls_in(&result, "f"),
        ["self.services.store.put", "self.store().put", "self.store", "vis.map.get", "c", "a.b"]
    );
}

// Pinned (RUST_RECEIVER_CHAIN_MAX_LINKS = 16, helper block 509-616): a chain of sixteen field links is kept; seventeen
// links keep the bare method name.
#[test]
fn recovery_u3_rust_receiver_chain_keeps_sixteen_links_and_drops_seventeen() {
    let links: Vec<String> = (1..=17).map(|i| format!("f{i}")).collect();
    let sixteen = links[..16].join(".");
    let source = format!(
        "fn kept() {{ a.{sixteen}.run(); }}\nfn dropped() {{ a.{}.run(); }}\n",
        links.join(".")
    );
    let result = rust_fixture(&source);
    let kept = format!("a.{sixteen}.run");
    assert_eq!(calls_in(&result, "kept"), [kept.as_str()]);
    assert_eq!(calls_in(&result, "dropped"), ["run"]);
}

// Pinned (extractKotlinInfixCall 5290-5306, dispatch at 1996): an infix call with a plain left operand names
// `receiver.fn`; `this` or any non-identifier operand gives the bare name; a literal operand emits nothing.
#[test]
fn recovery_u3_kotlin_infix_names_the_plain_left_operand() {
    let result = kotlin_fixture("fun f() { a foo b; this bar c; 1 foo d; }");
    assert_eq!(calls_in(&result, "f"), ["a.foo", "bar"]);
}

// Pinned (KOTLIN_RECEIVER_CHAIN 460: a name or `this`, then one to three more segments): a four-segment receiver keeps
// its chain; a five-segment receiver collapses to the bare method name.
#[test]
fn recovery_u3_kotlin_receiver_chains_are_bounded_to_four_segments() {
    let result = kotlin_fixture(
        "fun f() { engine.pump.drain(); this.engine.drain(); a?.b?.c(); a.b.c.d.run(); a.b.c.d.e.run(); }",
    );
    assert_eq!(
        calls_in(&result, "f"),
        ["engine.pump.drain", "this.engine.drain", "a.b.c", "a.b.c.d.run", "run"]
    );
}

// Pinned (extractCall call-receiver branch, 6072-6466): a Kotlin companion-factory receiver keeps the type, as
// `Foo.getInstance().bar`; the inner call `Foo.getInstance` is its own reference.
#[test]
fn recovery_u3_kotlin_companion_factory_receiver_keeps_the_type() {
    let result = kotlin_fixture("fun f() { Foo.getInstance().bar(); }");
    assert_eq!(calls_in(&result, "f"), ["Foo.getInstance().bar", "Foo.getInstance"]);
}
