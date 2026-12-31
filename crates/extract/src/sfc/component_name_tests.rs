// codechi:test zut
use super::component_name;

#[test]
fn strips_the_extension_from_the_last_segment() {
    assert_eq!(component_name("src/components/Button.vue", &["vue"], false), "Button");
    assert_eq!(component_name("src\\routes\\+page.svelte", &["svelte"], false), "+page");
    assert_eq!(component_name("Pages/List.RAZOR", &["razor", "cshtml"], true), "List");
    assert_eq!(component_name("Views/Login.cshtml", &["razor", "cshtml"], true), "Login");
}

#[test]
fn keeps_a_name_without_the_extension_and_an_exact_case_mismatch() {
    assert_eq!(component_name("Card.VUE", &["vue"], false), "Card.VUE");
    assert_eq!(component_name("vue", &["vue"], false), "vue");
    assert_eq!(component_name(".vue", &["vue"], false), "");
    assert_eq!(component_name("dir/", &["vue"], false), "dir/");
}
