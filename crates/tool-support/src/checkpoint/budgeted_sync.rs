use super::FreshBudget;
use ::server_core::protocol::FreshSync;

#[derive(Clone, Copy)]
pub struct BudgetedSync<'a> {
    pub sync: &'a dyn FreshSync,
    pub budget: FreshBudget,
}
