// codechi:test rit
//! `resolve_function_value`: a `function_ref` keeps the import answer when it targets a function or method (a class
//! too in Python) and the caller does not shadow it, else takes the function-ref matcher's (only a target declared
//! inside the calling function when the import is shadowed); a `this.<member>` name takes `this_member_fn_ref`'s
//! answer and never reaches either.

use super::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::driver::ImportStrategy;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// An import strategy that answers node `imp` at 0.95 and admits every reference.
struct ToImp;

impl ImportStrategy for ToImp {
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        _: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, "imp", 0.95, ResolvedBy::Import))
    }

    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        true
    }
}

/// Resolves a `function_ref` to `handler` in `file` against `nodes`: an imported node `imp` of `imported_kind` in
/// `imported_file`, and a same-file function `local` the function-ref matcher would take.
fn pick(
    language: Language,
    file: &str,
    imported_kind: NodeKind,
    imported_file: &str,
) -> Option<(String, ResolvedBy)> {
    let nodes: Vec<Node> = vec![
        node("imp", imported_kind, "handler", "x::handler", imported_file, language, 1),
        node("local", NodeKind::Function, "handler", "a::handler", file, language, 1),
    ];
    let ctx = context_of(nodes);
    let r = uref("caller", "handler", ReferenceKind::FunctionRef, file, language, 5);
    ReferenceResolver::new(&ctx)
        .with_imports(&ToImp)
        .resolve_function_value(&r)
        .map(|m| (m.target_node_id, m.resolved_by))
}

#[test]
fn zut_an_imported_function_is_kept() {
    assert_eq!(
        pick(Language::Typescript, "a/main.ts", NodeKind::Function, "x/i.ts"),
        Some(("imp".into(), ResolvedBy::Import))
    );
}

#[test]
fn zut_an_imported_class_is_kept_in_python() {
    assert_eq!(
        pick(Language::Python, "a/main.py", NodeKind::Class, "x/i.py"),
        Some(("imp".into(), ResolvedBy::Import))
    );
}

#[test]
fn zut_an_imported_class_in_typescript_falls_to_the_function_ref_matcher() {
    assert_eq!(
        pick(Language::Typescript, "a/main.ts", NodeKind::Class, "x/i.ts"),
        Some(("local".into(), ResolvedBy::FunctionRef))
    );
}

#[test]
fn zut_a_this_member_takes_the_this_member_answer() {
    let file = "src/panel.ts";
    let ctx = context_of(vec![
        node("render", NodeKind::Method, "render", "Panel::render", file, Language::Typescript, 8),
        node("click", NodeKind::Method, "onClick", "Panel::onClick", file, Language::Typescript, 4),
    ]);
    let rows = [
        ("this.onClick", Some(("click".to_string(), ResolvedBy::FunctionRef))),
        ("this.missing", None),
    ];
    for (name, want) in rows {
        let r = uref("render", name, ReferenceKind::FunctionRef, file, Language::Typescript, 10);
        let got = ReferenceResolver::new(&ctx)
            .resolve_function_value(&r)
            .map(|m| (m.target_node_id, m.resolved_by));
        assert_eq!(got, want, "{name}");
    }
}

/// `import { format } from "./json"` (node `imp`) is shadowed inside `alerts` (from line 3): a nested function `format`
/// (node `nested`, line 4) takes the `.map(format)` reference; a parameter `format` gives no answer, also when a
/// function `format` (node `outer`, line 6) is declared in the same file outside `alerts`.
#[test]
fn zut_an_import_the_caller_shadows_is_not_taken() {
    let file = "src/main.ts";
    let head = "import { format } from \"./json\";\n\nfunction alerts";
    let rows = [
        (
            "(rows: Row[]): string {\n  function format(row: Row): string { return `LOW ${row.sku}`; }\n  \
             return lowStock(rows, 5).map(format).join(\"\\n\");\n}\n",
            Some(("nested", "alerts::format", 4)),
            5,
            31,
            Some(("nested".to_string(), ResolvedBy::FunctionRef)),
        ),
        ("(format) {\n  return xs.map(format);\n}\n", None, 4, 16, None),
        (
            "(format) {\n  return xs.map(format);\n}\nfunction format(row) { return row; }\n",
            Some(("outer", "format", 6)),
            4,
            16,
            None,
        ),
    ];
    for (body, local, line, column, want) in rows {
        let mut ctx = MemoryContext::default();
        ctx.add_file(file, &format!("{head}{body}"));
        let mut alerts = node("alerts", NodeKind::Function, "alerts", "alerts", file, Language::Typescript, 3);
        alerts.end_line = line + 1;
        ctx.add_node(alerts);
        ctx.add_node(node("imp", NodeKind::Function, "format", "format", "src/json.ts", Language::Typescript, 1));
        if let Some((id, qualified, start)) = local {
            let mut declared = node(id, NodeKind::Function, "format", qualified, file, Language::Typescript, start);
            declared.end_line = start;
            ctx.add_node(declared);
        }
        let mut r = uref("alerts", "format", ReferenceKind::FunctionRef, file, Language::Typescript, line);
        r.column = column;
        let got = ReferenceResolver::new(&ctx)
            .with_imports(&ToImp)
            .resolve_function_value(&r)
            .map(|m| (m.target_node_id, m.resolved_by));
        assert_eq!(got, want, "{body:?}");
    }
}

