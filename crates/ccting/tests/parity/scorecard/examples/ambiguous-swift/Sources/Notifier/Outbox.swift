final class Outbox {
    private(set) var queued: [Message] = []
    private(set) var rejected: [Message] = []

    func send(_ message: Message) {
        if message.validate() {
            queued.append(message)
        } else {
            rejected.append(message)
        }
    }

    func send(_ messages: [Message]) {
        for message in messages {
            send(message)
        }
    }

    func flush(using deliver: (String) -> Void) {
        for message in queued {
            deliver(render(message, width: 72))
        }
        queued.removeAll()
    }

    func describe() -> String {
        "outbox: \(queued.count) queued, \(rejected.count) rejected"
    }
}
