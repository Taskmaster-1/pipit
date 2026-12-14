import Foundation

@main struct ServiceTests {
    static func main() {
        let data = Data(#"{"text":"Meet Jo & Co? #2 + coffee","when":1900000000}"#.utf8)
        let value = Export.decode(data)!
        precondition(value.when == 1900000000)
        let parts = URLComponents(url: value.mail!, resolvingAgainstBaseURL: false)!
        precondition(parts.scheme == "mailto" && parts.path.isEmpty)
        precondition(parts.queryItems == [URLQueryItem(name: "body", value: value.text)])
        precondition(Export.decode(Data(#"{"text":"  "}"#.utf8)) == nil)
        precondition(Export.decode(Data(repeating: 32, count: 65537)) == nil)
        print("Services checked without permissions or side effects")
    }
}
