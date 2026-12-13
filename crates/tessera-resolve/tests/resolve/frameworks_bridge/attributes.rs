use super::*;

pub(crate) const CASES: &[crate::Case] = &[
    ("a_custom_objc_name_does_not_retarget_an_unrelated_swift_method", || {
        // `custom` is a Swift function six lines down; the `@objc(custom:)` on line 1 is outside its three-line window.
        let play = swift_method("play", "Sources/Custom.swift", 1);
        let custom = hand_node(NodeKind::Function, "custom", "custom", "Sources/Custom.swift", Language::Swift, 6);
        assert_eq!(
            answer_in(
                &[("Sources/Custom.swift", "@objc(custom:) func play(_ x: String) {}\n\n\n\n\nfunc custom(_ x: String) {}\n")],
                &[play, custom],
                "custom:",
                Language::Objc
            ),
            None
        );
    }),
    ("a_custom_objc_name_exposes_a_swift_method_of_the_same_base_name", || {
        let play = swift_method("play", "Sources/Play.swift", 1);
        assert_eq!(
            answer_in(&[("Sources/Play.swift", "@objc(play:) func play(_ s: String) {}\n")], &[play.clone()], "play:", Language::Objc),
            Some((play.id.clone(), 0.6))
        );
    }),
    ("an_unexposed_raw_name_falls_back_to_a_custom_named_base", || {
        let raw = swift_method("playWithSong", "Sources/Player.swift", 1);
        let base = swift_method("play", "Sources/Player.swift", 2);
        assert_eq!(
            answer_in(
                &[("Sources/Player.swift", "func playWithSong(_ s: String) {}\n@objc(play:) func play(_ s: String) {}\n")],
                &[raw, base.clone()],
                "playWithSong:",
                Language::Objc
            ),
            Some((base.id.clone(), 0.6))
        );
    }),
    ("objc_members_and_objc_prefixed_words_are_not_the_objc_attribute", || {
        let in_class = swift_method("animate", "Sources/Chart.swift", 2);
        assert_eq!(
            answer_in(
                &[("Sources/Chart.swift", "@objcMembers class Chart {\n    func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n}\n")],
                &[in_class],
                ANIMATE_SELECTOR,
                Language::Objc
            ),
            None
        );
        let prefixed = swift_method("animate", "Sources/Chart.swift", 1);
        assert_eq!(
            answer_in(
                &[("Sources/Chart.swift", "@objcFoo func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
                &[prefixed],
                ANIMATE_SELECTOR,
                Language::Objc
            ),
            None
        );
    }),
    ("a_nonobjc_above_the_declaration_vetoes_its_objc_and_a_longer_word_is_no_veto", || {
        let animate = swift_method("animate", "Chart.swift", 2);
        assert_eq!(
            answer_in(
                &[("Chart.swift", "@nonobjc\n@objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
                &[animate.clone()],
                ANIMATE_SELECTOR,
                Language::Objc
            ),
            None
        );
        assert_eq!(
            answer_in(
                &[("Chart.swift", "@nonobjcFoo\n@objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
                &[animate.clone()],
                ANIMATE_SELECTOR,
                Language::Objc
            ),
            Some((animate.id.clone(), 0.6))
        );
    }),
    ("a_declaration_whose_source_is_not_read_has_no_exposure", || {
        // The first index models an unread file: it holds the node but not `Chart.swift`'s text.
        let animate = swift_method("animate", "Chart.swift", 1);
        assert_eq!(answer_in(&[], &[animate.clone()], ANIMATE_SELECTOR, Language::Objc), None);
        assert_eq!(
            answer_in(
                &[("Chart.swift", "@objc func animate(xAxisDuration: Double, yAxisDuration: Double) {}\n")],
                &[animate.clone()],
                ANIMATE_SELECTOR,
                Language::Objc
            ),
            Some((animate.id.clone(), 0.6))
        );
    }),
];
