// File: apps/beyondcraft-ios/Sources/Views/NewTabView.swift

import SwiftUI

struct NewTabView: View {
    @ObservedObject var tabManager: TabManager
    @ObservedObject var storage: BrowserStorage
    let palette: BeyondPalette
    let onOpenBookmarks: () -> Void
    let onOpenHistory: () -> Void
    let onOpenSettings: () -> Void

    @State private var query: String = ""
    @FocusState private var searchFocused: Bool

    private let gridColumns = [
        GridItem(.flexible(), spacing: 10),
        GridItem(.flexible(), spacing: 10)
    ]

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                Spacer(minLength: 28)

                // Crisp Monochrome Industrial Wordmark + Active Engine Badge
                HStack(alignment: .firstTextBaseline) {
                    Text(tabManager.isPrivateMode ? "Private Tab" : "BeyondCraft")
                        .font(.system(size: 22, weight: .semibold))
                        .foregroundColor(palette.foreground)

                    Spacer()

                    Text(storage.settings.searchEngine.shortLabel)
                        .font(.system(size: 11, weight: .medium, design: .monospaced))
                        .foregroundColor(tabManager.isPrivateMode ? palette.privateAccent : palette.muted)
                        .padding(.horizontal, 8)
                        .padding(.vertical, 3)
                        .background(palette.surface)
                        .overlay(
                            RoundedRectangle(cornerRadius: 4)
                                .stroke(palette.border, lineWidth: 1)
                        )
                        .cornerRadius(4)
                }

