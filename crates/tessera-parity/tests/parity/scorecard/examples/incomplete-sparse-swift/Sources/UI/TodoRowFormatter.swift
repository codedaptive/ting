import Foundation

struct TodoRowFormatter {
    private let dateFormatter: DateFormatter

    init() {
        let formatter = DateFormatter()
        formatter.dateStyle = .medium
        formatter.timeStyle = .none
        self.dateFormatter = formatter
    }

    func row(for item: TodoItem, now: Date) -> String {
        let mark = item.isOverdue(at: now) ? "!" : "-"
        guard let due = item.dueDate else { return "\(mark) \(item.title)" }
        return "\(mark) \(item.title) (due \(dateFormatter.string(from: due)))"
    }

    func header(count: Int, overdue: Int) -> String {
        if overdue == 0 {
            return "\(count) to do"
        }
        return "\(count) to do, \(overdue) overdue"
    }
}
