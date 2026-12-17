// codechi:test zut
use super::options_object_start;

#[test]
fn finds_the_default_exported_options_object() {
    assert_eq!(options_object_start(b"export default { a: 1 }"), Some(15));
    assert_eq!(options_object_start(b"x;\nexport default defineComponent({ setup() {} })"), Some(34));
    assert_eq!(options_object_start(b"export default Vue . extend ( {})"), Some(30));
    assert_eq!(options_object_start(b"export default Vue.component('x-btn', {})"), Some(38));
    assert_eq!(options_object_start(b"export default Vue.component(\"x\" , {})"), Some(35));
}

#[test]
fn nothing_without_one() {
    assert_eq!(options_object_start(b"const x = {}\nexport default x"), None);
    assert_eq!(options_object_start(b"export default Vue.component('x\", {})"), None);
    assert_eq!(options_object_start(b"reexport default {}"), None);
}
