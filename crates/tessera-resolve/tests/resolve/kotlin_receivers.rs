//! Kotlin member calls no declared type decides, through the fork's `matchMethodCall` strategies (name-matcher.ts
//! :25106-25546), over source files and hand-made extractor-shaped nodes from michaelbull/kotlin-result.

use ::resolve_driver::ReferenceResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn node(kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    Node {
        id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
        kind, name: qualified.rsplit("::").next().unwrap().into(),
        qualified_name: qualified.into(), file_path: file.into(), language: Language::Kotlin,
        start_line: start, end_line: end, start_column: 0, end_column: 0,
        docstring: None, signature: None, visibility: None, is_exported: None,
        is_async: None, is_static: None, is_abstract: None, decorators: None,
        type_parameters: None, return_type: None, updated_at: 0,
    }
}

const RESULT: &str = "kotlin-result/src/commonMain/kotlin/com/github/michaelbull/result/Result.kt";
const ITERABLE: &str = "kotlin-result/src/commonMain/kotlin/com/github/michaelbull/result/Iterable.kt";
const TRY: &str = "kotlin-result-coroutines/src/commonMain/kotlin/com/github/michaelbull/result/coroutines/flow/Try.kt";
const UNIMPORTED: &str = "kotlin-result-coroutines/src/commonMain/kotlin/com/github/michaelbull/result/coroutines/flow/Plain.kt";
const ZIP: &str = "kotlin-result/src/commonMain/kotlin/com/github/michaelbull/result/Zip.kt";
const ZIP_TEST: &str = "kotlin-result/src/commonTest/kotlin/com/github/michaelbull/result/ZipTest.kt";