                // Focused Search / URL Bar
                HStack(spacing: 10) {
                    Image(systemName: "magnifyingglass")
                        .font(.system(size: 14, weight: .medium))
                        .foregroundColor(palette.muted)

                    TextField(
                        "Search \(storage.settings.searchEngine.displayName) or enter URL (!yt, !gh, !ddg)",
                        text: $query
                    )
                    .font(.system(size: 15))
                    .foregroundColor(palette.foreground)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled(true)
                    .keyboardType(.webSearch)
                    .submitLabel(.go)
                    .focused($searchFocused)
                    .onSubmit {
                        submitSearch()
                    }

                    if !query.isEmpty {
                        Button(action: { query = "" }) {
                            Image(systemName: "xmark.circle.fill")
                                .font(.system(size: 15))
                                .foregroundColor(palette.muted)
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.horizontal, 14)
                .frame(height: 46)
                .background(palette.surface)
                .overlay(
                    RoundedRectangle(cornerRadius: 8)
                        .stroke(searchFocused ? palette.foreground.opacity(0.6) : palette.border, lineWidth: 1)
                )
                .cornerRadius(8)

                if tabManager.isPrivateMode {
                    HStack(spacing: 8) {
                        Image(systemName: "eye.slash")
                            .font(.system(size: 12))
                            .foregroundColor(palette.privateAccent)
                        Text("Private mode uses non-persistent storage. History and cookies are never saved.")
                            .font(.system(size: 12))
                            .foregroundColor(palette.muted)
                    }
                    .padding(10)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .background(palette.surface)
                    .overlay(
                        RoundedRectangle(cornerRadius: 6)
                            .stroke(palette.border, lineWidth: 1)
                    )
                    .cornerRadius(6)
                }

                // Quick Access Grid with Authentic Minimal Vector Brand Marks
                LazyVGrid(columns: gridColumns, spacing: 10) {
                    ForEach(QuickAccessSite.defaults) { site in
                        Button(action: {
                            if let url = URL(string: site.urlString) {
                                tabManager.navigateActiveTab(url: url)
                            }
                        }) {
                            HStack(spacing: 10) {
                                BrandBadgeView(brandKey: site.brandKey, palette: palette)

                                VStack(alignment: .leading, spacing: 2) {
                                    Text(site.title)
                                        .font(.system(size: 13, weight: .semibold))
                                        .foregroundColor(palette.foreground)
                                        .lineLimit(1)

                                    Text(site.hostLabel)
                                        .font(.system(size: 11, design: .monospaced))
                                        .foregroundColor(palette.muted)
                                        .lineLimit(1)
                                }
                                Spacer(minLength: 0)
                            }
                            .padding(.horizontal, 12)
                            .padding(.vertical, 11)
                            .background(palette.surface)
                            .overlay(
                                RoundedRectangle(cornerRadius: 8)
                                    .stroke(palette.border, lineWidth: 1)
                            )
                            .cornerRadius(8)
                        }
                        .buttonStyle(.plain)
                    }
                }

                // User Bookmarks Shortcuts (up to 4 pinned quick rows when present)
                if !storage.bookmarks.isEmpty {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("BOOKMARKS")
                            .font(.system(size: 10, weight: .semibold, design: .monospaced))
                            .foregroundColor(palette.muted)

                        LazyVGrid(columns: gridColumns, spacing: 8) {
                            ForEach(storage.bookmarks.prefix(4)) { item in
                                Button(action: {
                                    if let url = URL(string: item.url) {
                                        tabManager.navigateActiveTab(url: url)
                                    }
                                }) {
                                    HStack(spacing: 8) {
                                        Image(systemName: "star.fill")
                                            .font(.system(size: 11))
                                            .foregroundColor(palette.muted)
                                        Text(item.title)
                                            .font(.system(size: 12, weight: .medium))
                                            .foregroundColor(palette.foreground)
                                            .lineLimit(1)
                                        Spacer(minLength: 0)
                                    }
                                    .padding(.horizontal, 10)
                                    .padding(.vertical, 9)
                                    .background(palette.surface)
                                    .overlay(
                                        RoundedRectangle(cornerRadius: 6)
                                            .stroke(palette.border, lineWidth: 1)
                                    )
                                    .cornerRadius(6)
                                }
                                .buttonStyle(.plain)
                            }
                        }
                    }
                }

                // Minimal Footer Navigation Links
                HStack(spacing: 18) {
                    Spacer()
                    footerLink("Bookmarks", action: onOpenBookmarks)
                    footerLink("History", action: onOpenHistory)
                    footerLink("Settings", action: onOpenSettings)
                    Spacer()
                }
                .padding(.top, 6)
            }
            .padding(.horizontal, 18)
            .padding(.bottom, 24)
        }
        .background(palette.background)
        .scrollDismissesKeyboard(.interactively)
    }

    private func footerLink(_ title: String, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Text(title)
                .font(.system(size: 12, weight: .medium, design: .monospaced))
                .foregroundColor(palette.muted)
        }
        .buttonStyle(.plain)
    }

    private func submitSearch() {
        let trimmed = query.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return }
        searchFocused = false
        tabManager.navigateActiveTab(input: trimmed)
        query = ""
    }
}

private struct BrandBadgeView: View {
    let brandKey: String
    let palette: BeyondPalette

    var body: some View {
        ZStack {
            RoundedRectangle(cornerRadius: 6)
                .fill(badgeBackground)
                .frame(width: 28, height: 28)
                .overlay(
                    RoundedRectangle(cornerRadius: 6)
                        .stroke(palette.border, lineWidth: 1)
                )

            switch brandKey {
            case "google":
                Text("G")
                    .font(.system(size: 14, weight: .bold))
                    .foregroundColor(Color(red: 0.259, green: 0.522, blue: 0.957))
            case "github":
                Image(systemName: "chevron.left.forwardslash.chevron.right")
                    .font(.system(size: 11, weight: .bold))
                    .foregroundColor(palette.foreground)
            case "youtube":
                Image(systemName: "play.fill")
                    .font(.system(size: 11, weight: .bold))
                    .foregroundColor(Color(red: 0.937, green: 0.267, blue: 0.267))
            case "rust":
                Image(systemName: "gearshape.fill")
                    .font(.system(size: 12, weight: .bold))
                    .foregroundColor(Color(red: 0.976, green: 0.451, blue: 0.086))
            default:
                Image(systemName: "globe")
                    .font(.system(size: 12))
                    .foregroundColor(palette.muted)
            }
        }
    }

    private var badgeBackground: Color {
        palette.surfaceElevated
    }
}
