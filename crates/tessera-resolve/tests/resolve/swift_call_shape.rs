//! How a bare Swift call is written decides what it can mean (fork `swift-call-shape.test.ts`,
//! `swift-label-overload.test.ts`, `swift-member-receiver.test.ts`, `swift-constructed-receiver.test.ts`).

use crate::support::e2e::Graph;

const SEQUENCE: &str = "extension Sequence {\n    func max<T: Comparable>(by keyPath: KeyPath<Element, T>) -> Element? {\n        return nil\n    }\n}\n";
const RENDERER: &str = "open class Renderer {\n    public struct XBounds {\n        public var min: Int = 0\n    }\n}\n";
const BAR_LINE: &str = "open class BarLineChartViewBase: ChartViewBase {
    open func tapped(axis: Axis) {
        highlightValue(1)
        let widest = max(1, 2)
        let narrowest = min(3, 4)
        super.reset()
        axis.entries.removeAll()
    }
}
";
const WRAPPER: &str = "public struct KingfisherWrapper<Base> {
    public let base: Base
}

extension KingfisherWrapper where Base == Data {
    func contains(jpeg marker: Int) -> Bool {
        return false
    }
}
";

const TABLE: &str = "class TableController {
    func tableView(_ tableView: UITableView, numberOfRowsInSection section: Int) -> Int {
        return 0
    }

    func tableView(_ tableView: UITableView, titleForHeaderInSection section: Int) -> String? {
        if self.tableView(tableView, numberOfRowsInSection: section) == 0 { return nil }
        return \"x\"
    }

    func cancel(producingResumeData shouldProduce: Bool) -> Self {
        return cancel(optionallyProducingResumeData: nil)
    }

    private func cancel(optionallyProducingResumeData handler: ((Data?) -> Void)?, retry: Bool = false) -> Self {
        return self
    }
}
";

fn typed_property() -> Graph {
    Graph::index(&[
        ("Sources/Cache/ImageCache.swift", "open class ImageCache {\n    open func imageCachedType(forKey key: String) -> Int {\n        return 0\n    }\n}\n"),
        ("Tests/KingfisherTests/ImagePrefetcherTests.swift", "class EvictingPrefetchCache: ImageCache {\n    override func imageCachedType(forKey key: String) -> Int {\n        return 1\n    }\n}\n"),
        ("Tests/KingfisherTests/ImageCacheTests.swift", "class ImageCacheTests {\n    var cache: ImageCache!\n\n    func testCachedType() {\n        _ = cache.imageCachedType(forKey: \"a\")\n        _ = self.cache.imageCachedType(forKey: \"b\")\n    }\n}\n"),
    ])
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_a_call_reached_by_name_alone_keeps_to_its_shape", || {
        let g = Graph::index(&[
            ("Sources/Charts/Utils/Sequence+KeyPath.swift", SEQUENCE),
            ("Sources/Charts/Renderers/Renderer.swift", RENDERER),
            ("Sources/Charts/Data/ChartData.swift", "open class ChartData {\n    open func removeAll() { }\n}\n"),
            ("Sources/Charts/Formatters/Formatter.swift", "open class Formatter {\n    open func reset() { }\n}\n"),
            ("Sources/Charts/Charts/ChartViewBase.swift", "open class ChartViewBase: NSObject {\n    open func highlightValue(_ h: Int) { }\n    open func reset() { }\n}\n"),
            ("Sources/Charts/Charts/BarChartView.swift", "open class BarChartView: ChartViewBase {\n    open override func highlightValue(_ h: Int) { }\n}\n"),
            ("Sources/Charts/Charts/BarLineChartViewBase.swift", BAR_LINE),
            ("Sources/Charts/Wrapper/KingfisherWrapper.swift", WRAPPER),
            ("Sources/Charts/Wrapper/Decoder.swift", "final class Decoder {\n    func scan(data: Data) -> Bool {\n        return data.kf.contains(jpeg: 0xC2)\n    }\n}\n"),
            ("Demo/Extensions/UIViewController+Bar.swift", "extension UIViewController {\n    func setupOperationBar() { }\n}\n"),
            ("Demo/Controllers/ListController.swift", "class ListController: UICollectionViewController {\n    override func viewDidLoad() {\n        setupOperationBar()\n    }\n}\n"),
            ("Demo/Chart.playground/Contents.swift", "let min = 20.0\n"),
        ]);
        // The nearest inherited member, and nothing outside the hierarchy.
        assert_eq!(
            g.calls_out_of("Sources/Charts/Charts/BarLineChartViewBase.swift"),
            ["ChartViewBase::highlightValue", "ChartViewBase::reset"]
        );
        // A standard-named method the call labels as the project's.
        assert_eq!(
            g.calls_out_of("Sources/Charts/Wrapper/Decoder.swift"),
            ["KingfisherWrapper::contains"]
        );
        // An extension of a UIKit ancestor.
        assert_eq!(
            g.calls_out_of("Demo/Controllers/ListController.swift"),
            ["UIViewController::setupOperationBar"]
        );
    }),
    ("rit_an_overload_is_reached_by_the_labels_the_call_spells", || {
        let g = Graph::index(&[("Sources/TableController.swift", TABLE)]);
        assert_eq!(g.call_targets_at("Sources/TableController.swift", 7), [2]);
        assert_eq!(g.call_targets_at("Sources/TableController.swift", 12), [15]);
    }),
    ("rit_a_call_on_a_typed_property_reaches_the_declared_types_method", || {
        let mut targets = typed_property().calls_out_of("Tests/KingfisherTests/ImageCacheTests.swift");
        targets.dedup();
        assert_eq!(targets, ["ImageCache::imageCachedType"]);
    }),
    ("rit_a_call_on_a_constructed_value_reaches_the_constructed_types_member_only", || {
        let g = Graph::index(&[
            ("Sources/App/URLQueryDecoder.swift", "struct URLQueryDecoder {\n    func decode<D>(_ type: D.Type) -> Int {\n        return 0\n    }\n}\n"),
            ("Sources/App/Request.swift", "struct Request {\n    struct _Container {\n        func decode<D>(_ type: D.Type) -> Int {\n            return 1\n        }\n    }\n}\n"),
            ("Sources/App/Use.swift", "import Foundation\n\nfunc run(data: Data) throws -> Int {\n    let a = URLQueryDecoder().decode(Int.self)\n    let b = try JSONDecoder().decode(Int.self, from: data)\n    return a + b\n}\n"),
        ]);
        let decodes: Vec<String> = g
            .calls_out_of("Sources/App/Use.swift")
            .into_iter()
            .filter(|t| t.ends_with("::decode"))
            .collect();
        assert_eq!(decodes, ["URLQueryDecoder::decode"]);
    }),
];
