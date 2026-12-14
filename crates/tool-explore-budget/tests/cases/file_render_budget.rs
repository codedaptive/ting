use graph_reader::contracts::rows::t_node;
use shared_model::NodeKind;
use tool_explore_budget::*;
use tool_explore_diagnostics::get_explore_output_budget;
use tool_explore_rank::ExploreFileGroup;

fn file(path: &str) -> ExploreFileGroup {
    ExploreFileGroup { path: path.into(), nodes: vec![], meta: Default::default() }
}

#[test]
fn spending_and_pending_file_reservations_bound_the_current_file() {
    let budget = get_explore_output_budget(1);
    let files = [file("a.ts"), file("b.ts")];
    let mut allocation = ExploreAllocation { allowances: vec![("a.ts".into(), 1000)], ..Default::default() };
    let mut ledger = ledger(vec![], 2000);
    let current = file_render_budget(budget, &files, &allocation, &ledger, 0, 1000);
    assert_eq!(current.allowance, 1000);
    assert_eq!(current.remaining_render, 2000);
    assert_eq!(section_overhead(budget, &files[0]), 23);
    assert_eq!(current.funded, 2000 - 23);

    ledger.total_chars = 100;
    allocation.allowances.push(("b.ts".into(), 800));
    let held = file_render_budget(budget, &files, &allocation, &ledger, 0, 1000);
    assert_eq!(held.remaining_render, 1900);
    assert_eq!(held.funded, 1900 - 23 - 800 - 23);
}

#[test]
fn minimum_payable_slice() {
    let budget = get_explore_output_budget(1);
    let files = [file("a.ts"), file("b.ts")];
    let allocation = ExploreAllocation { allowances: vec![("b.ts".into(), 1000)], ..Default::default() };
    for (ceiling, funded) in [(0, 0), (1745, 1722), (1746, 1000)] {
        let current = file_render_budget(budget, &files, &allocation, &ledger(vec![], ceiling), 0, 1000);
        assert_eq!(current.funded, funded);
        assert_eq!(current.remaining_render, ceiling);
    }
}

#[test]
fn named_and_pinned_can_spend_spare_room() {
    let mut budget = get_explore_output_budget(1);
    budget.max_output_chars = 2000;
    for (named, pinned) in [(true, false), (false, true)] {
        let mut group = file("a.ts");
        group.meta.named = named;
        group.meta.pinned = pinned;
        let current = file_render_budget(budget, &[group], &Default::default(), &ledger(vec![], 2000), 0, 2100);
        assert_eq!(current.rule_allowance, 1400);
        assert_eq!(current.allowance, 1977);
    }
}

#[test]
fn distinct_header_names_are_capped() {
    let mut budget = get_explore_output_budget(1);
    let mut group = file("a.ts");
    group.nodes = ["a", "a", "b", "c"].map(|name| t_node(name, NodeKind::Function)).into();
    for (limit, header) in [(0, "**`a.ts`**"), (2, "**`a.ts`** — a(function), b(function)")] {
        budget.max_symbols_in_file_header = limit;
        assert_eq!(section_overhead(budget, &group), header.encode_utf16().count() + 23);
    }
}

fn ledger(sections: Vec<FileSection>, ceiling: usize) -> RenderLedger {
    let total_chars = 0;
    RenderLedger {
        sections,
        total_chars,
        files_included: 0,
        source_spent: 0,
        new_source_chars: 0,
        reserved_so_far: 0,
        unsettled_soft: 0,
        reserved_total: 0,
        render_ceiling: ceiling,
    }
}
