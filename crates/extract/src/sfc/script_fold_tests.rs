// codechi:test zut
use super::ScriptFold;
use ::shared::Language;

#[test]
fn compares_by_every_field() {
    let fold = ScriptFold {
        file_path: "a.vue".into(),
        component_id: "component:1".into(),
        line_offset: 4,
        language: Language::Vue,
        per_instance: true,
    };
    assert_eq!(fold.clone(), fold);
    assert_ne!(ScriptFold { per_instance: false, ..fold.clone() }, fold);
}
