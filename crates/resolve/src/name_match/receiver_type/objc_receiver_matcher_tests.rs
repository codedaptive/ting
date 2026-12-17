// codechi:test zut
//! An Objective-C receiver's type read off its declaring line (fork name-matcher.ts:22819-22826).

use super::objc_receiver_matcher::objc_receiver_matcher;

fn read(receiver: &str, line: &str) -> Vec<String> {
    objc_receiver_matcher(receiver).expect("pattern")(line)
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_declared_local_with_qualifiers_and_type_arguments() {
        assert_eq!(read("rs", "    FMResultSet *rs = [self query];"), ["FMResultSet"]);
        assert_eq!(read("name", "NSString * _Nullable name;"), ["NSString"]);
        assert_eq!(read("items", "NSArray<NSString *> *items;"), ["NSArray"]);
        assert_eq!(read("names", "OFArray OF_GENERIC(OFString *) *names;"), ["OFArray"]);
        assert_eq!(read("v", "__weak UIView * __strong v = nil;"), ["UIView"]);
    }

    #[test]
    fn zit_a_function_declaration_is_passed_over_for_a_later_declaration() {
        assert!(read("rs", "Foo *rs(void);").is_empty());
        assert!(read("rs", "Foo *rs (int x);").is_empty());
        assert_eq!(read("rs", "Foo *rs(void); Bar *rs;"), ["Bar"]);
    }

    #[test]
    fn zit_a_method_or_block_parameter() {
        assert_eq!(read("rs", "- (void)read:(nullable FMResultSet *)rs {"), ["FMResultSet"]);
        assert_eq!(read("arcs", "- (id)initWithArcs: (OFArray OF_GENERIC(OFNumber *) *)arcs"), ["OFArray"]);
        // A block parameter is the declaration pattern's: the parameter pattern wants the name after the `)`.
        assert_eq!(read("rs", "^(FMResultSet *rs) {"), ["FMResultSet"]);
    }

    #[test]
    fn zit_pin_regex_once_objc_declaration_ascii_boundary_and_escaped_name() {
        assert_eq!(read("rs", "Wrong *rsX; Right *rsé;"), ["Right"]);
        assert_eq!(read("r$x", "Wrong *rAx; Right *r$x;"), ["Right"]);
    }

    #[test]
    fn zit_pin_regex_once_objc_parameter_names_do_not_share_patterns() {
        assert_eq!(read("left", "(Wrong *)leftX (First *)left"), ["First"]);
        assert_eq!(read("right", "(Wrong *)rightX (Second *)right"), ["Second"]);
    }

    #[test]
    fn zit_no_type_for_id_a_longer_name_or_a_lowercase_type() {
        assert!(read("arcs", "- (void)read:(id)arcs {").is_empty());
        assert!(read("r", "Foo *rs;").is_empty());
        assert!(read("rs", "int *rs;").is_empty());
    }
}
