// File: apps/beyondcraft-ios/Sources/Core/OmniboxResolver.swift

import Foundation

enum OmniboxResolution: Equatable {
    case openURL(URL)
    case openNewTab
    case blockedScheme(String)
}

struct OmniboxResolver {
    private static let blockedSchemes: Set<String> = [
        "javascript",
        "vbscript",
        "data",
        "file"
    ]

    static func resolve(input rawInput: String, defaultEngine: SearchEngine) -> OmniboxResolution {
        let trimmed = rawInput.trimmingCharacters(in: .whitespacesAndNewlines)
        if trimmed.isEmpty {
            return .openNewTab
        }

        let lowered = trimmed.lowercased()
        if lowered == "beyondcraft://newtab" || lowered == "about:blank" {
            return .openNewTab
        }

        // Reject dangerous navigation schemes from omnibox input.
        if let colonIndex = lowered.firstIndex(of: ":") {
            let candidateScheme = String(lowered[..<colonIndex])
            if blockedSchemes.contains(candidateScheme) {
                return .blockedScheme(candidateScheme)
            }
        }

        // Support BeyondCraft search bangs (!g, !yt, !gh, !w, !ddg).
        if let bangURL = resolveBang(trimmed) {
            return .openURL(bangURL)
        }

        // Explicit http/https URL.
        if lowered.hasPrefix("http://") || lowered.hasPrefix("https://") {
            if let url = URL(string: trimmed), url.host != nil {
                return .openURL(url)
            }
        }

        // Bare domain or localhost detection without spaces.
        if !trimmed.contains(" "), looksLikeHost(trimmed) {
            let prefix = lowered.hasPrefix("localhost") || lowered.hasPrefix("127.0.0.1")
                ? "http://"
                : "https://"
            if let url = URL(string: prefix + trimmed), url.host != nil {
                return .openURL(url)
            }
        }

        if let searchURL = defaultEngine.searchURL(for: trimmed) {
            return .openURL(searchURL)
        }
        return .openNewTab
    }

    static func displayHost(for url: URL?) -> String {
        guard let url else { return "" }
        if let host = url.host, !host.isEmpty {
            if host.hasPrefix("www.") {
                return String(host.dropFirst(4))
            }
            return host
        }
        return url.absoluteString
    }

    private static func resolveBang(_ input: String) -> URL? {
        guard input.hasPrefix("!") else { return nil }
        let parts = input.split(separator: " ", maxSplits: 1, omittingEmptySubsequences: true)
        guard parts.count == 2 else { return nil }
        let bang = parts[0].lowercased()
        let query = String(parts[1]).trimmingCharacters(in: .whitespacesAndNewlines)
        guard !query.isEmpty else { return nil }
        let encoded = query.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? query

        switch bang {
        case "!g":
            return URL(string: "https://www.google.com/search?q=\(encoded)")
        case "!yt":
            return URL(string: "https://www.youtube.com/results?search_query=\(encoded)")
        case "!gh":
            return URL(string: "https://github.com/search?q=\(encoded)")
        case "!w":
            return URL(string: "https://en.wikipedia.org/wiki/Special:Search?search=\(encoded)")
        case "!ddg":
            return URL(string: "https://duckduckgo.com/?q=\(encoded)")
        case "!b":
            return URL(string: "https://search.brave.com/search?q=\(encoded)")
        default:
            return nil
        }
    }

    private static func looksLikeHost(_ text: String) -> Bool {
        let lower = text.lowercased()
        if lower.hasPrefix("localhost") || lower.hasPrefix("127.0.0.1") {
            return true
        }
        guard text.contains(".") else { return false }
        let hostPart = text.split(separator: "/", maxSplits: 1).first.map(String.init) ?? text
        let hostWithoutPort = hostPart.split(separator: ":", maxSplits: 1).first.map(String.init) ?? hostPart
        guard !hostWithoutPort.hasPrefix("."), !hostWithoutPort.hasSuffix(".") else { return false }
        let labels = hostWithoutPort.split(separator: ".")
        guard labels.count >= 2, let tld = labels.last, tld.count >= 2, tld.count <= 24 else {
            return false
        }
        return tld.allSatisfy { $0.isLetter || $0.isNumber }
    }
}
