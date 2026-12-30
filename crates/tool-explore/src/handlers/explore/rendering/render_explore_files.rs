use super::super::rank::ExploreFileGroup;
use super::{
    file_render_budget, prepare_file_section, reservation_guarantee, restore_suppressed_source,
    ExploreAllocation, RenderContext, RenderLedger,
};
use crate::explore::diagnostics::ExploreDiagnostics;
use ::search::search::js_length;
pub(crate) fn render_explore_files(
    ctx: &RenderContext<'_>,
    files: &[ExploreFileGroup],
    allocation: &ExploreAllocation,
    prefix_chars: usize,
    render_ceiling: usize,
    diag: &mut Option<ExploreDiagnostics>,
    unknown: &dyn Fn(&str) -> bool,
) -> Result<RenderLedger, String> {
    let reserved_total = files
        .iter()
        .filter_map(|f| {
            allocation
                .reserved(&f.path)
                .map(|r| reservation_guarantee(f, r, ctx.budget))
        })
        .sum();
    let mut ledger = RenderLedger {
        sections: Vec::new(),
        total_chars: prefix_chars,
        files_included: 0,
        source_spent: 0,
        new_source_chars: 0,
        reserved_so_far: 0,
        unsettled_soft: 0,
        reserved_total,
        render_ceiling,
    };
    for (index, f) in files.iter().enumerate() {
        if ledger.unsettled_soft > 0 {
            let settled = ledger
                .unsettled_soft
                .min(ledger.source_spent.saturating_sub(ledger.reserved_so_far));
            ledger.reserved_so_far += settled;
            ledger.reserved_total += settled;
            ledger.unsettled_soft = 0;
        }
        if ledger.files_included >= ctx.max_files {
            if let Some(d) = diag {
                for f in files {
                    d.record_skip(&f.path, "max-files");
                }
            }
            break;
        }
        if allocation.cliffed.contains(&f.path) {
            if let Some(d) = diag {
                d.record_skip(&f.path, "cliff");
            }
            continue;
        }
        let Some(reserved) = allocation.reserved(&f.path) else {
            if let Some(d) = diag {
                d.record_skip(&f.path, "max-files");
            }
            continue;
        };
        let budget = file_render_budget(ctx, files, allocation, &ledger, index, reserved);
        let guaranteed = reservation_guarantee(f, reserved, ctx.budget);
        ledger.reserved_so_far += guaranteed;
        ledger.unsettled_soft = reserved - guaranteed;
        if let Some(d) = diag {
            d.record_spendable(&f.path, budget.allowance);
            d.record_funded(&f.path, budget.funded);
        }
        let Some(section) = prepare_file_section(ctx, f, &budget, unknown)? else {
            if let Some(d) = diag {
                d.record_skip(&f.path, "budget-clusters");
            }
            continue;
        };
        let chars = js_length(&section.body);
        ledger.total_chars += js_length(&section.header) + 2;
        if !section.pointer.is_empty() {
            ledger.total_chars += js_length(&section.pointer) + 2;
        }
        if chars > 0 {
            ledger.total_chars += chars + section.language.len() + 11;
            ledger.source_spent += chars;
            ledger.new_source_chars += chars;
            ledger.files_included += 1;
        }
        ledger.sections.push(section);
    }
    if let Some(e) = ctx.project.graph().take_error() {
        return Err(e.to_string());
    }
    restore_suppressed_source(&mut ledger);
    Ok(ledger)
}
