enum Channel {
    case email
    case sms
    case push

    var limit: Int {
        switch self {
        case .email: return 10_000
        case .sms: return 160
        case .push: return 240
        }
    }

    func describe() -> String {
        switch self {
        case .email: return "email"
        case .sms: return "sms"
        case .push: return "push"
        }
    }
}
