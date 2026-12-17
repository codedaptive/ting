// codechi:test zit
use super::{Colors, ANSI_COLORS, PLAIN_COLORS};

#[test]
fn colors_support_debug_clone_copy_and_value_equality() {
    fn requires_traits<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}
    requires_traits::<Colors>();
    let copied = ANSI_COLORS;
    assert_eq!(copied, ANSI_COLORS);
    assert_ne!(copied, PLAIN_COLORS);
    assert!(format!("{copied:?}").contains("green"));
}
