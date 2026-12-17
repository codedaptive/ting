// codechi:test rit
//! Fork kotlin.ts:353-435 at 4fdda779, the `fun interface` recovery. A comment before `fun` on the declaration's
//! line keeps the pre-parse from blanking it (it touches only a line-start declaration), so the misparse reaches
//! the hook. They run the whole walker, so they are integration tests.

use super::KotlinExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::NodeKind;

mod integration {
    use super::*;

    #[test]
    fn zit_pattern_one_makes_the_interface_and_walks_its_lambda_body_inside_it() {
        let source = "/* c */ fun interface Reply {\n    fun reply(x: Int): Int\n}\n";
        let result = extract_tree_sitter("Reply.kt", source, &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.name == "Reply"));
        let reply: Vec<&str> = result.nodes.iter().filter(|n| n.name == "reply").map(|n| n.qualified_name.as_str()).collect();
        assert_eq!(reply, ["Reply::reply"]);
    }

    #[test]
    fn zit_pattern_two_makes_only_the_interface() {
        let source = "class A {\n  /* c */ fun interface F {\n    fun x()\n  }\n}\n";
        let result = extract_tree_sitter("A.kt", source, &KotlinExtractor);
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Interface && n.qualified_name == "A::F"));
        assert!(!result.nodes.iter().any(|n| n.name == "x"));
    }

    #[test]
    fn zit_a_plain_function_is_not_taken_for_one() {
        let result = extract_tree_sitter("f.kt", "fun interfaceLike(): Int = 1\n", &KotlinExtractor);
        assert!(!result.nodes.iter().any(|n| n.kind == NodeKind::Interface));
        assert!(result.nodes.iter().any(|n| n.kind == NodeKind::Function && n.name == "interfaceLike"));
    }
}
