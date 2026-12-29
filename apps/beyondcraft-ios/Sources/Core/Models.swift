// File: apps/beyondcraft-ios/Sources/Core/Models.swift

import Foundation
import SwiftUI

enum SearchEngine: String, Codable, CaseIterable, Identifiable {
    case google
    case duckduckgo
    case brave
    case bing

    var id: String { rawValue }

    var displayName: String {
        switch self {
        case .google: return "Google"
        case .duckduckgo: return "DuckDuckGo"
        case .brave: return "Brave"
        case .bing: return "Bing"
        }
    }

    var shortLabel: String {
        switch self {
        case .google: return "GOOGLE"
        case .duckduckgo: return "DDG"
        case .brave: return "BRAVE"
        case .bing: return "BING"
        }
    }

    func searchURL(for query: String) -> URL? {
        let encoded = query.addingPercentEncoding(withAllowedCharacters: .urlQueryAllowed) ?? query
        let urlString: String
        switch self {
        case .google:
            urlString = "https://www.google.com/search?q=\(encoded)"
        case .duckduckgo:
            urlString = "https://duckduckgo.com/?q=\(encoded)"
        case .brave:
            urlString = "https://search.brave.com/search?q=\(encoded)"
        case .bing:
            urlString = "https://www.bing.com/search?q=\(encoded)"
        }
        return URL(string: urlString)
    }
}

enum ThemeMode: String, Codable, CaseIterable, Identifiable {
    case dark
    case light
    case system

    var id: String { rawValue }

    var displayName: String {
        switch self {
        case .dark: return "Dark"
        case .light: return "Light"
        case .system: return "System"
        }
    }

    var preferredColorScheme: ColorScheme? {
        switch self {
        case .dark: return .dark
        case .light: return .light
        case .system: return nil
        }
    }
}

enum ToolbarPosition: String, Codable, CaseIterable, Identifiable {
    case bottom
    case top

    var id: String { rawValue }

    var displayName: String {
        switch self {
        case .bottom: return "Bottom (One-Handed)"
        case .top: return "Top (Classic)"
        }
    }
}

struct BrowserSettings: Codable, Equatable {
    var searchEngine: SearchEngine = .google
    var themeMode: ThemeMode = .dark
    var toolbarPosition: ToolbarPosition = .bottom
    var shieldEnabled: Bool = true
    var blockPopups: Bool = true
    var allowlistedHosts: [String] = []
}

struct BookmarkItem: Codable, Identifiable, Equatable {
    let id: UUID
    var title: String
    var url: String
    var createdAt: Date

    init(id: UUID = UUID(), title: String, url: String, createdAt: Date = Date()) {
        self.id = id
        self.title = title
        self.url = url
        self.createdAt = createdAt
    }

    var host: String {
        URL(string: url)?.host ?? url
    }
}

struct HistoryItem: Codable, Identifiable, Equatable {
    let id: UUID
    var title: String
    var url: String
    var visitedAt: Date

    init(id: UUID = UUID(), title: String, url: String, visitedAt: Date = Date()) {
        self.id = id
        self.title = title
        self.url = url
        self.visitedAt = visitedAt
    }

    var host: String {
        URL(string: url)?.host ?? url
    }
}

struct QuickAccessSite: Identifiable, Equatable {
    let id: String
    let title: String
    let hostLabel: String
    let urlString: String
    let brandKey: String

    static let defaults: [QuickAccessSite] = [
        QuickAccessSite(
            id: "google",
            title: "Google",
            hostLabel: "www.google.com",
            urlString: "https://www.google.com",
            brandKey: "google"
        ),
        QuickAccessSite(
            id: "github",
            title: "GitHub",
            hostLabel: "github.com",
            urlString: "https://github.com",
            brandKey: "github"
        ),
        QuickAccessSite(
            id: "youtube",
            title: "YouTube",
            hostLabel: "www.youtube.com",
            urlString: "https://www.youtube.com",
            brandKey: "youtube"
        ),
        QuickAccessSite(
            id: "rust",
            title: "Rust Docs",
            hostLabel: "doc.rust-lang.org",
            urlString: "https://doc.rust-lang.org",
            brandKey: "rust"
        )
    ]
}

struct OmniboxSuggestion: Identifiable, Equatable {
    let id: String
    let title: String
    let urlString: String
    let sourceLabel: String
}
