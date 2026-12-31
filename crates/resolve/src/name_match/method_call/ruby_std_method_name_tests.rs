// codechi:test zut
//! Ruby's core predicate and bang method names.

use super::ruby_std_method_name::ruby_std_method_name;

#[test]
fn zut_ruby_std_method_name() {
    // name-matcher.ts:6840-6853 RUBY_STD_METHODS, every name; then a project predicate and bang method, the names
    // without their `?` or `!`, and a name of another case are out.
    let listed = "nil? is_a? kind_of? instance_of? respond_to? frozen? equal? eql? instance_variable_defined? \
        between? zero? positive? negative? nonzero? even? odd? finite? infinite? nan? integer? \
        empty? any? all? none? one? include? member? key? has_key? value? has_value? cover? \
        disjoint? intersect? subset? superset? proper_subset? proper_superset? \
        start_with? end_with? match? ascii_only? valid_encoding? casecmp? \
        eof? closed? tty? exist? file? directory? absolute? relative? alive? lambda? \
        blank? present? \
        merge! map! collect! select! filter! reject! compact! flatten! uniq! sort! sort_by! \
        reverse! rotate! shuffle! slice! transform_keys! transform_values! gsub! sub! strip! \
        lstrip! rstrip! chomp! chop! squeeze! upcase! downcase! capitalize! swapcase! tr! \
        delete! next! succ! encode! scrub! delete_prefix! delete_suffix!";
    let names: Vec<&str> = listed.split_whitespace().collect();
    assert_eq!(names.len(), 93);
    for name in names {
        assert!(ruby_std_method_name(name), "{name}");
    }
    for name in ["dumped?", "flush!", "key", "merge", "empty", "Nil?", "raw_body", "start"] {
        assert!(!ruby_std_method_name(name), "{name}");
    }
}