mod integration {
    use super::ReferenceResolver;
    use ::resolve_base::context::MemoryContext;
    use ::resolve_base::types::ResolvedBy;
    use ::shared::{Language, NodeKind, ReferenceKind};

    const FILE: &str = "src/views/ItemView.vue";
    const SOURCE: &str = r#"<template>
  <div class="item-view" v-if="item">
    <template v-if="item">
      <div class="item-view-header">
        <a :href="item.url" target="_blank">
          <h1>{{ item.title }}</h1>
        </a>
        <span v-if="item.url" class="host">
          ({{ item.url | host }})
        </span>
        <p class="meta">
          {{ item.score }} points
          | by <router-link :to="'/user/' + item.by">{{ item.by }}</router-link>
          {{ item.time | timeAgo }} ago
        </p>
      </div>
      <div class="item-view-comments">
        <p class="item-view-comments-header">
          {{ item.kids ? item.descendants + ' comments' : 'No comments yet.' }}
          <spinner :show="loading"></spinner>
        </p>
        <ul v-if="!loading" class="comment-children">
          <comment v-for="id in item.kids" :key="id" :id="id"></comment>
        </ul>
      </div>
    </template>
  </div>
</template>

<script>
import Spinner from '../components/Spinner.vue'
import Comment from '../components/Comment.vue'

export default {
  name: 'item-view',
  components: { Spinner, Comment },

  data: () => ({
    loading: true
  }),

  computed: {
    item () {
      return this.$store.state.items[this.$route.params.id]
    }
  },

  // We only fetch the item itself before entering the view, because
  // it might take a long time to load threads with hundreds of comments
  // due to how the HN Firebase API works.
  asyncData ({ store, route: { params: { id }}}) {
    return store.dispatch('FETCH_ITEMS', { ids: [id] })
  },

  title () {
    return this.item.title
  },

  // Fetch comments when mounted on the client
  beforeMount () {
    this.fetchComments()
  },

  // refetch comments if item changed
  watch: {
    item: 'fetchComments'
  },

  methods: {
    fetchComments () {
      if (!this.item || !this.item.kids) {
        return
      }

      this.loading = true
      fetchComments(this.$store, this.item).then(() => {
        this.loading = false
      })
    }
  }
}

// recursively fetch all descendent comments
function fetchComments (store, item) {
  if (item && item.kids) {
    return store.dispatch('FETCH_ITEMS', {
      ids: item.kids
    }).then(() => Promise.all(item.kids.map(id => {
      return fetchComments(store, store.state.items[id])
    })))
  }
}
</script>
"#;

    #[test]
    #[ignore = "wider than a unit test: runs the extract crate"]
    fn zit_vue_this_item_function_ref_resolves_computed_member() {
        let found = ::extract::extract_markup_file(FILE, SOURCE, Language::Vue).unwrap();
        let refs: Vec<_> = found.unresolved_references.iter()
            .filter(|r| r.reference_name == "this.item")
            .collect();
        let matching: Vec<_> = refs.iter()
            .filter(|r| r.reference_kind == ReferenceKind::FunctionRef && r.line == 76)
            .collect();
        assert_eq!(matching.len(), 1, "this.item references: {refs:?}; nodes: {:?}", found.nodes);
        let reference = matching[0];
        let caller = found.nodes.iter().find(|n| n.id == reference.from_node_id).unwrap();
        assert_eq!(caller.kind, NodeKind::Method, "reference: {reference:?}; caller: {caller:?}");
        assert!(caller.qualified_name.ends_with("::fetchComments"), "reference: {reference:?}; caller: {caller:?}");

        let mut ctx = MemoryContext::default();
        ctx.add_file(FILE, SOURCE);
        for node in &found.nodes {
            ctx.add_node(node.clone());
        }
        let done = ReferenceResolver::new(&ctx).resolve_all(&found.unresolved_references);
        let resolved: Vec<_> = done.resolved.iter()
            .filter(|r| r.original.from_node_id == reference.from_node_id
                && r.original.reference_name == "this.item"
                && r.original.reference_kind == ReferenceKind::FunctionRef
                && r.original.line == 76)
            .collect();
        assert_eq!(resolved.len(), 1, "reference: {reference:?}; caller: {caller:?}; resolved: {resolved:?}");
        let target = found.nodes.iter().find(|n| n.id == resolved[0].target_node_id).unwrap();
        assert_eq!((target.kind, target.name.as_str(), target.start_line), (NodeKind::Method, "item", 43));
        assert_eq!(resolved[0].confidence, 0.95);
        assert_eq!(resolved[0].resolved_by, ResolvedBy::FunctionRef);
    }
}
