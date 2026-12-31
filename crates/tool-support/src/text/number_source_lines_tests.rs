// codechi:test zut
use super::*;
#[test] fn exact_line_bytes_survive_the_common_numbering_path() {
    assert_eq!(number_source_lines("  a\t😀\r\n",10),"10\t  a\t😀\r\n11\t");
}
#[test] fn an_empty_slice_is_one_numbered_empty_line() {
    assert_eq!(number_source_lines("",1),"1\t");
}
#[test] fn every_split_line_counts_up_from_the_first_number() {
    assert_eq!(number_source_lines("a\nb\nc",5),"5\ta\n6\tb\n7\tc");
}
