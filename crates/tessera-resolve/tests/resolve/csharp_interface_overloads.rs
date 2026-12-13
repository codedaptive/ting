//! C# interface overloads paired with their overrides by parameter types (fork overrideFilter, override-parameters.ts) over a real index.
//!
//! Each test is a `rit_`: the C# files are extracted by extract's kernel into a real store, resolved by
//! `resolve_store_references`, and the interface pass (`interface_override_edges`) runs over the store
//! (`support::synth_index`). Each edge is labelled as the fork's test labels it: `Owner::name:line`.

use std::collections::BTreeSet;

use crate::support::synth_index::SynthIndex;
use ::resolve_interface::interface_override_edges;
use ::shared_model::Edge;

/// `Owner::name:line -> Owner::name:line` for each edge (the fork's `overrides`,
/// __tests__/override-overload-pairing.test.ts:275-287).
fn labels(index: &SynthIndex, edges: &[Edge]) -> BTreeSet<String> {
    let label = |id: &str| {
        let node = index
            .store()
            .node_by_id(id)
            .expect("read a node")
            .expect("a stored node");
        let segments: Vec<&str> = node.qualified_name.split("::").collect();
        format!(
            "{}:{}",
            segments[segments.len().saturating_sub(2)..].join("::"),
            node.start_line
        )
    };
    edges
        .iter()
        .map(|e| format!("{} -> {}", label(&e.source), label(&e.target)))
        .collect()
}

/// The shape of Blazored.Toast's `IToastService`: `ShowToast` six ways, then four names each taken with a `string`
/// or a `RenderFragment` message, then single methods. Paired by name alone, `ShowToast` and `ShowSuccess` spend the
/// forty edges one class may take from one interface, and `ShowInfo` gets none.
const SERVICE: &str = "using System;
using Microsoft.AspNetCore.Components;

namespace Blazored.Toast.Services
{
    public interface IToastService
    {
        void ShowToast(ToastLevel level, string message, Action<ToastSettings>? settings = null);
        void ShowToast(ToastLevel level, RenderFragment message, Action<ToastSettings>? settings = null);
        void ShowToast(Type component);
        void ShowToast(Type component, ToastParameters parameters);
        void ShowToast<TComponent>() where TComponent : IComponent;
        void ShowToast<TComponent>(ToastParameters parameters) where TComponent : IComponent;
        void ShowSuccess(string message, Action<ToastSettings>? settings = null);
        void ShowSuccess(RenderFragment message, Action<ToastSettings>? settings = null);
        void ShowInfo(string message, Action<ToastSettings>? settings = null);
        void ShowInfo(RenderFragment message, Action<ToastSettings>? settings = null);
        void ShowWarning(string message, Action<ToastSettings>? settings = null);
        void ShowWarning(RenderFragment message, Action<ToastSettings>? settings = null);
        void ShowError(string message, Action<ToastSettings>? settings = null);
        void ShowError(RenderFragment message, Action<ToastSettings>? settings = null);
        void ClearAll();
        void ClearToasts(ToastLevel toastLevel);
        void ClearCustomToasts();
    }

    public enum ToastLevel { Info, Success, Warning, Error }
    public class ToastSettings { }
    public class ToastParameters { }
}
";

/// The service as Blazored implements it, each method on the line of its interface method.
const TOAST_SERVICE: &str = "using System;
using Microsoft.AspNetCore.Components;

