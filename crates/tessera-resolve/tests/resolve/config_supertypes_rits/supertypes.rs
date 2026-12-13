//! Real cold-index outcomes joining extraction, prerequisite resolution, call resolution and Store.
//! Exact fixture text, call sites and answers were captured independently from fork 4fdda779 before these tests.

use super::{call, fixture::Indexed, relationship, symbol};
use ::shared_model::{EdgeKind, NodeKind};

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_js_inherited_this_call_uses_the_persisted_extends_target_over_a_nearer_namesake", || {
        let file = "src/inherited.js";
        let index = Indexed::new("js-inherited-this-13921", &[(file,
            "class Lr { add(o) {} }\nclass Jn { add(o) {} }\nclass $s extends Lr { constructor() { super(); this.add(x); } }\n")]);
        let base = symbol(&index, file, "Lr::add");
        let decoy = symbol(&index, file, "Jn::add");
        assert_ne!(base.id, decoy.id);
        assert!(decoy.start_line > base.start_line);
        relationship(&index, (file, "$s"), (file, "Lr"), EdgeKind::Extends);
        call(
            &index,
            (file, "$s::constructor"),
            (file, "Lr::add"),
            (3, 47),
            0.9,
            "exact-match",
        );
    }),
    ("rit_js_own_this_member_beats_a_competing_extracted_member", || {
        let file = "src/own.js";
        let index = Indexed::new(
            "js-own-this-13921",
            &[(
                file,
                "class Jn { set() {} }\nclass sr { set() {} makeTranslation() { this.set(1); } }\n",
            )],
        );
        assert_ne!(
            symbol(&index, file, "sr::set").id,
            symbol(&index, file, "Jn::set").id
        );
        call(
            &index,
            (file, "sr::makeTranslation"),
            (file, "sr::set"),
            (2, 40),
            0.9,
            "exact-match",
        );
    }),
    ("rit_js_instance_parameter_reaches_the_declared_base_copy_through_the_real_reader", || {
        let file = "src/reader.js";
        let index = Indexed::new("js-reader-base-13921", &[(file,
            "class Lr { copy(x) {} }\nclass Jn { copy(x) {} }\nclass Fc extends Lr {}\nfunction run(fc, x) { fc.copy(x); }\nrun(new Fc(), {});\n")]);
        assert_ne!(
            symbol(&index, file, "Lr::copy").id,
            symbol(&index, file, "Jn::copy").id
        );
        relationship(&index, (file, "Fc"), (file, "Lr"), EdgeKind::Extends);
        call(
            &index,
            (file, "run"),
            (file, "Lr::copy"),
            (4, 22),
            0.8,
            "instance-method",
        );
    }),
    ("rit_ts_generic_class_head_preserves_its_base_and_inherited_call_target", || {
        let file = "src/editor.ts";
        let index = Indexed::new("ts-generic-base-13921", &[(file,
            "class Composite<T> { layout() {} }\nclass Other { layout() {} }\nclass EditorPane<M extends object = object> extends Composite<M> { f() { this.layout(); } }\n")]);
        assert_ne!(
            symbol(&index, file, "Composite::layout").id,
            symbol(&index, file, "Other::layout").id
        );
        relationship(
            &index,
            (file, "EditorPane"),
            (file, "Composite"),
            EdgeKind::Extends,
        );
        call(
            &index,
            (file, "EditorPane::f"),
            (file, "Composite::layout"),
            (3, 73),
            0.9,
            "exact-match",
        );
    }),
    ("rit_python_imported_base_self_call_beats_another_files_save", || {
        let index = Indexed::new("python-base-self-13921", &[
            ("base.py", "class Base:\n    def save(self):\n        pass\n"),
            ("child.py", "from base import Base\n\nclass Child(Base):\n    def run(self):\n        self.save()\n"),
            ("a_decoy.py", "class Noise:\n    def save(self):\n        pass\n"),
        ]);
        assert_ne!(
            symbol(&index, "base.py", "Base::save").id,
            symbol(&index, "a_decoy.py", "Noise::save").id
        );
        relationship(
            &index,
            ("child.py", "Child"),
            ("base.py", "Base"),
            EdgeKind::Extends,
        );
        call(
            &index,
            ("child.py", "Child::run"),
            ("base.py", "Base::save"),
            (5, 8),
            0.9,
            "exact-match",
        );
    }),
    ("rit_java_this_call_prefers_a_concrete_ancestor_over_an_interface_declaration", || {
        let base = "src/main/java/demo/Base.java";
        let mid = "src/main/java/demo/Mid.java";
        let interface = "src/main/java/demo/I.java";
        let child = "src/main/java/demo/Child.java";
        let index = Indexed::new("java-concrete-base-13921", &[
            (base, "package demo;\npublic class Base { public void save() {} }\n"),
            (mid, "package demo;\npublic class Mid extends Base {}\n"),
            (interface, "package demo;\npublic interface I { void save(); }\n"),
            (child, "package demo;\npublic class Child extends Mid implements I { public void run() { this.save(); } }\n"),
        ]);
        assert_eq!(
            symbol(&index, interface, "demo::I").kind,
            NodeKind::Interface
        );
        assert_ne!(
            symbol(&index, interface, "demo::I::save").id,
            symbol(&index, base, "demo::Base::save").id
        );
        relationship(
            &index,
            (child, "demo::Child"),
            (mid, "demo::Mid"),
            EdgeKind::Extends,
        );
        relationship(
            &index,
            (mid, "demo::Mid"),
            (base, "demo::Base"),
            EdgeKind::Extends,
        );
        relationship(
            &index,
            (child, "demo::Child"),
            (interface, "demo::I"),
            EdgeKind::Implements,
        );
        // The oracle's I::save is implicitly abstract by interface membership, not by its stored abstract flag.
        call(
            &index,
            (child, "demo::Child::run"),
            (base, "demo::Base::save"),
            (2, 66),
            0.9,
            "exact-match",
        );
    }),
];
