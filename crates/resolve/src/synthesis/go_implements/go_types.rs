
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

use super::go_types_outside::GoOutside;
use super::go_types_own_methods::GoOwnMethods;
use crate::synthesis::SynthesisGraph;

pub(super) type GoArities = HashMap<String, Option<HashSet<String>>>;

pub(super) type GoMethodTypesByName = HashMap<String, Option<Vec<Vec<Option<String>>>>>;

pub(super) struct GoTypes<'a> {
    pub(super) graph: &'a dyn SynthesisGraph,
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) implementers: Vec<Node>,
    pub(super) interfaces: Vec<Node>,
    pub(super) embeds: HashMap<String, Vec<String>>,
    pub(super) outside: HashMap<String, GoOutside>,
    pub(super) own: RefCell<HashMap<String, Rc<GoOwnMethods>>>,
    pub(super) arities: RefCell<HashMap<String, Rc<GoArities>>>,
    pub(super) types: RefCell<HashMap<String, Rc<GoMethodTypesByName>>>,
    pub(super) aliases: RefCell<HashMap<String, bool>>,
    pub(super) parameters: RefCell<HashMap<String, Rc<Vec<String>>>>,
}
