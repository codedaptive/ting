//! `ROUTE_LANGUAGES`: the languages Vue Router applies to (fork frameworks/vue-router.ts:69).

use ::shared_model::Language;

/// The resolver's languages, and the languages a navigation call must be written in.
pub(crate) const ROUTE_LANGUAGES: [Language; 3] = [Language::Typescript, Language::Javascript, Language::Vue];
