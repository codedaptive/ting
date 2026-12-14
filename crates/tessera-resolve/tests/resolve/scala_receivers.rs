//! Scala member calls no declared type decides, through the fork's `matchMethodCall` strategies (name-matcher.ts
//! :25106-25546), over source files and hand-made extractor-shaped nodes from scopt/scopt.

use ::resolve_driver::ReferenceResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::{EdgeKind, Language, Node, NodeKind, ReferenceKind};

fn node(kind: NodeKind, qualified: &str, file: &str, start: u32, end: u32) -> Node {
    Node {
        id: format!("{}:{file}:{qualified}:{start}", kind.as_str()),
        kind, name: qualified.rsplit("::").next().unwrap().into(),
        qualified_name: qualified.into(), file_path: file.into(), language: Language::Scala,
        start_line: start, end_line: end, start_column: 0, end_column: 0,
        docstring: None, signature: None, visibility: None, is_exported: None,
        is_async: None, is_static: None, is_abstract: None, decorators: None,
        type_parameters: None, return_type: None, updated_at: 0,
    }
}

const OPTION_PARSER: &str = "shared/src/main/scala/scopt/OptionParser.scala";
const OPARSER: &str = "shared/src/main/scala/scopt/OParser.scala";
const ORUNNER: &str = "shared/src/main/scala/scopt/ORunner.scala";
const SPEC: &str = "shared/src/test/scala/scopttest/ImmutableParserSpec.scala";

const FILES: &[(&str, &str)] = &[
    (OPTION_PARSER, r#"package scopt

abstract class OptionParser[C](programName: String) extends OptionDefCallback[C] { self =>
  protected val options = new ListBuffer[OptionDef[_, C]]

  def usage: String = ORunner.renderUsage(renderingMode, optionsWithProgramName)._2

  def parse(args: CSeq[String], init: C): Option[C] =
    OParser.parse(OParser(options.head, options.tail.toList), args, init)

  def help(name: String): OptionDef[Unit, C] = makeDef[Unit](OptionDefKind.OptHelp, name)

  def help(x: Char, name: String): OptionDef[Unit, C] =
    help(name).abbr(x.toString)
}
"#),
    (OPARSER, r#"package scopt

object OParser {
  def parse[C](parser: OParser[?, C], args: CSeq[String], init: C): Option[C] =
    runParser(parser, args, init)
}
"#),
    (ORUNNER, r#"package scopt

private[scopt] object ORunner {
  private[scopt] def renderUsage[C](mode: RenderingMode, options: List[OptionDef[_, C]]): (String, String) =
    ("", "")
}
"#),
    (SPEC, r#"package scopttest

class ImmutableParserSpec {
  val liftedOptionParser1 = new scopt.OptionParser[Config]("foo") {
    opt[Option[Int]]("foo").action((i, c) => c.copy(optIntValue = i))
  }
  def emptyLiftedOptionParser(args: String*): Unit = {
    val result = liftedOptionParser1.parse(args.toSeq, Config())
    assert(result.get.optIntValue == None)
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
        node(NodeKind::Class, "OptionParser", OPTION_PARSER, 3, 15),
        node(NodeKind::Method, "OptionParser::usage", OPTION_PARSER, 6, 6),
        node(NodeKind::Method, "OptionParser::parse", OPTION_PARSER, 8, 9),
        node(NodeKind::Method, "OptionParser::help", OPTION_PARSER, 11, 11),
        node(NodeKind::Method, "OptionParser::help", OPTION_PARSER, 13, 14),
        node(NodeKind::Module, "OParser", OPARSER, 3, 6),
        node(NodeKind::Method, "OParser::parse", OPARSER, 4, 5),
        node(NodeKind::Module, "ORunner", ORUNNER, 3, 6),
        node(NodeKind::Method, "ORunner::renderUsage", ORUNNER, 4, 5),
        node(NodeKind::Class, "ImmutableParserSpec", SPEC, 3, 11),
        node(NodeKind::Method, "ImmutableParserSpec::emptyLiftedOptionParser", SPEC, 7, 10),
    ] {
        ctx.add_node(n);
    }
    ctx
}

/// The `calls` edges at `line` of the reference `name` written in `from` inside the node `from_qn` that spans `line`.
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
    let caller = ctx.get_nodes_by_qualified_name(from_qn).into_iter()
        .find(|n| n.start_line <= line && line <= n.end_line).unwrap();
    let reference = UnresolvedRef {
        from_node_id: caller.id.clone(), reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls), line, column: 0,
        file_path: from.into(), language: Language::Scala,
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

pub(crate) const CASES: &[crate::Case] = &[
    ("scala_receiver_words_pick_among_methods_of_the_name", || {
        // Fork strategy 3's receiver-word score (name-matcher.ts:25447-25540): `liftedOptionParser1` shares `Option` and
        // `Parser` with `OptionParser`, more than with `OParser`, 0.65.
        assert_eq!(
            calls("liftedOptionParser1.parse", SPEC, "ImmutableParserSpec::emptyLiftedOptionParser", 8),
            vec![("OptionParser::parse".to_string(), Some(0.65), Some("instance-method".to_string()))]
        );
    }),
    ("scala_object_receiver_reaches_its_method", || {
        // Fork strategy 1 (:25106-25175): `ORunner` names the `object`, whose own `renderUsage` is taken, 0.85.
        assert_eq!(
            calls("ORunner.renderUsage", OPTION_PARSER, "OptionParser::usage", 6),
            vec![("ORunner::renderUsage".to_string(), Some(0.85), Some("qualified-name".to_string()))]
        );
    }),
    ("scala_call_to_its_own_name_takes_the_overload_its_arguments_fit", || {
        // Fork `retargetSelfOverload` (name-matcher.ts:32391-32442, :32316): `help(name)` inside the two-parameter
        // `help` is the one-parameter `help` of the same class, declared at line 11.
        assert_eq!(target_lines("help", OPTION_PARSER, "OptionParser::help", 14), vec![11]);
    }),
];
