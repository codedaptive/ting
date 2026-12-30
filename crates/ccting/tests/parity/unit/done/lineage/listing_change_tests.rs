// codechi:test zut
use crate::done::lineage::listing_change;

#[test]
fn zut_listing_change() {
    let before = "state/builder.log\t10\taa\nclone/.ccting/index.db\t20\tbb\n";
    for (case, after, want) in [
        ("same paths in another order, the log grew", "clone/.ccting/index.db\t20\tbb\nstate/builder.log\t99\tcc\n", Ok(())),
        (
            "adds two, named sorted",
            "state/builder.log\t10\taa\nclone/.ccting/index.db\t20\tbb\nstate/z.db\t1\tdd\nlevels/8-request/.ccting/a.db\t5\tee\n",
            Err("after adds levels/8-request/.ccting/a.db, state/z.db".to_owned()),
        ),
        ("removes one", "state/builder.log\t10\taa\n", Err("after removes clone/.ccting/index.db".to_owned())),
        (
            "adds one and removes one",
            "state/builder.log\t10\taa\nlevels/8-request/.ccting/a.db\t5\tee\n",
            Err("after adds levels/8-request/.ccting/a.db; removes clone/.ccting/index.db".to_owned()),
        ),
    ] {
        assert_eq!(listing_change(before, after), want, "{case}");
    }
}
