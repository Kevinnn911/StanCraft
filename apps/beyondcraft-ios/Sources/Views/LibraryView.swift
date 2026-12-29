// File: apps/beyondcraft-ios/Sources/Views/LibraryView.swift

import SwiftUI

enum LibrarySection: String, CaseIterable, Identifiable {
    case bookmarks
    case history

    var id: String { rawValue }

    var title: String {
        switch self {
        case .bookmarks: return "Bookmarks"
        case .history: return "History"
        }
    }
}

struct LibraryView: View {
    @ObservedObject var storage: BrowserStorage
    let palette: BeyondPalette
    @State var selectedSection: LibrarySection
    let onOpenURL: (URL) -> Void
    let onDismiss: () -> Void

    @State private var searchText: String = ""

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                Picker("Section", selection: $selectedSection) {
                    ForEach(LibrarySection.allCases) { section in
                        Text(section.title).tag(section)
                    }
                }
                .pickerStyle(.segmented)
                .padding(.horizontal, 16)
                .padding(.vertical, 10)
                .background(palette.surface)

                Divider().background(palette.border)

                if selectedSection == .bookmarks {
                    bookmarksList
                } else {
                    historyList
                }
            }
            .background(palette.background)
            .navigationTitle(selectedSection.title)
            .navigationBarTitleDisplayMode(.inline)
            .searchable(text: $searchText, prompt: "Filter \(selectedSection.title.lowercased())")
            .toolbar {
                ToolbarItem(placement: .navigationBarLeading) {
                    if selectedSection == .history && !storage.history.isEmpty {
                        Button("Clear") {
                            storage.clearHistory()
                        }
                        .foregroundColor(palette.danger)
                    }
                }
                ToolbarItem(placement: .navigationBarTrailing) {
                    Button("Done") {
                        onDismiss()
                    }
                    .fontWeight(.semibold)
                }
            }
        }
    }

    private var filteredBookmarks: [BookmarkItem] {
        let q = searchText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if q.isEmpty { return storage.bookmarks }
        return storage.bookmarks.filter {
            $0.title.lowercased().contains(q) || $0.url.lowercased().contains(q)
        }
    }

    private var filteredHistory: [HistoryItem] {
        let q = searchText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        if q.isEmpty { return storage.history }
        return storage.history.filter {
            $0.title.lowercased().contains(q) || $0.url.lowercased().contains(q)
        }
    }

    @ViewBuilder
    private var bookmarksList: some View {
        if filteredBookmarks.isEmpty {
            emptyState(
                icon: "star",
                title: "No Bookmarks",
                subtitle: "Open any webpage and use the menu to save a bookmark."
            )
        } else {
            List {
                ForEach(filteredBookmarks) { item in
                    Button(action: {
                        if let url = URL(string: item.url) {
                            onOpenURL(url)
                            onDismiss()
                        }
                    }) {
                        VStack(alignment: .leading, spacing: 3) {
                            Text(item.title)
                                .font(.system(size: 14, weight: .medium))
                                .foregroundColor(palette.foreground)
                                .lineLimit(1)
                            Text(item.url)
                                .font(.system(size: 11, design: .monospaced))
                                .foregroundColor(palette.muted)
                                .lineLimit(1)
                        }
                    }
                    .swipeActions(edge: .trailing) {
                        Button(role: .destructive) {
                            storage.removeBookmark(id: item.id)
                        } label: {
                            Label("Delete", systemImage: "trash")
                        }
                    }
                }
            }
            .listStyle(.plain)
        }
    }

    @ViewBuilder
    private var historyList: some View {
        if filteredHistory.isEmpty {
            emptyState(
                icon: "clock",
                title: "No History",
                subtitle: "Visited standard tabs appear here. Private tabs are never recorded."
            )
        } else {
            List {
                ForEach(filteredHistory) { item in
                    Button(action: {
                        if let url = URL(string: item.url) {
                            onOpenURL(url)
                            onDismiss()
                        }
                    }) {
                        VStack(alignment: .leading, spacing: 3) {
                            Text(item.title)
                                .font(.system(size: 14, weight: .medium))
                                .foregroundColor(palette.foreground)
                                .lineLimit(1)
                            Text(item.url)
                                .font(.system(size: 11, design: .monospaced))
                                .foregroundColor(palette.muted)
                                .lineLimit(1)
                        }
                    }
                    .swipeActions(edge: .trailing) {
                        Button(role: .destructive) {
                            storage.removeHistory(id: item.id)
                        } label: {
                            Label("Delete", systemImage: "trash")
                        }
                    }
                }
            }
            .listStyle(.plain)
        }
    }

    private func emptyState(icon: String, title: String, subtitle: String) -> some View {
        VStack(spacing: 10) {
            Spacer()
            Image(systemName: icon)
                .font(.system(size: 28))
                .foregroundColor(palette.muted)
            Text(title)
                .font(.system(size: 16, weight: .semibold))
                .foregroundColor(palette.foreground)
            Text(subtitle)
                .font(.system(size: 13))
                .foregroundColor(palette.muted)
                .multilineTextAlignment(.center)
                .padding(.horizontal, 32)
            Spacer()
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}
