//! `Planned`: what `hook_plan` answers for one prompt, the gate and the front-load plan, or nothing.

use cli_host_frontload::FrontloadPlan;
use super::gate::Gate;

/// `hook_plan`'s result: `None` for a payload or prompt the hook leaves alone.
pub type Planned = Option<(Gate, FrontloadPlan)>;
