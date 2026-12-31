// codechi:test rit
use super::{scan_markup, VueTemplateCall};
use ::source_files::js::js_view;

fn names(markup: &str) -> Vec<String> {
    let units: Vec<u16> = markup.encode_utf16().collect();
    let view = js_view(&units);
    let mut out: Vec<VueTemplateCall> = Vec::new();
    scan_markup(&units, &view, 0..units.len(), &mut out);
    out.into_iter().map(|c| c.name).collect()
}

#[test]
fn aliases_are_local_to_their_subtree_only() {
    let markup = "<li v-for=\"x in list(x)\">{{ x() }}</li>{{ x() }}";
    assert_eq!(names(markup), ["list", "x"], "the alias is in scope for the source and the subtree only");
}

#[test]
fn a_closing_tag_closes_the_nearest_open_element_of_its_name_in_any_case() {
    let markup = "<Row #default=\"{ r }\"><p>{{ r() }}</ROW>{{ r() }}";
    assert_eq!(names(markup), ["r"]);
}

#[test]
fn void_and_self_closed_elements_open_no_scope() {
    assert_eq!(names("<input v-for=\"i in is\" :a=\"i()\">{{ i() }}"), ["i"]);
    assert_eq!(names("<C v-for=\"i in is\" />{{ i() }}"), ["i"]);
}

#[test]
fn a_lone_lt_and_v_pre_subtrees() {
    assert_eq!(names("a < b {{ f() }}"), ["f"]);
    assert_eq!(names("<div v-pre :x=\"a()\">{{ b() }}<p :y=\"c()\"></p></div>{{ d() }}"), ["d"]);
}
