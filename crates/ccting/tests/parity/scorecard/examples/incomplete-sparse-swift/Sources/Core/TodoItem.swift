import Foundation

struct TodoItem: Codable, Equatable {
    let id: UUID
    var title: String
    var isDone: Bool
    var dueDate: Date?

    init(title: String, dueDate: Date? = nil) {
        self.id = UUID()
        self.title = title
        self.isDone = false
        self.dueDate = dueDate
    }

    mutating func markDone() {
        isDone = true
    }

    func isOverdue(at now: Date) -> Bool {
        guard let dueDate = dueDate, !isDone else { return false }
        return dueDate < now
    }
}
