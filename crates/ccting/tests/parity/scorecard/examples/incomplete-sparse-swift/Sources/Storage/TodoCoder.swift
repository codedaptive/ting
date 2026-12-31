import Foundation

struct TodoCoder {
    private let encoder: JSONEncoder
    private let decoder: JSONDecoder

    init() {
        let encoder = JSONEncoder()
        encoder.dateEncodingStrategy = .iso8601
        encoder.outputFormatting = [.sortedKeys]
        let decoder = JSONDecoder()
        decoder.dateDecodingStrategy = .iso8601
        self.encoder = encoder
        self.decoder = decoder
    }

    func encode(_ items: [TodoItem]) -> Data {
        (try? encoder.encode(items)) ?? Data()
    }

    func decode(_ data: Data) -> [TodoItem] {
        (try? decoder.decode([TodoItem].self, from: data)) ?? []
    }
}
