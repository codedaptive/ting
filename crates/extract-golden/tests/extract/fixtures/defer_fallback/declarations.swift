import Foundation
public protocol Service { func make() -> Foo? }
public class Foo {
    public static let shared = Foo()
    private var count: Int = 0
    fileprivate class func build() -> KF.Builder { KF.Builder() }
    internal func run() async -> Void { work() }
}
struct KF { struct Builder {} }
extension KF.Builder { func make() -> Foo? { Foo() } }
enum State {
    case idle, running
#if DEBUG
    case debug
#endif
}
typealias Handler = Foo
func broken( {
