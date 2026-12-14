import AppKit
import EventKit
import ServiceManagement
import UserNotifications

// Read a single, bounded value. Never put a title or reply on the command line.
struct Export: Decodable {
    let text: String
    let when: Int64?
    static func decode(_ data: Data) -> Export? {
        guard data.count <= 65536,
              let value = try? JSONDecoder().decode(Self.self, from: data),
              !value.text.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty,
              !value.text.utf8.contains(0) else { return nil }
        return value
    }

    var mail: URL? {
        var url = URLComponents()
        url.scheme = "mailto"
        url.path = ""
        url.queryItems = [URLQueryItem(name: "body", value: text)]
        return url.url
    }
}

#if !SERVICES_TEST
@main struct MacServices {
    @MainActor
    static func main() async {
        guard Bundle.main.bundleIdentifier == "dev.pinkywing.desktop",
              CommandLine.arguments.count == 2 else { exit(5) }
        let command = CommandLine.arguments[1]
        do {
            switch command {
            case "probe":
                return
            case "login-status":
                exit(SMAppService.mainApp.status == .enabled ? 0 : 10)
            case "login-on":
                if SMAppService.mainApp.status != .enabled { try SMAppService.mainApp.register() }
                guard SMAppService.mainApp.status == .enabled else { exit(11) }
            case "login-off":
                try await SMAppService.mainApp.unregister()
            case "authorize":
                guard try await UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound]) else { exit(12) }
            case "due", "due-sound", "morning", "evening":
                let center = UNUserNotificationCenter.current()
                guard await center.notificationSettings().authorizationStatus == .authorized else { exit(12) }
                let note = UNMutableNotificationContent()
                note.title = "Pinkywing"
                switch command {
                case "morning": note.body = "Your morning briefing is ready. Open Today to review your commitments."
                case "evening": note.body = "Your evening summary is ready. Open Today to review your day."
                default: note.body = "A commitment is due. Open Pinkywing to review it."
                }
                if command == "due-sound" { note.sound = .default }
                try await center.add(UNNotificationRequest(identifier: command, content: note, trigger: nil))
            case "reminder", "event", "mail":
                guard let value = Export.decode(FileHandle.standardInput.readDataToEndOfFile()) else { exit(13) }
                if command == "mail" {
                    guard let url = value.mail, NSWorkspace.shared.open(url) else { exit(14) }
                    return
                }
                let store = EKEventStore()
                let date = value.when.map { Date(timeIntervalSince1970: Double($0)) }
                if command == "event" {
                    guard let date, date > Date() else { exit(15) }
                    guard try await store.requestWriteOnlyAccessToEvents() else { exit(12) }
                    guard let calendar = store.defaultCalendarForNewEvents else { exit(14) }
                    let event = EKEvent(eventStore: store)
                    event.calendar = calendar
                    event.title = value.text
                    event.startDate = date
                    event.endDate = date.addingTimeInterval(1800)
                    try store.save(event, span: .thisEvent)
                } else {
                    guard try await store.requestFullAccessToReminders() else { exit(12) }
                    guard let calendar = store.defaultCalendarForNewReminders() else { exit(14) }
                    let reminder = EKReminder(eventStore: store)
                    reminder.calendar = calendar
                    reminder.title = value.text
                    if let date {
                        reminder.dueDateComponents = Calendar.current.dateComponents([.year, .month, .day, .hour, .minute], from: date)
                    }
                    try store.save(reminder, commit: true)
                }
            default: exit(13)
            }
        } catch {
            exit(14)
        }
    }
}
#endif
