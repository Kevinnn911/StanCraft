// File: apps/beyondcraft-ios/Sources/Views/AddressToolbarView.swift

import SwiftUI

struct AddressToolbarView: View {
    @ObservedObject var tab: BrowserTab
    @ObservedObject var tabManager: TabManager
    @ObservedObject var storage: BrowserStorage
    let palette: BeyondPalette
    let isBottom: Bool
    let onOpenTabs: () -> Void
    let onOpenBookmarks: () -> Void
    let onOpenHistory: () -> Void
    let onOpenSettings: () -> Void
    let onShareCurrentPage: () -> Void

    @State private var isEditing: Bool = false
    @State private var draftInput: String = ""
    @FocusState private var fieldFocused: Bool

    var body: some View {
        VStack(spacing: 0) {
            if isBottom && isEditing {
                suggestionsPanel
            }

            if isBottom {
                progressStrip
                Divider().background(palette.border)
            }

            VStack(spacing: 8) {
                omniboxRow
                if !isEditing {
                    actionBarRow
                }
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background(palette.surface)

            if !isBottom {
                progressStrip
                Divider().background(palette.border)
                if isEditing {
                    suggestionsPanel
                }
            }
        }
    }

    private var progressStrip: some View {
        GeometryReader { geo in
            if tab.isLoading && tab.estimatedProgress > 0.01 && tab.estimatedProgress < 1.0 {
                Rectangle()
                    .fill(tab.isPrivate ? palette.privateAccent : palette.foreground)
                    .frame(width: geo.size.width * CGFloat(tab.estimatedProgress), height: 2)
            } else {
                Color.clear.frame(height: 2)
            }
        }
        .frame(height: 2)
    }

    private var omniboxRow: some View {
        HStack(spacing: 8) {
            if isEditing {
                HStack(spacing: 8) {
                    Image(systemName: "magnifyingglass")
                        .font(.system(size: 13))
                        .foregroundColor(palette.muted)

                    TextField(
                        "Search \(storage.settings.searchEngine.displayName) or URL",
                        text: $draftInput
                    )
                    .font(.system(size: 14))
                    .foregroundColor(palette.foreground)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled(true)
                    .keyboardType(.webSearch)
                    .submitLabel(.go)
                    .focused($fieldFocused)
                    .onSubmit {
                        submitOmnibox()
                    }

                    if !draftInput.isEmpty {
                        Button(action: { draftInput = "" }) {
                            Image(systemName: "xmark.circle.fill")
                                .font(.system(size: 14))
                                .foregroundColor(palette.muted)
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.horizontal, 10)
                .frame(height: 38)
                .background(palette.background)
                .overlay(
                    RoundedRectangle(cornerRadius: 8)
                        .stroke(palette.foreground.opacity(0.65), lineWidth: 1)
                )
                .cornerRadius(8)

                Button("Cancel") {
                    cancelEditing()
                }
                .font(.system(size: 13, weight: .medium))
                .foregroundColor(palette.muted)
                .buttonStyle(.plain)
            } else {
                // Shield quick toggle pill
                Button(action: {
                    tabManager.toggleShieldForActiveTab()
                }) {
                    Image(systemName: tabManager.activeTabShieldActive ? "shield.fill" : "shield.slash")
                        .font(.system(size: 14, weight: .medium))
                        .foregroundColor(
                            tabManager.activeTabShieldActive ? palette.shieldGreen : palette.muted
                        )
                        .frame(width: 34, height: 38)
                        .background(palette.background)
                        .overlay(
                            RoundedRectangle(cornerRadius: 8)
                                .stroke(palette.border, lineWidth: 1)
                        )
                        .cornerRadius(8)
                }
                .buttonStyle(.plain)
                .accessibilityLabel("Beyonder Shield")

                // Tap-to-edit address bar display
                Button(action: {
                    beginEditing()
                }) {
                    HStack(spacing: 6) {
                        if tab.isPrivate {
                            Image(systemName: "eye.slash")
                                .font(.system(size: 11))
                                .foregroundColor(palette.privateAccent)
                        } else if tab.isSecure {
                            Image(systemName: "lock.fill")
                                .font(.system(size: 11))
                                .foregroundColor(palette.muted)
                        } else {
                            Image(systemName: "magnifyingglass")
                                .font(.system(size: 12))
                                .foregroundColor(palette.muted)
                        }

                        Text(tab.isNewTab ? "Search \(storage.settings.searchEngine.displayName) or URL" : tab.displayHost)
                            .font(.system(size: 14, weight: tab.isNewTab ? .regular : .medium))
                            .foregroundColor(tab.isNewTab ? palette.muted : palette.foreground)
                            .lineLimit(1)

                        Spacer(minLength: 0)
                    }
                    .padding(.horizontal, 10)
                    .frame(height: 38)
                    .background(palette.background)
                    .overlay(
                        RoundedRectangle(cornerRadius: 8)
                            .stroke(tab.isPrivate ? palette.privateAccent.opacity(0.6) : palette.border, lineWidth: 1)
                    )
                    .cornerRadius(8)
                }
                .buttonStyle(.plain)

                // Reload / Stop button when viewing a page
                if !tab.isNewTab {
                    Button(action: {
                        tab.reloadOrStop()
                    }) {
                        Image(systemName: tab.isLoading ? "xmark" : "arrow.clockwise")
                            .font(.system(size: 14, weight: .medium))
                            .foregroundColor(palette.foreground)
                            .frame(width: 34, height: 38)
                            .background(palette.background)
                            .overlay(
                                RoundedRectangle(cornerRadius: 8)
                                    .stroke(palette.border, lineWidth: 1)
                            )
                            .cornerRadius(8)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(tab.isLoading ? "Stop" : "Reload")
                }
            }
        }
    }

    private var actionBarRow: some View {
        HStack {
            navButton("chevron.left", enabled: tab.canGoBack) {
                tab.goBack()
            }

            Spacer()

            navButton("chevron.right", enabled: tab.canGoForward) {
                tab.goForward()
            }

            Spacer()

            Button(action: {
                tabManager.openNewTab(url: nil, isPrivate: tabManager.isPrivateMode, select: true)
            }) {
                Image(systemName: "plus")
                    .font(.system(size: 17, weight: .medium))
                    .foregroundColor(palette.foreground)
                    .frame(width: 40, height: 32)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("New Tab")

            Spacer()

            // Tab Switcher Counter Pill
            Button(action: onOpenTabs) {
                ZStack {
                    RoundedRectangle(cornerRadius: 5)
                        .stroke(tab.isPrivate ? palette.privateAccent : palette.foreground, lineWidth: 1.5)
                        .frame(width: 22, height: 22)
                    Text("\(tabManager.visibleTabs.count)")
                        .font(.system(size: 11, weight: .bold, design: .monospaced))
                        .foregroundColor(tab.isPrivate ? palette.privateAccent : palette.foreground)
                }
                .frame(width: 40, height: 32)
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Tabs")

            Spacer()

            // Clean Action Menu (Bookmark, Find, Desktop Mode, Share, Library, Settings)
            Menu {
                if let urlString = tab.url?.absoluteString {
                    let bookmarked = storage.isBookmarked(url: urlString)
                    Button(action: {
                        storage.toggleBookmark(title: tab.title, url: urlString)
                        tabManager.showToast(bookmarked ? "Removed bookmark" : "Saved to Bookmarks")
                    }) {
                        Label(
                            bookmarked ? "Remove Bookmark" : "Add Bookmark",
                            systemImage: bookmarked ? "star.fill" : "star"
                        )
                    }

                    Button(action: {
                        tab.presentFindInPage()
                    }) {
                        Label("Find in Page", systemImage: "doc.text.magnifyingglass")
                    }

                    Button(action: {
                        tab.toggleDesktopMode()
                        tabManager.showToast(tab.desktopMode ? "Desktop site requested" : "Mobile site requested")
                    }) {
                        Label(
                            tab.desktopMode ? "Request Mobile Site" : "Request Desktop Site",
                            systemImage: tab.desktopMode ? "iphone" : "desktopcomputer"
                        )
                    }

                    Button(action: onShareCurrentPage) {
                        Label("Share Page", systemImage: "square.and.arrow.up")
                    }

                    Divider()
                }

                Button(action: onOpenBookmarks) {
                    Label("Bookmarks", systemImage: "book")
                }

                Button(action: onOpenHistory) {
                    Label("History", systemImage: "clock")
                }

                Button(action: {
                    tabManager.setPrivateMode(!tabManager.isPrivateMode)
                }) {
                    Label(
                        tabManager.isPrivateMode ? "Switch to Standard Tabs" : "Switch to Private Mode",
                        systemImage: "eye.slash"
                    )
                }

                Divider()

                Button(action: onOpenSettings) {
                    Label("Settings", systemImage: "gearshape")
                }
            } label: {
                Image(systemName: "ellipsis")
                    .font(.system(size: 16, weight: .semibold))
                    .foregroundColor(palette.foreground)
                    .frame(width: 40, height: 32)
            }
            .accessibilityLabel("Menu")
        }
    }

    @ViewBuilder
    private var suggestionsPanel: some View {
        let matches = storage.suggestions(for: draftInput, limit: 5)
        if !matches.isEmpty {
            VStack(spacing: 0) {
                Divider().background(palette.border)
                ForEach(matches) { item in
                    Button(action: {
                        selectSuggestion(item)
                    }) {
                        HStack(spacing: 10) {
                            Image(systemName: item.sourceLabel == "bookmark" ? "star.fill" : "clock")
                                .font(.system(size: 12))
                                .foregroundColor(palette.muted)

                            VStack(alignment: .leading, spacing: 2) {
                                Text(item.title)
                                    .font(.system(size: 13, weight: .medium))
                                    .foregroundColor(palette.foreground)
                                    .lineLimit(1)

                                Text(item.urlString)
                                    .font(.system(size: 11, design: .monospaced))
                                    .foregroundColor(palette.muted)
                                    .lineLimit(1)
                            }
                            Spacer(minLength: 0)
                        }
                        .padding(.horizontal, 14)
                        .padding(.vertical, 9)
                        .background(palette.surface)
                    }
                    .buttonStyle(.plain)
                    Divider().background(palette.border)
                }
            }
        }
    }

    private func navButton(_ icon: String, enabled: Bool, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            Image(systemName: icon)
                .font(.system(size: 16, weight: .medium))
                .foregroundColor(enabled ? palette.foreground : palette.muted.opacity(0.35))
                .frame(width: 40, height: 32)
        }
        .disabled(!enabled)
        .buttonStyle(.plain)
    }

    private func beginEditing() {
        draftInput = tab.url?.absoluteString ?? ""
        isEditing = true
        fieldFocused = true
    }

    private func cancelEditing() {
        fieldFocused = false
        isEditing = false
    }

    private func submitOmnibox() {
        let value = draftInput.trimmingCharacters(in: .whitespacesAndNewlines)
        fieldFocused = false
        isEditing = false
        if !value.isEmpty {
            tabManager.navigateActiveTab(input: value)
        }
    }

    private func selectSuggestion(_ item: OmniboxSuggestion) {
        fieldFocused = false
        isEditing = false
        if let url = URL(string: item.urlString) {
            tabManager.navigateActiveTab(url: url)
        }
    }
}
