//! `CppTemplateMemo::parameters`.

use std::collections::HashSet;
use std::rc::Rc;

use crate::cpp_template_memo::CppTemplateMemo;
use crate::template_parameters_around::template_parameters_around;
use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

impl CppTemplateMemo {
    /// `template_parameters_around(node, ctx)`, read on the first ask for `node`'s id and kept (fork
    /// `cppTemplateParameters`, cpp-type-aliases.ts:790-793).
    pub fn parameters(&self, node: &Node, ctx: &dyn ResolutionContext) -> Rc<HashSet<String>> {
        if let Some(hit) = self.by_node.borrow().get(&node.id) {
            return Rc::clone(hit);
        }
        let found = Rc::new(template_parameters_around(node, ctx));
        self.by_node.borrow_mut().insert(node.id.clone(), Rc::clone(&found));
        found
    }
}
