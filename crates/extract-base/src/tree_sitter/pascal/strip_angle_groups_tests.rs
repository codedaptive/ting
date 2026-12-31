// codechi:test zut
use super::strip_angle_groups;

// `'…'.replace(/<[^>]*>/g, '')`, worked by hand.
#[test]
fn removes_each_angle_group_as_the_global_regex_does() {
    for (written, stripped) in [
        ("TList<T>.Add", "TList.Add"),
        ("TPair<K, V>.Create", "TPair.Create"),
        ("TOuter<A>.TInner<B>.Run", "TOuter.TInner.Run"),
        // `[^>]*` takes the inner `<`: the match is `<A<B>`, leaving the last `>`.
        ("TMap<A<B>>.Get", "TMap>.Get"),
        ("TFoo.Bar", "TFoo.Bar"),
        ("", ""),
    ] {
        assert_eq!(strip_angle_groups(written), stripped, "{written}");
    }
}

#[test]
fn a_less_than_with_no_greater_than_after_it_stays() {
    assert_eq!(strip_angle_groups("A<B"), "A<B");
    assert_eq!(strip_angle_groups("A<B>C<D"), "AC<D");
}