const FILES: &[(&str, &str)] = &[
    (RESULT, r#"package com.github.michaelbull.result

@Suppress("UNCHECKED_CAST", "NOTHING_TO_INLINE")
public inline fun <V, E, F> Result<V, E>.asErr(): Result<Nothing, F> {
    return this as Result<Nothing, F>
}

public value class Result<out V, out E> internal constructor(
    private val inlineValue: Any?,
) {
    public val isOk: Boolean
        get() = inlineValue !is Failure<*>
}
"#),
    (ITERABLE, r#"package com.github.michaelbull.result

public fun <V, E> Iterable<Result<V, E>>.combine(): Result<List<V>, E> {
    val values = map { result ->
        when {
            result.isOk -> result.value
            else -> return result.asErr()
        }
    }
    return Ok(values)
}
"#),
    (TRY, r#"package com.github.michaelbull.result.coroutines.flow

import com.github.michaelbull.result.Err
import com.github.michaelbull.result.Ok
import com.github.michaelbull.result.Result
import com.github.michaelbull.result.asErr
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.transform

public suspend inline fun <T, E> Flow<T>.tryFilter(
    crossinline predicate: suspend (T) -> Result<Boolean, E>,
): Result<List<T>, E> {
    val values = ArrayList<T>()

    val firstError = transform { element ->
        val result = predicate(element)

        when {
            result.isErr -> emit(result)
            result.value -> values.add(element)
        }
    }.firstOrNull()

    return when (firstError) {
        null -> Ok(values)
        else -> firstError.asErr()
    }
}
"#),
    (UNIMPORTED, r#"package com.github.michaelbull.result.coroutines.flow

import com.github.michaelbull.result.Ok
import com.github.michaelbull.result.Result
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.transform

public suspend inline fun <T, E> Flow<T>.tryFilter(
    crossinline predicate: suspend (T) -> Result<Boolean, E>,
): Result<List<T>, E> {
    val values = ArrayList<T>()

    val firstError = transform { element ->
        val result = predicate(element)

        when {
            result.isErr -> emit(result)
            result.value -> values.add(element)
        }
    }.firstOrNull()

    return when (firstError) {
        null -> Ok(values)
        else -> firstError.asErr()
    }
}
"#),
    (ZIP, r#"package com.github.michaelbull.result

public inline fun <T1, T2, E, V> zip(
    producer1: Producer<T1, E>,
    producer2: Producer<T2, E>,
    transform: (T1, T2) -> V,
): Result<V, E> {
    return producer1().flatMap { v1 -> producer2().map { v2 -> transform(v1, v2) } }
}

public inline fun <T1, T2, T3, E, V> zip(
    producer1: Producer<T1, E>,
    producer2: Producer<T2, E>,
    producer3: Producer<T3, E>,
    transform: (T1, T2, T3) -> V,
): Result<V, E> {
    return producer1().flatMap { v1 -> producer2().flatMap { v2 -> producer3().map { v3 -> transform(v1, v2, v3) } } }
}
"#),
    (ZIP_TEST, r#"package com.github.michaelbull.result

class ZipTest {
    fun returnsTransformedValueIfBothOk() {
        val result = zip(
            { Ok(10) },
            { Ok(20) },
            Int::plus,
        )
    }

    fun returnsTransformedValueIfAllOk() {
        val result = zip(
            { Ok(10) },
            { Ok(20) },
            { Ok(30) },
            { a, b, c -> a + b + c },
        )
    }
}
"#),
];

fn project() -> MemoryContext {
    let mut ctx = MemoryContext::default();
    for (file, text) in FILES {
        ctx.add_file(file, text);
    }
    for n in [
        node(NodeKind::Method, "Result::asErr", RESULT, 4, 6),
        node(NodeKind::Class, "com.github.michaelbull.result::Result", RESULT, 8, 13),
        node(NodeKind::Method, "Iterable::combine", ITERABLE, 3, 11),
        node(NodeKind::Method, "Flow::tryFilter", TRY, 11, 29),
        node(NodeKind::Method, "Flow::tryFilter", UNIMPORTED, 9, 27),
        node(NodeKind::Function, "com.github.michaelbull.result::zip", ZIP, 3, 9),
        node(NodeKind::Function, "com.github.michaelbull.result::zip", ZIP, 11, 18),
        node(NodeKind::Class, "com.github.michaelbull.result::ZipTest", ZIP_TEST, 3, 20),
        node(NodeKind::Method, "ZipTest::returnsTransformedValueIfBothOk", ZIP_TEST, 4, 10),
        node(NodeKind::Method, "ZipTest::returnsTransformedValueIfAllOk", ZIP_TEST, 12, 19),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// The `calls` edges at `line` of the reference `name` written in `from` (a file holding one node of `from_qn`).
fn calls(name: &str, from: &str, from_qn: &str, line: u32) -> Vec<(String, Option<f64>, Option<String>)> {
    target_nodes(name, from, from_qn, line).into_iter().map(|(target, confidence, by)| (target.qualified_name, confidence, by)).collect()
}

/// The start lines of the `calls` edges' targets at `line` of the reference `name` written in `from` inside `from_qn`.
fn target_lines(name: &str, from: &str, from_qn: &str, line: u32) -> Vec<u32> {
    target_nodes(name, from, from_qn, line).into_iter().map(|(target, _, _)| target.start_line).collect()
}

/// The targets of the `calls` edges at `line`, with each edge's confidence and strategy.
fn target_nodes(name: &str, from: &str, from_qn: &str, line: u32) -> Vec<(Node, Option<f64>, Option<String>)> {
    let ctx = project();
    let caller = ctx.get_nodes_in_file(from).into_iter().find(|n| n.qualified_name == from_qn).unwrap();
    let reference = UnresolvedRef {
        from_node_id: caller.id.clone(), reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls), line, column: 0,
        file_path: from.into(), language: Language::Kotlin,
        candidates: None, row_id: None, name_tail: None,
    };
    let resolver = ReferenceResolver::new(&ctx);
    let resolved = resolver.resolve_one(&reference).into_iter().collect::<Vec<_>>();
    resolver.create_edges(&resolved).into_iter()
        .filter(|edge| edge.kind == EdgeKind::Calls && edge.line == Some(line))
        .map(|edge| {
            let meta = edge.metadata.as_ref();
            (
                ctx.get_node_by_id(&edge.target).unwrap(),
                meta.and_then(|m| m.get("confidence")).and_then(|v| v.as_f64()),
                meta.and_then(|m| m.get("resolvedBy")).and_then(|v| v.as_str()).map(String::from),
            )
        })
        .collect()
}

fn edge(target: &str, confidence: f64, by: &str) -> Vec<(String, Option<f64>, Option<String>)> {
    vec![(target.to_string(), Some(confidence), Some(by.to_string()))]
}

pub(crate) const CASES: &[crate::Case] = &[
    ("kotlin_lone_extension_by_name_when_the_file_imports_it", || {
        // Fork strategy 3 (name-matcher.ts:25409-25445): the one `asErr` the importing file can see, 0.7.
        assert_eq!(calls("firstError.asErr", TRY, "Flow::tryFilter", 27), edge("Result::asErr", 0.7, "instance-method"));
    }),
    ("kotlin_no_extension_the_file_does_not_import", || {
        // Fork :25329-25335: an extension from another package with no import is no candidate at all.
        assert_eq!(calls("firstError.asErr", UNIMPORTED, "Flow::tryFilter", 25), vec![]);
    }),
    ("kotlin_receiver_named_after_its_class", || {
        // Fork strategy 2 (:25242-25294): `result` names class `Result`, whose file declares the extension, 0.8.
        assert_eq!(calls("result.asErr", ITERABLE, "Iterable::combine", 7), edge("Result::asErr", 0.8, "instance-method"));
    }),
    ("kotlin_call_takes_the_same_owner_overload_its_arguments_fit", || {
        // Fork `retargetSelfOverload` (name-matcher.ts:32391-32442, :32316): of the two top-level `zip`s of one file and
        // package, a call with three arguments is the three-parameter one (line 3), with four the four-parameter one
        // (line 11).
        let mut failures = Vec::new();
        for (from_qn, line, want) in [
            ("ZipTest::returnsTransformedValueIfBothOk", 5, vec![3]),
            ("ZipTest::returnsTransformedValueIfAllOk", 13, vec![11]),
        ] {
            let got = target_lines("zip", ZIP_TEST, from_qn, line);
            if got != want {
                failures.push(format!("{from_qn}:{line}: got {got:?}, want {want:?}"));
            }
        }
        assert!(failures.is_empty(), "{failures:#?}");
    }),
];
