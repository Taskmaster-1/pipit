import AppKit
import ApplicationServices
import Foundation

enum Chat: String, Codable {
    case slack, whatsapp, mail

    init?(bundle: String) {
        switch bundle {
        case "com.tinyspeck.slackmacgap": self = .slack
        case "net.whatsapp.WhatsApp": self = .whatsapp
        case "com.apple.mail": self = .mail
        default: return nil
        }
    }
}

struct FrontApp: Equatable {
    let chat: Chat
    let pid: pid_t

    static func current() -> Self? {
        guard let app = NSWorkspace.shared.frontmostApplication,
              let bundle = app.bundleIdentifier,
              let chat = Chat(bundle: bundle), app.processIdentifier > 0 else { return nil }
        return Self(chat: chat, pid: app.processIdentifier)
    }
}

struct Selection: Encodable {
    let chat: Chat
    let text: String
}

enum CaptureFailure: Int32, Error {
    case unsupported = 10, denied, missing, protected, oversized, changed, unavailable
}

// Kept separate from AppKit so every gate can be exercised without reading a real window.
struct SelectionReader {
    let front: () -> FrontApp?
    let trusted: () -> Bool
    let focused: (pid_t) throws -> Field

    struct Field {
        let protected: Bool
        let selectedText: () -> String?
    }

    func read() throws -> Selection {
        guard let target = front() else { throw CaptureFailure.unsupported }
        guard trusted() else { throw CaptureFailure.denied }
        let field = try focused(target.pid)
        guard !field.protected else { throw CaptureFailure.protected }
        guard front() == target else { throw CaptureFailure.changed }
        guard let raw = field.selectedText(), !raw.isEmpty else { throw CaptureFailure.missing }
        guard front() == target else { throw CaptureFailure.changed }
        guard raw.utf8.count <= 6000 else { throw CaptureFailure.oversized }
        let text = raw.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !text.isEmpty, !text.utf8.contains(0) else { throw CaptureFailure.missing }
        return Selection(chat: target.chat, text: text)
    }
}

private func attribute(_ element: AXUIElement, _ key: String) -> CFTypeRef? {
    var value: CFTypeRef?
    guard AXUIElementCopyAttributeValue(element, key as CFString, &value) == .success else { return nil }
    return value
}

private func focusedField(pid: pid_t) throws -> SelectionReader.Field {
    let app = AXUIElementCreateApplication(pid)
    AXUIElementSetMessagingTimeout(app, 0.5)
    guard let raw = attribute(app, kAXFocusedUIElementAttribute),
          CFGetTypeID(raw) == AXUIElementGetTypeID() else { throw CaptureFailure.missing }
    let field = raw as! AXUIElement
    AXUIElementSetMessagingTimeout(field, 0.5)
    var owner: pid_t = 0
    guard AXUIElementGetPid(field, &owner) == .success, owner == pid else { throw CaptureFailure.changed }
    let role = attribute(field, kAXRoleAttribute) as? String
    let subrole = attribute(field, kAXSubroleAttribute) as? String
    let secure = role == nil || role == kAXSecureTextFieldSubrole || subrole == kAXSecureTextFieldSubrole
        || (attribute(field, "AXProtectedContent") as? Bool == true)
    return SelectionReader.Field(protected: secure) {
        attribute(field, kAXSelectedTextAttribute) as? String
    }
}

#if !CAPTURE_TEST
@main struct CaptureTool {
    static func main() {
        switch Array(CommandLine.arguments.dropFirst()) {
        case ["--permission"]:
            let option = kAXTrustedCheckOptionPrompt.takeUnretainedValue() as String
            _ = AXIsProcessTrustedWithOptions([option: true] as CFDictionary)
        case ["--selection"]:
            DispatchQueue.global().asyncAfter(deadline: .now() + 5) {
                exit(CaptureFailure.unavailable.rawValue)
            }
            let reader = SelectionReader(front: FrontApp.current, trusted: AXIsProcessTrusted, focused: focusedField)
            do {
                let selection = try reader.read()
                FileHandle.standardOutput.write(try JSONEncoder().encode(selection))
            } catch let error as CaptureFailure {
                exit(error.rawValue)
            } catch {
                exit(CaptureFailure.unavailable.rawValue)
            }
        default:
            exit(CaptureFailure.unavailable.rawValue)
        }
    }
}
#endif