namespace Blazored.Toast.Services
{
    public class ToastService : IToastService
    {
        public void ShowToast(ToastLevel level, string message, Action<ToastSettings>? settings = null) { }
        public void ShowToast(ToastLevel level, RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowToast(Type component) { }
        public void ShowToast(Type component, ToastParameters parameters) { }
        public void ShowToast<TComponent>() where TComponent : IComponent { }
        public void ShowToast<TComponent>(ToastParameters parameters) where TComponent : IComponent { }
        public void ShowSuccess(string message, Action<ToastSettings>? settings = null) { }
        public void ShowSuccess(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowInfo(string message, Action<ToastSettings>? settings = null) { }
        public void ShowInfo(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowWarning(string message, Action<ToastSettings>? settings = null) { }
        public void ShowWarning(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowError(string message, Action<ToastSettings>? settings = null) { }
        public void ShowError(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ClearAll() { }
        public void ClearToasts(ToastLevel toastLevel) { }
        public void ClearCustomToasts() { }
    }
}
";

/// A second implementation, each `RenderFragment` overload written before its `string` one.
const QUEUED_SERVICE: &str = "using System;
using Microsoft.AspNetCore.Components;

namespace Blazored.Toast.Services
{
    public class QueuedToastService : IToastService
    {
        public void ShowToast(ToastLevel level, RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowToast(ToastLevel level, string message, Action<ToastSettings>? settings = null) { }
        public void ShowToast(Type component) { }
        public void ShowToast(Type component, ToastParameters parameters) { }
        public void ShowToast<TComponent>() where TComponent : IComponent { }
        public void ShowToast<TComponent>(ToastParameters parameters) where TComponent : IComponent { }
        public void ShowSuccess(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowSuccess(string message, Action<ToastSettings>? settings = null) { }
        public void ShowInfo(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowInfo(string message, Action<ToastSettings>? settings = null) { }
        public void ShowWarning(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowWarning(string message, Action<ToastSettings>? settings = null) { }
        public void ShowError(RenderFragment message, Action<ToastSettings>? settings = null) { }
        public void ShowError(string message, Action<ToastSettings>? settings = null) { }
        public void ClearAll() { }
        public void ClearToasts(ToastLevel toastLevel) { }
        public void ClearCustomToasts() { }
    }
}
";

/// The fork's own C# fixture (__tests__/override-overload-pairing.test.ts:177-240).
const STORE: &str = r#"using System;
using System.Collections.Generic;

namespace Example
{
    public interface IStore
    {
        object Put(string key);
        object Put(List<string> keys, double count);
        object Put(int index);
    }

    public class Store : IStore
    {
        public object Put(string key) { return null; }
        public object Put(List<string> keys, double count) { return null; }
        public object Put(int index) { return null; }
    }

    public class ExplicitStore : IStore
    {
        object IStore.Put(string key) => null;
        object IStore.Put(List<string> keys, double count) => null;
        object IStore.Put(int index) => null;
    }

    // BCL names for the keywords, a namespace, a default value, an
    // attribute and a comment that mention the method.
    public class SpelledStore : IStore
    {
        [Obsolete("Put(int) is the one to use")]
        public object Put(String key) => null;
        public object Put(System.Collections.Generic.List<String> keys, Double count = 1.0) => null;
        // Put(string) and Put(List<string>, double) above.
        public object Put(
            Int32 index) => null;
    }

    public interface IRepo<T>
    {
        void Save(T entity);
        void Save(IList<T> entities, bool flush);
    }

    public class UserRepo : IRepo<string>
    {
        public void Save(string entity) { }
        public void Save(IList<string> entities, bool flush) { }
    }

    public abstract class Widget
    {
        public virtual void Draw(int x) { }
        public virtual void Draw(string label) { }
        public virtual void Move(ref int x) { }
        public virtual void Move(int x) { }
    }

    public class Button : Widget
    {
        public override void Draw(int x) { }
        public override void Move(ref int x) { }
    }
}
"#;

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_each_toast_overload_pairs_with_the_overload_repeating_its_parameters", || {
        let index = SynthIndex::new(
            &[
                ("Services/IToastService.cs", SERVICE),
                ("Services/ToastService.cs", TOAST_SERVICE),
                ("Services/QueuedToastService.cs", QUEUED_SERVICE),
            ],
            false,
        );
        let found = labels(&index, &index.run(interface_override_edges));
        // `ShowInfo(string message, …)`, line 16, reaches each class's `string` overload and neither `RenderFragment` one.
        for (pair, expected) in [
            (
                "IToastService::ShowInfo:16 -> ToastService::ShowInfo:16",
                true,
            ),
            (
                "IToastService::ShowInfo:16 -> QueuedToastService::ShowInfo:17",
                true,
            ),
            (
                "IToastService::ShowInfo:16 -> ToastService::ShowInfo:17",
                false,
            ),
            (
                "IToastService::ShowInfo:16 -> QueuedToastService::ShowInfo:16",
                false,
            ),
        ] {
            assert_eq!(found.contains(pair), expected, "{pair} in {found:#?}");
        }
        // Every base reaches one method in each class: the one on its own line in `ToastService`, and in
        // `QueuedToastService` the same one, a line away where the pair is written the other way round.
        let mut expected = BTreeSet::new();
        for (name, base, queued) in [
            ("ShowToast", 8, 9),
            ("ShowToast", 9, 8),
            ("ShowToast", 10, 10),
            ("ShowToast", 11, 11),
            ("ShowToast", 12, 12),
            ("ShowToast", 13, 13),
            ("ShowSuccess", 14, 15),
            ("ShowSuccess", 15, 14),
            ("ShowInfo", 16, 17),
            ("ShowInfo", 17, 16),
            ("ShowWarning", 18, 19),
            ("ShowWarning", 19, 18),
            ("ShowError", 20, 21),
            ("ShowError", 21, 20),
            ("ClearAll", 22, 22),
            ("ClearToasts", 23, 23),
            ("ClearCustomToasts", 24, 24),
        ] {
            expected.insert(format!(
                "IToastService::{name}:{base} -> ToastService::{name}:{base}"
            ));
            expected.insert(format!(
                "IToastService::{name}:{base} -> QueuedToastService::{name}:{queued}"
            ));
        }
        assert_eq!(found, expected);
    }),
    ("rit_the_forks_csharp_fixture_pairs_by_parameter_types", || {
        let index = SynthIndex::new(&[("src/Store.cs", STORE)], false);
        let found = labels(&index, &index.run(interface_override_edges));
        // The fork's expected edges (override-overload-pairing.test.ts:356-377).
        let expected: BTreeSet<String> = [
            "IStore::Put:10 -> ExplicitStore::Put:24",
            "IStore::Put:10 -> SpelledStore::Put:35",
            "IStore::Put:10 -> Store::Put:17",
            "IStore::Put:8 -> ExplicitStore::Put:22",
            "IStore::Put:8 -> SpelledStore::Put:31",
            "IStore::Put:8 -> Store::Put:15",
            "IStore::Put:9 -> ExplicitStore::Put:23",
            "IStore::Put:9 -> SpelledStore::Put:33",
            "IStore::Put:9 -> Store::Put:16",
            "IRepo::Save:41 -> UserRepo::Save:47",
            "IRepo::Save:42 -> UserRepo::Save:48",
            "Widget::Draw:53 -> Button::Draw:61",
            "Widget::Move:55 -> Button::Move:62",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert_eq!(found, expected);
    }),
];
