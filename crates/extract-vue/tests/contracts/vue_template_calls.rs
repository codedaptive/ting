//! The fork's `vue-template-calls.test.ts` "vueTemplateCalls".

use extract_vue::extract_vue;
use shared_model::{EdgeKind, ReferenceKind, UnresolvedReference};

fn calls(source: &str) -> Vec<UnresolvedReference> {
    let result = extract_vue("Page.vue", source);
    let component = &result.nodes[1].id;
    result.unresolved_references.into_iter().filter(|r| {
        &r.from_node_id == component && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
    }).collect()
}

fn names(source: &str) -> Vec<String> {
    calls(source).into_iter().map(|r| r.reference_name).collect()
}

fn assert_offsets(source: &str) {
    for call in calls(source) {
        let line = source.lines().nth(call.line as usize - 1).unwrap();
        let tail: Vec<_> = line.encode_utf16().skip(call.column as usize).take(call.reference_name.len()).collect();
        assert_eq!(String::from_utf16_lossy(&tail), call.reference_name);
    }
}

#[test]
fn finds_calls_in_interpolations_bindings_directives_and_handlers_at_their_offsets() {
    let source = "<template>\n  <NuxtLink :to=\"useBar(link.location)\" v-if=\"canShow(link)\">{{ useBar(link) }}</NuxtLink>\n  <li v-for=\"row in rowsFor(user)\" v-show=\"visible()\" v-my-dir=\"setup(1)\">{{ label(row) }}</li>\n  <button @click=\"save(item)\" v-on:keyup.enter=\"submit()\" @input=\"onInput\">go</button>\n  <Comp :style=\"{ color: tint() }\" :title=\"`#${index(n)}`\" @change=\"(v) => update(v)\" />\n</template>\n";
    let want = ["useBar", "canShow", "useBar", "rowsFor", "visible", "setup", "label", "save", "submit", "tint", "index", "update"];
    assert_eq!(names(source), want);
    assert_offsets(source);
}

#[test]
fn names_a_member_call_by_its_path() {
    let source = "<template>\n  <p @click=\"store.fetchUsers()\" :a=\"user?.profile?.load()\" :b=\"fn?.(1)\">{{ props.format(v) }}</p>\n  <p :c=\"list[0].go()\" :d=\"make().then(x => x.done())\">{{ (a as B).run() }}</p>\n</template>";
    assert_eq!(names(source), ["store.fetchUsers", "user.profile.load", "fn", "props.format", "make"]);
}

#[test]
fn skips_names_the_template_binds() {
    let source = "<template>\n  <ul>\n    <li v-for=\"(item, i) in items\" :key=\"item.id\" @click=\"item.select(i)\">\n      {{ item.label() }} {{ format(item) }}\n      <Row #default=\"{ row, toggle }\">{{ toggle(row) }} {{ rowLabel(row) }}</Row>\n    </li>\n  </ul>\n  <Comp :cb=\"function (x) { return x.go() }\" :keys=\"(k) => k.trim()\" @done=\"cb => cb()\" />\n  <p>{{ toggle() }} {{ item() }}</p>\n</template>";
    assert_eq!(names(source), ["format", "rowLabel", "toggle", "item"]);
}

#[test]
fn skips_what_is_never_project_code() {
    let source = "<template>\n  <p :title=\"$t('x')\" :class=\"'a(b)'\">{{ Math.max(a(), 1) }} {{ JSON.stringify(c) }} {{ $route.query.x }}</p>\n  <p v-if=\"typeof x === 'function' && /f(o)/.test(s)\">{{ new Date(stamp()).getTime() }} {{ \"no()\" }}</p>\n  <Chart :options=\"{ formatter(v) { return fmt(v) } }\" @click=\"$emit('close')\" />\n</template>";
    assert_eq!(names(source), ["a", "stamp", "fmt"]);
}

#[test]
fn reads_a_crlf_file_the_same_way() {
    let lf = "<template>\n  <p\n    :title=\"label(\n      item)\"\n  >{{ useBar(x) }}</p>\n</template>\n";
    let crlf = lf.replace('\n', "\r\n");
    assert_eq!(names(&crlf), ["label", "useBar"]);
    assert_offsets(&crlf);
}

#[test]
fn setup_and_compiled_template_calls_have_distinct_source_lines() {
    let source = "<template>\n  <!-- {{ commented() }} -->\n  <div v-pre>{{ raw() }} <span :x=\"raw()\"></span></div>\n  <template v-if=\"cond()\"><span>{{ inner() }}</span></template>\n  <p data-x=\"plain(1)\">{{ after() }}</p>\n</template>\n<script setup>\nconst x = scriptCall()\n</script>\n<i18n>{ \"en\": { \"a\": \"{{ notTemplate() }}\" } }</i18n>";
    let refs = calls(source);
    let positions: Vec<_> = refs.iter().map(|r| (r.reference_name.as_str(), r.line)).collect();
    assert_eq!(positions, [("scriptCall", 8), ("cond", 4), ("inner", 4), ("after", 5)]);
}

#[test]
fn unsupported_template_languages_are_ignored_and_setup_can_stand_alone() {
    assert!(names("<template lang=\"pug\">\ndiv {{ pug() }}\n</template>").is_empty());
    assert_eq!(names("<script setup>\nconst a = b()\n</script>"), ["b"]);
}

#[test]
fn offsets_are_utf16_units() {
    let source = "<template><p title=\"é😀\">{{ go() }}</p></template>";
    let calls = calls(source);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].column, 28);
}

#[test]
fn finds_a_call_in_a_self_closing_script_s_attribute_in_the_template() {
    let source = "<template><div><script :src=\"assetUrl('/a.js')\" /></div></template>\n<script setup>\nconst a = 1\n</script>";
    assert_eq!(names(source), ["assetUrl"]);
    assert_offsets(source);
}

#[test]
fn an_unclosed_root_keeps_complete_expressions_and_skips_unfinished_literals() {
    assert_eq!(names("</template><template/><template>{{ live() }}"), ["live"]);
    assert_eq!(names("<template><p :title=\"`unfinished fake()\">{{ live() }}</p>"), ["live"]);
}
