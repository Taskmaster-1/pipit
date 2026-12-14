import Foundation

@main struct SelectionTests {
    static func main() throws {
        let slack = FrontApp(chat: .slack, pid: 22)
        let other = FrontApp(chat: .whatsapp, pid: 32)
        precondition(Chat(bundle: "com.tinyspeck.slackmacgap") == .slack)
        precondition(Chat(bundle: "net.whatsapp.WhatsApp") == .whatsapp)
        precondition(Chat(bundle: "net.whatsapp.WhatsApp.more") == nil)
        precondition(Chat(bundle: "com.apple.mail") == .mail)
        precondition(Chat(bundle: "com.apple.mail.extra") == nil)
        var focusCount = 0
        var readCount = 0
        func sample(_ sequence: [FrontApp?], permission: Bool = true, secure: Bool = false,
                    text: String? = "  Please send the itinerary.  ") -> SelectionReader {
            var iter = sequence.makeIterator()
            return SelectionReader(front: { iter.next() ?? nil }, trusted: { permission }, focused: { pid in
                focusCount += 1
                precondition(pid == sequence[0]?.pid)
                return .init(protected: secure, selectedText: {
                    readCount += 1
                    return text
                })
            })
        }
        func expect(_ reader: SelectionReader, _ expected: CaptureFailure) {
            do { _ = try reader.read(); fatalError("Expected rejection") }
            catch { precondition((error as? CaptureFailure) == expected) }
        }
        let stable = [slack, slack, slack]
        expect(sample([nil]), .unsupported)
        expect(sample(stable, permission: false), .denied)
        precondition(focusCount == 0)
        expect(sample(stable, secure: true), .protected)
        expect(sample([slack, other]), .changed)
        precondition(readCount == 0)
        expect(sample([slack, slack, other]), .changed)
        expect(sample(stable, text: nil), .missing)
        expect(sample(stable, text: "   "), .missing)
        expect(sample(stable, text: String(repeating: "é", count: 3001)), .oversized)
        let result = try sample(stable).read()
        precondition(result.text == "Please send the itinerary." && result.chat == .slack)
        print("Selection checks passed using synthetic fields")
    }
}
