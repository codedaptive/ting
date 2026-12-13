//! `ScalaSite`: the facts about a bare Scala call's site that decide which members it can mean.

use std::cell::OnceCell;
use std::collections::HashSet;

use crate::scala_imports::ScalaImports;
use crate::scala_shape::ScalaShape;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;

/// One Scala reference's site. Each fact is read at most once, when a candidate first needs it: the facts belong to
/// the reference, so every candidate shares them. Files are read through the resolver's `memo`. Built by
/// `ScalaSite::new`; asked with `ScalaSite::admits`.
pub(crate) struct ScalaSite<'a> {
    pub(crate) r: &'a UnresolvedRef,
    pub(crate) ctx: &'a dyn ResolutionContext,
    pub(crate) memo: &'a ExactNameMemo,
    pub(crate) shape: OnceCell<ScalaShape>,
    /// The lines of the definition that binds the name itself (`scala_local_binder`).
    pub(crate) binder: OnceCell<Option<(u32, u32)>>,
    pub(crate) imports: OnceCell<ScalaImports>,
    pub(crate) imported_supertypes: OnceCell<HashSet<String>>,
    pub(crate) enclosing_types: OnceCell<Option<HashSet<String>>>,
}
