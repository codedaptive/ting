//! The languages a SvelteKit navigation call is written in (fork frameworks/sveltekit-router.ts:45).

use ::shared_model::Language;

/// TypeScript and JavaScript (a `+page.ts` load, an action) and Svelte (a component's `goto`).
pub(crate) const NAV_LANGUAGES: [Language; 3] = [Language::Typescript, Language::Javascript, Language::Svelte];
