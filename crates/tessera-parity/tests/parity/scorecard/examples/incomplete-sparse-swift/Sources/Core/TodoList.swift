import Foundation

final class TodoList {
    private(set) var items: [TodoItem]
    private let store: TodoStore

    init(store: TodoStore) {
        self.store = store
        self.items = store.loadAll()
    }

    func add(title: String, dueDate: Date? = nil) -> TodoItem {
        let item = TodoItem(title: title, dueDate: dueDate)
        items.append(item)
        store.save(items)
        return item
    }

    func complete(id: UUID) {
        guard let index = items.firstIndex(where: { $0.id == id }) else { return }
        items[index].markDone()
        store.save(items)
    }

    func pending() -> [TodoItem] {
        items.filter { !$0.isDone }
    }

    func overdue(at now: Date = Date()) -> [TodoItem] {
        items.filter { $0.isOverdue(at: now) }
    }

    func reset() {
        items = []
        store.clear()
    }
}
