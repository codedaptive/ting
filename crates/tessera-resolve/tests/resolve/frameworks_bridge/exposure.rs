use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_bare_objc_method_name_is_not_bridged_to_a_swift_call", || {
        let ctx = with_nodes(
            &[("Sources/Play.m", "- (void)play { }\n")],
            vec![objc_method("play", "Sources/Play.m", 1)],
        );
        assert_eq!(bridge_answer("play", Language::Swift, "Sources/Caller.swift", &ctx), None);
    }),
    ("a_swift_call_is_not_linked_to_an_unrelated_language_function_of_the_same_name", || {
        let built = Project::new()
            .src("Sources/Caller.swift", "func caller() { play() }\n")
            .src("src/lib.rs", "pub fn play() {}\n")
            .build();
        assert!(built.targets("caller", EdgeKind::Calls).is_empty());
    }),
    ("an_objc_selector_raw_name_is_tried_before_its_derived_base_name", || {
        let ctx = with_nodes(
            &[("Sources/Player.swift", "@objc func playWithSong(_ s: String) {}\n@objc func play(song: String) {}\n")],
            vec![swift_method("playWithSong", "Sources/Player.swift", 1), swift_method("play", "Sources/Player.swift", 2)],
        );
        assert_eq!(
            bridge_answer("playWithSong:", Language::Objc, "Sources/Caller.m", &ctx),
            Some(("Sources/Player.swift:playWithSong".into(), 0.6))
        );
    }),
    ("an_objc_selector_falls_back_to_its_derived_base_name_when_the_raw_name_is_not_exposed", || {
        let ctx = with_nodes(
            &[("Sources/Player.swift", "func playWithSong(_ s: String) {}\n@objc func play(song: String) {}\n")],
            vec![swift_method("playWithSong", "Sources/Player.swift", 1), swift_method("play", "Sources/Player.swift", 2)],
        );
        assert_eq!(
            bridge_answer("playWithSong:", Language::Objc, "Sources/Caller.m", &ctx),
            Some(("Sources/Player.swift:play".into(), 0.6))
        );
    }),
    ("an_objc_attribute_three_lines_above_the_declaration_marks_it_exposed", || {
        let ctx = with_nodes(
            &[("Chart.swift", "\n\n\n\n\n@objc\n\n\nfunc animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            vec![swift_method("animate", "Chart.swift", 9)],
        );
        assert_eq!(
            bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx),
            Some(("Chart.swift:animate".into(), 0.6))
        );
    }),
    ("an_objc_attribute_four_lines_above_the_declaration_does_not_mark_it_exposed", || {
        let ctx = with_nodes(
            &[("Chart.swift", "\n\n\n\n@objc\n\n\n\nfunc animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            vec![swift_method("animate", "Chart.swift", 9)],
        );
        assert_eq!(bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx), None);
    }),
    ("an_objc_attribute_on_the_declaration_line_marks_it_exposed", || {
        let ctx = with_nodes(
            &[("Chart.swift", "\n\n\n\n\n\n\n\n@objc open func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            vec![swift_method("animate", "Chart.swift", 9)],
        );
        assert_eq!(
            bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx),
            Some(("Chart.swift:animate".into(), 0.6))
        );
    }),
    ("nonobjc_opts_out_even_beside_objc", || {
        let ctx = with_nodes(
            &[("Chart.swift", "\n\n\n\n\n\n\n\n@nonobjc @objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            vec![swift_method("animate", "Chart.swift", 9)],
        );
        assert_eq!(bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx), None);
    }),
    ("a_swift_function_without_objc_is_not_a_bridge_target", || {
        let ctx = with_nodes(
            &[("Chart.swift", "\n\n\n\n\n\n\n\nfunc animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
            vec![swift_method("animate", "Chart.swift", 9)],
        );
        assert_eq!(bridge_answer("animateWithXAxisDuration:yAxisDuration:", Language::Objc, "Caller.m", &ctx), None);
    }),
    ("an_objc_selector_with_no_swift_candidate_is_no_answer", || {
        let ctx = with_nodes(&[], vec![]);
        assert_eq!(bridge_answer("someUnknownThing:", Language::Objc, "Caller.m", &ctx), None);
    }),
    ("init_with_name_and_age_reaches_the_exposed_swift_init_and_not_an_unexposed_one", || {
        let init = hand_node(NodeKind::Method, "init", "init", "Sources/Person.swift", Language::Swift, 1);
        assert_eq!(
            answer_in(&[("Sources/Person.swift", "@objc init(name: String, age: Int) {}\n")], &[init.clone()], "initWithName:age:", Language::Objc),
            Some((init.id.clone(), 0.6))
        );
        assert_eq!(
            answer_in(&[("Sources/Person.swift", "init(name: String, age: Int) {}\n")], &[init], "initWithName:age:", Language::Objc),
            None
        );
    }),
    ("set_name_reaches_an_exposed_method_or_function_but_never_a_property", || {
        let property = hand_node(NodeKind::Property, "name", "name", "Sources/Person.swift", Language::Swift, 1);
        assert_eq!(
            answer_in(&[("Sources/Person.swift", "@objc var name: String = \"\"\n")], &[property], "setName:", Language::Objc),
            None
        );
        let function = hand_node(NodeKind::Function, "name", "name", "Sources/Person.swift", Language::Swift, 1);
        assert_eq!(
            answer_in(&[("Sources/Person.swift", "@objc func name() {}\n")], &[function.clone()], "setName:", Language::Objc),
            Some((function.id.clone(), 0.6))
        );
    }),
];
