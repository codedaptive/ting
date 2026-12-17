// codechi:test zut
use super::path_mods::path_mods;

#[test]
fn a_path_attribute_or_a_cfg_attr_path_marks_its_module() {
    let text = "#[path = \"native.rs\"]\nmod imp;\n#[cfg_attr(docsrs, path = \"x.rs\")]\n#[doc(hidden)]\npub(crate) mod de;\n#[cfg(test)]\nmod tests;\n";
    let got: Vec<String> = path_mods(text).into_iter().collect();
    assert_eq!(got, ["de", "imp"]);
}
