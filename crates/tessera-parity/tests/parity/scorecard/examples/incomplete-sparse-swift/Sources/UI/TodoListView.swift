import Foundation

final class TodoListView {
    private let list: TodoList
    private let formatter: TodoRowFormatter

    init(list: TodoList, formatter: TodoRowFormatter = TodoRowFormatter()) {
        self.list = list
        self.formatter = formatter
    }

    convenience init(directory: URL) {
        self.init(list: TodoList(store: TodoStore(directory: directory)))
    }

    func render(now: Date = Date()) -> String {
        let rows = list.pending().map { formatter.row(for: $0, now: now) }
        let header = formatter.header(count: rows.count, overdue: list.overdue(at: now).count)
        return ([header] + rows).joined(separator: "\n")
    }

    func didSubmit(title: String) -> String {
        _ = list.add(title: title)
        return render()
    }

    func didTapDone(id: UUID) -> String {
        list.complete(id: id)
        return render()
    }

    func didTapClear() -> String {
        list.reset()
        return render()
    }
}
