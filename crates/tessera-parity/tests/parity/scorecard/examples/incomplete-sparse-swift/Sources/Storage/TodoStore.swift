import Foundation

final class TodoStore {
    private let fileURL: URL
    private let coder: TodoCoder

    init(directory: URL, coder: TodoCoder = TodoCoder()) {
        self.fileURL = directory.appendingPathComponent("todos.json")
        self.coder = coder
    }

    func loadAll() -> [TodoItem] {
        guard let data = try? Data(contentsOf: fileURL) else { return [] }
        return coder.decode(data)
    }

    func save(_ items: [TodoItem]) {
        let data = coder.encode(items)
        try? data.write(to: fileURL, options: .atomic)
    }

    func clear() {
        try? FileManager.default.removeItem(at: fileURL)
    }
}
