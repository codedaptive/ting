func render(_ message: Message) -> String {
    "\(message.describe())\n\n\(message.body)"
}

func render(_ message: Message, width: Int) -> String {
    wrap(render(message), width: width)
}

func render(messages: [Message]) -> String {
    messages.map { render($0) }.joined(separator: "\n---\n")
}

private func wrap(_ text: String, width: Int) -> String {
    var lines: [String] = []
    var current = ""
    for word in text.split(separator: " ") {
        if !current.isEmpty && current.count + word.count + 1 > width {
            lines.append(current)
            current = ""
        }
        current += current.isEmpty ? String(word) : " \(word)"
    }
    lines.append(current)
    return lines.joined(separator: "\n")
}

extension Outbox {
    func describe(verbose: Bool) -> String {
        guard verbose else { return describe() }
        let pending = queued.map { "  queued   \($0.describe())" }
        let refused = rejected.map { "  rejected \($0.describe())" }
        return ([describe()] + pending + refused).joined(separator: "\n")
    }
}
