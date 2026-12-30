import Foundation

struct Message {
    let recipient: String
    let subject: String
    let body: String
    let channel: Channel

    static func validate(_ text: String) -> Bool {
        !text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    func validate() -> Bool {
        Message.validate(recipient) && Message.validate(body) && body.count <= channel.limit
    }

    func describe() -> String {
        "\(channel.describe()) to \(recipient): \(subject)"
    }
}
