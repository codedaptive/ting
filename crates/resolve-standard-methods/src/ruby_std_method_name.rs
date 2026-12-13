//! `ruby_std_method_name`: is a name one of Ruby's core predicate or bang method names?

/// The fork's `RUBY_STD_METHODS` (name-matcher.ts:6840-6853): the predicates and bang methods Ruby's core classes
/// answer on nearly every value (`nil?`, `key?`, `empty?`, `merge!`, `gsub!`). On an untyped receiver such a call is
/// the core class's, so a by-name guess needs the receiver to name the method's owner. Matched as written.
pub(crate) fn ruby_std_method_name(name: &str) -> bool {
    matches!(
        name,
        "nil?" | "is_a?" | "kind_of?" | "instance_of?" | "respond_to?" | "frozen?" | "equal?" | "eql?"
            | "instance_variable_defined?" | "between?" | "zero?" | "positive?" | "negative?" | "nonzero?" | "even?"
            | "odd?" | "finite?" | "infinite?" | "nan?" | "integer?" | "empty?" | "any?" | "all?" | "none?" | "one?"
            | "include?" | "member?" | "key?" | "has_key?" | "value?" | "has_value?" | "cover?" | "disjoint?"
            | "intersect?" | "subset?" | "superset?" | "proper_subset?" | "proper_superset?" | "start_with?"
            | "end_with?" | "match?" | "ascii_only?" | "valid_encoding?" | "casecmp?" | "eof?" | "closed?" | "tty?"
            | "exist?" | "file?" | "directory?" | "absolute?" | "relative?" | "alive?" | "lambda?" | "blank?"
            | "present?" | "merge!" | "map!" | "collect!" | "select!" | "filter!" | "reject!" | "compact!"
            | "flatten!" | "uniq!" | "sort!" | "sort_by!" | "reverse!" | "rotate!" | "shuffle!" | "slice!"
            | "transform_keys!" | "transform_values!" | "gsub!" | "sub!" | "strip!" | "lstrip!" | "rstrip!"
            | "chomp!" | "chop!" | "squeeze!" | "upcase!" | "downcase!" | "capitalize!" | "swapcase!" | "tr!"
            | "delete!" | "next!" | "succ!" | "encode!" | "scrub!" | "delete_prefix!" | "delete_suffix!"
    )
}
