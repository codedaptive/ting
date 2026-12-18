// codechi:test rit
mod integration {
    use super::super::chunk_runner::ChunkRunner;
    use super::super::pool_test_support::reference;
    use super::super::store_chunk_runner::StoreChunkRunner;
    use crate::driver::ReferenceResolver;
    use ::resolve_base::store_context::StoreContext;
    use ::resolve_base::test_support::TempStore;
    use ::store::StoreError;

    #[test]
    #[ignore = "wider than a unit test: opens a real store on disk"]
    fn rit_a_store_error_the_context_holds_is_the_chunks_error_once() {
        let t = TempStore::new("pool-runner-error");
        let ctx = StoreContext::new(&t.store, t.root());
        let resolver = ReferenceResolver::new(&ctx);
        let runner = StoreChunkRunner { ctx: &ctx, resolver: &resolver };
        let _: Vec<String> = ctx.keep(Err(StoreError::ReadOnly));
        let mut ticks = Vec::new();
        let answer = runner.run(&[reference("alpha")], &mut |n| ticks.push(n));
        assert_eq!(answer, Err(StoreError::ReadOnly.to_string()));
        assert_eq!(ticks, [1]);
        assert!(runner.run(&[reference("alpha")], &mut |_| {}).is_ok(), "the error is taken once");
    }
}
