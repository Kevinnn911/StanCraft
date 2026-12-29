// File: apps/beyondcraft-ios/Sources/Views/BrowserRootView.swift

import SwiftUI

struct BrowserRootView: View {
    @ObservedObject var tabManager: TabManager
    @ObservedObject var storage: BrowserStorage
    @ObservedObject var shield: ShieldEngine

    @Environment(\.colorScheme) private var systemColorScheme

    @State private var showTabSwitcher: Bool = false
    @State private var activeLibrarySection: LibrarySection?
    @State private var showSettings: Bool = false
    @State private var shareTarget: ShareTarget?

    private var effectiveScheme: ColorScheme {
        storage.settings.themeMode.preferredColorScheme ?? systemColorScheme
    }

    private var palette: BeyondPalette {
        BeyondPalette.resolve(for: effectiveScheme)
    }

    var body: some View {
        let currentTab = tabManager.activeTab
        let isBottomBar = storage.settings.toolbarPosition == .bottom

        ZStack(alignment: .top) {
            VStack(spacing: 0) {
                if !isBottomBar {
                    toolbar(for: currentTab, isBottom: false)
                }

                contentArea(for: currentTab)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)

                if isBottomBar {
                    toolbar(for: currentTab, isBottom: true)
                }
            }
            .background(palette.background.ignoresSafeArea())

            if let toast = tabManager.toastMessage {
                Text(toast)
                    .font(.system(size: 12, weight: .medium, design: .monospaced))
                    .foregroundColor(palette.foreground)
                    .padding(.horizontal, 14)
                    .padding(.vertical, 8)
                    .background(palette.surfaceElevated)
                    .overlay(
                        RoundedRectangle(cornerRadius: 6)
                            .stroke(palette.border, lineWidth: 1)
                    )
                    .cornerRadius(6)
                    .padding(.top, isBottomBar ? 12 : 104)
            }
        }
        .preferredColorScheme(storage.settings.themeMode.preferredColorScheme)
        .sheet(isPresented: $showTabSwitcher) {
            TabSwitcherView(tabManager: tabManager, palette: palette) {
                showTabSwitcher = false
            }
            .preferredColorScheme(storage.settings.themeMode.preferredColorScheme)
        }
        .sheet(item: $activeLibrarySection) { section in
            LibraryView(
                storage: storage,
                palette: palette,
                selectedSection: section,
                onOpenURL: { url in
                    tabManager.navigateActiveTab(url: url)
                },
                onDismiss: {
                    activeLibrarySection = nil
                }
            )
            .preferredColorScheme(storage.settings.themeMode.preferredColorScheme)
        }
        .sheet(isPresented: $showSettings) {
            SettingsView(
                tabManager: tabManager,
                storage: storage,
                shield: shield,
                palette: palette,
                onOpenURL: { url in
                    tabManager.navigateActiveTab(url: url)
                },
                onDismiss: {
                    showSettings = false
                }
            )
            .preferredColorScheme(storage.settings.themeMode.preferredColorScheme)
        }
        .sheet(item: $shareTarget) { target in
            ShareSheet(items: [target.url])
        }
    }

    @ViewBuilder
    private func contentArea(for tab: BrowserTab) -> some View {
        ActiveTabContentView(
            tab: tab,
            tabManager: tabManager,
            storage: storage,
            palette: palette,
            onOpenBookmarks: { activeLibrarySection = .bookmarks },
            onOpenHistory: { activeLibrarySection = .history },
            onOpenSettings: { showSettings = true }
        )
        .id(tab.id)
    }

    private func toolbar(for tab: BrowserTab, isBottom: Bool) -> some View {
        AddressToolbarView(
            tab: tab,
            tabManager: tabManager,
            storage: storage,
            palette: palette,
            isBottom: isBottom,
            onOpenTabs: { showTabSwitcher = true },
            onOpenBookmarks: { activeLibrarySection = .bookmarks },
            onOpenHistory: { activeLibrarySection = .history },
            onOpenSettings: { showSettings = true },
            onShareCurrentPage: {
                if let url = tab.url {
                    shareTarget = ShareTarget(url: url)
                }
            }
        )
    }
}

private struct ShareTarget: Identifiable {
    let id = UUID()
    let url: URL
}

private struct ActiveTabContentView: View {
    @ObservedObject var tab: BrowserTab
    @ObservedObject var tabManager: TabManager
    @ObservedObject var storage: BrowserStorage
    let palette: BeyondPalette
    let onOpenBookmarks: () -> Void
    let onOpenHistory: () -> Void
    let onOpenSettings: () -> Void

    var body: some View {
        if tab.isNewTab {
            NewTabView(
                tabManager: tabManager,
                storage: storage,
                palette: palette,
                onOpenBookmarks: onOpenBookmarks,
                onOpenHistory: onOpenHistory,
                onOpenSettings: onOpenSettings
            )
        } else {
            WebViewContainer(tab: tab, tabManager: tabManager)
                .ignoresSafeArea(.container, edges: [])
        }
    }
}
