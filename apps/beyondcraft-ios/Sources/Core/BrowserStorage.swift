// File: apps/beyondcraft-ios/Sources/Core/BrowserStorage.swift

import Foundation

@MainActor
final class BrowserStorage: ObservableObject {
    @Published var settings: BrowserSettings
    @Published var bookmarks: [BookmarkItem]
    @Published var history: [HistoryItem]

    private let baseDirectory: URL
    private let encoder: JSONEncoder
    private let decoder: JSONDecoder

    private static let maxHistoryItems = 400

    init() {
        let fm = FileManager.default
        let appSupport = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? fm.temporaryDirectory
        let dir = appSupport.appendingPathComponent("BeyondCraft", isDirectory: true)
        try? fm.createDirectory(at: dir, withIntermediateDirectories: true)
        self.baseDirectory = dir

        let enc = JSONEncoder()
        enc.dateEncodingStrategy = .iso8601
        self.encoder = enc

        let dec = JSONDecoder()
        dec.dateDecodingStrategy = .iso8601
        self.decoder = dec

        self.settings = Self.load(
            BrowserSettings.self,
            from: dir.appendingPathComponent("settings.json"),
            decoder: dec
        ) ?? BrowserSettings()

        self.bookmarks = Self.load(
            [BookmarkItem].self,
            from: dir.appendingPathComponent("bookmarks.json"),
            decoder: dec
        ) ?? []

        self.history = Self.load(
            [HistoryItem].self,
            from: dir.appendingPathComponent("history.json"),
            decoder: dec
        ) ?? []
    }

    func saveSettings() {
        persist(settings, to: baseDirectory.appendingPathComponent("settings.json"))
    }

    func isBookmarked(url: String) -> Bool {
        let normalized = Self.normalizeURLString(url)
        return bookmarks.contains { Self.normalizeURLString($0.url) == normalized }
    }

    func toggleBookmark(title: String, url: String) {
        let normalized = Self.normalizeURLString(url)
        if let idx = bookmarks.firstIndex(where: { Self.normalizeURLString($0.url) == normalized }) {
            bookmarks.remove(at: idx)
        } else {
            let cleanTitle = title.trimmingCharacters(in: .whitespacesAndNewlines)
            let display = cleanTitle.isEmpty ? (URL(string: url)?.host ?? url) : cleanTitle
            bookmarks.insert(BookmarkItem(title: display, url: url), at: 0)
        }
        persist(bookmarks, to: baseDirectory.appendingPathComponent("bookmarks.json"))
    }

    func removeBookmark(id: UUID) {
        bookmarks.removeAll { $0.id == id }
        persist(bookmarks, to: baseDirectory.appendingPathComponent("bookmarks.json"))
    }

    func recordHistory(title: String, url: String) {
        guard url.hasPrefix("http://") || url.hasPrefix("https://") else { return }
        let cleanTitle = title.trimmingCharacters(in: .whitespacesAndNewlines)
        let display = cleanTitle.isEmpty ? (URL(string: url)?.host ?? url) : cleanTitle
        history.removeAll { $0.url == url }
        history.insert(HistoryItem(title: display, url: url, visitedAt: Date()), at: 0)
        if history.count > Self.maxHistoryItems {
            history = Array(history.prefix(Self.maxHistoryItems))
        }
        persist(history, to: baseDirectory.appendingPathComponent("history.json"))
    }

    func removeHistory(id: UUID) {
        history.removeAll { $0.id == id }
        persist(history, to: baseDirectory.appendingPathComponent("history.json"))
    }

    func clearHistory() {
        history.removeAll()
        persist(history, to: baseDirectory.appendingPathComponent("history.json"))
    }

    func toggleAllowlist(host rawHost: String) {
        let host = rawHost.lowercased().trimmingCharacters(in: .whitespacesAndNewlines)
        guard !host.isEmpty else { return }
        if let idx = settings.allowlistedHosts.firstIndex(of: host) {
            settings.allowlistedHosts.remove(at: idx)
        } else {
            settings.allowlistedHosts.append(host)
            settings.allowlistedHosts.sort()
        }
        saveSettings()
    }

    func isAllowlisted(host rawHost: String?) -> Bool {
        guard let rawHost else { return false }
        let host = rawHost.lowercased()
        return settings.allowlistedHosts.contains { allowed in
            host == allowed || host.hasSuffix("." + allowed)
        }
    }

    func suggestions(for query: String, limit: Int = 6) -> [OmniboxSuggestion] {
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        guard !trimmed.isEmpty else { return [] }

        var results: [OmniboxSuggestion] = []
        var seen: Set<String> = []

        for bm in bookmarks {
            if bm.title.lowercased().contains(trimmed) || bm.url.lowercased().contains(trimmed) {
                let key = Self.normalizeURLString(bm.url)
                if seen.insert(key).inserted {
                    results.append(
                        OmniboxSuggestion(
                            id: "bm-\(bm.id.uuidString)",
                            title: bm.title,
                            urlString: bm.url,
                            sourceLabel: "bookmark"
                        )
                    )
                }
            }
            if results.count >= limit { return results }
        }

        for item in history {
            if item.title.lowercased().contains(trimmed) || item.url.lowercased().contains(trimmed) {
                let key = Self.normalizeURLString(item.url)
                if seen.insert(key).inserted {
                    results.append(
                        OmniboxSuggestion(
                            id: "hi-\(item.id.uuidString)",
                            title: item.title,
                            urlString: item.url,
                            sourceLabel: "history"
                        )
                    )
                }
            }
            if results.count >= limit { return results }
        }

        return results
    }

    private static func normalizeURLString(_ raw: String) -> String {
        var value = raw.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        while value.hasSuffix("/") {
            value.removeLast()
        }
        return value
    }

    private static func load<T: Decodable>(_ type: T.Type, from url: URL, decoder: JSONDecoder) -> T? {
        guard let data = try? Data(contentsOf: url) else { return nil }
        return try? decoder.decode(type, from: data)
    }

    private func persist<T: Encodable>(_ value: T, to url: URL) {
        guard let data = try? encoder.encode(value) else { return }
        try? data.write(to: url, options: .atomic)
    }
}
