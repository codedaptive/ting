//! `TsFieldLine`: what one TS/JS class-body line declares about a field.

/// The declaration of a field one line holds (fork `TsFieldOnLine`, `name-matcher.ts:30087`, built by `tsFieldMatch`
/// :30145-30165). `ts_field_declaration` reads it as the fork's `tsFieldRead` :30371-30383 does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TsFieldLine {
    /// The type written: `Service` of `next: Service` or `child = new Service()`, the constructed `X` of a wrapper
    /// `this._register(new X())`, the injected `X` of `inject(X)` (or its type argument, `inject<X>(KEY)`).
    pub type_name: String,
    /// The type of a value, `storage: typeof DraftHub`.
    pub value_type: bool,
    /// The field holds an array of the type: `[]` follows it, after any type arguments (fork `TS_ARRAY_SUFFIX`
    /// :30089).
    pub array: bool,
    /// The wrapper the value is passed through, as `(holder, method)`: `(None, "_register")` of
    /// `this._register(new X())`, `(Some("_store"), "add")` of `this._store.add(new X())`.
    pub via: Option<(Option<String>, String)>,
    /// The injector that hands back the value: `inject(X)` or a `createInstance(X)`, bare or inside a wrapper.
    pub injector: Option<TsInjector>,
    /// The byte offset on the line of the wrapper's or the injector's `(`, the first after the field (:30161-30163);
    /// 0 for a declaration with neither.
    pub open: usize,
}

/// The injector that hands a field its value (fork `TsInjector`, `name-matcher.ts:30082`); `ts_injects_instance`
/// decides whether it hands back an instance of the class it is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TsInjector {
    /// `inject(X)` or `inject<X>(KEY)`.
    Inject,
    /// `createInstance(X, …)`, on any receiver: `this._instaService.createInstance(X)`.
    CreateInstance,
}
