//! Python extraction, the member-function-ref resolver and stored edges, joined. Cases are the Python
//! member-function-ref cases below, not a mock member catalog.

use super::fixture::Indexed;
use ::shared_model::{EdgeKind, ReferenceKind};

fn references(index: &Indexed, caller: &str) -> Vec<String> {
    let source = index.named("handler.py", caller);
    let extracted = index
        .store
        .references_from_nodes(&[source.id.as_str()], &[ReferenceKind::FunctionRef])
        .unwrap();
    let resolved = index.outgoing("handler.py", caller, EdgeKind::References);
    assert!(
        !extracted.is_empty() || !resolved.is_empty(),
        "Python extraction supplied resolved or unresolved function refs from {caller}"
    );
    let mut names: Vec<_> = resolved
        .into_iter()
        .map(|(edge, target)| {
            let metadata = edge
                .metadata
                .as_ref()
                .expect("resolved function-ref metadata");
            assert_eq!(
                metadata.get("confidence").and_then(|v| v.as_f64()),
                Some(0.9)
            );
            assert_eq!(
                metadata.get("resolvedBy").and_then(|v| v.as_str()),
                Some("function-ref")
            );
            target.qualified_name
        })
        .collect();
    names.sort();
    names
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_python_dispatch_resolves_six_methods_but_not_fields_or_property_values", || {
        let source = "from dataclasses import dataclass\n\n@dataclass\nclass MootMemoryHandler:\n    type: str\n    def execute(self):\n        self.base_url = 'url'\n        return {\n            'view': self._view,\n            'add': self._add,\n            'edit': self._edit,\n            'delete': self._delete,\n            'list': self._list,\n            'rename': self._rename,\n            'url': self.base_url,\n            'property': self.property_value,\n            'type': self.type,\n        }\n    def _view(self): pass\n    def _add(self): pass\n    def _edit(self): pass\n    def _delete(self): pass\n    def _list(self): pass\n    def _rename(self): pass\n    @property\n    def property_value(self): return 1\n";
        let index = Indexed::new("rit-fo6c-dispatch", &[("handler.py", source)]);
        assert_eq!(
            index.named("handler.py", "property_value").qualified_name,
            "MootMemoryHandler::property_value"
        );
        assert_eq!(
            references(&index, "execute"),
            [
                "MootMemoryHandler::_add",
                "MootMemoryHandler::_delete",
                "MootMemoryHandler::_edit",
                "MootMemoryHandler::_list",
                "MootMemoryHandler::_rename",
                "MootMemoryHandler::_view",
            ]
        );
    }),
    ("rit_python_cls_function_ref_binds_the_class_own_classmethod", || {
        let source = "class Factory:\n    @classmethod\n    def register(cls):\n        return cls.make\n    @classmethod\n    def make(cls):\n        return cls()\n";
        let index = Indexed::new("rit-fo6c-cls", &[("handler.py", source)]);
        assert_eq!(references(&index, "register"), ["Factory::make"]);
    }),
    ("rit_python_member_function_ref_reaches_a_same_file_base", || {
        let source = "class Base:\n    def run(self): pass\nclass Child(Base):\n    def execute(self):\n        return self.run\n";
        let index = Indexed::new("rit-fo6c-base", &[("handler.py", source)]);
        assert_eq!(references(&index, "execute"), ["Base::run"]);
    }),
    ("rit_python_member_function_ref_in_two_bases_stays_ambiguous", || {
        let source = "class A:\n    def run(self): pass\nclass B:\n    def run(self): pass\nclass Child(A, B):\n    def execute(self):\n        return self.run\n";
        let index = Indexed::new("rit-fo6c-ambiguous", &[("handler.py", source)]);
        assert!(references(&index, "execute").is_empty());
    }),
    ("rit_python_function_ref_does_not_bind_the_registering_method_to_itself", || {
        let source = "class Handler:\n    def execute(self):\n        return self.execute\n";
        let index = Indexed::new("rit-fo6c-self", &[("handler.py", source)]);
        assert!(references(&index, "execute").is_empty());
    }),
];
