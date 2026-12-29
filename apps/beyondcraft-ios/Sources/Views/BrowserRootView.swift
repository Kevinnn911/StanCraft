// File: apps/beyondcraft-ios/Sources/Views/BrowserRootView.swift

import SwiftUI
import UIKit

enum BeyondCraftConstants {
    static let cloudflareDoHProfileURL = URL(
        string: "https://github.com/Kevinnn911/StanCraft/releases/download/ios-latest/Cloudflare-DoH-iOS.mobileconfig"
    )
}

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
            ZStack {
                WebViewContainer(tab: tab, tabManager: tabManager)
                    .ignoresSafeArea(.container, edges: [])

                if let error = tab.loadError {
                    PageLoadErrorView(
                        error: error,
                        tab: tab,
                        tabManager: tabManager,
                        palette: palette
                    )
                }
            }
        }
    }
}

private struct PageLoadErrorView: View {
    let error: TabLoadError
    @ObservedObject var tab: BrowserTab
    @ObservedObject var tabManager: TabManager
    let palette: BeyondPalette

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 14) {
                Spacer(minLength: 32)

                HStack(spacing: 10) {
                    Image(systemName: "wifi.exclamationmark")
                        .font(.system(size: 20, weight: .semibold))
                        .foregroundColor(palette.danger)
                    Text("Page Could Not Load")
                        .font(.system(size: 18, weight: .semibold))
                        .foregroundColor(palette.foreground)
                }

                if !error.failingURL.isEmpty {
                    Text(error.failingURL)
                        .font(.system(size: 12, design: .monospaced))
                        .foregroundColor(palette.muted)
                        .lineLimit(3)
                }

                VStack(alignment: .leading, spacing: 6) {
                    Text(error.message)
                        .font(.system(size: 13))
                        .foregroundColor(palette.foreground)

                    Text("Code \(error.code) (\(error.domain))")
                        .font(.system(size: 11, design: .monospaced))
                        .foregroundColor(palette.muted)
                }
                .padding(12)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(palette.surface)
                .overlay(
                    RoundedRectangle(cornerRadius: 8)
                        .stroke(palette.border, lineWidth: 1)
                )
                .cornerRadius(8)

                if error.isLikelyDNSOrNetworkBlock {
                    VStack(alignment: .leading, spacing: 8) {
                        Text("ISP DNS BLOCK DETECTED?")
                            .font(.system(size: 11, weight: .semibold, design: .monospaced))
                            .foregroundColor(palette.foreground)

                        Text(
                            "On Desktop, BeyondCraft uses Cloudflare 1.1.1.1 DoH automatically. On iOS, install the free native Cloudflare DoH DNS profile (not a VPN, zero speed loss) to open DNS-blocked websites."
                        )
                        .font(.system(size: 12))
                        .foregroundColor(palette.muted)

                        Button(action: {
                            if let profileURL = BeyondCraftConstants.cloudflareDoHProfileURL {
                                UIApplication.shared.open(profileURL, options: [:], completionHandler: nil)
                            }
                        }) {
                            HStack(spacing: 8) {
                                Image(systemName: "network")
                                    .font(.system(size: 13, weight: .semibold))
                                Text("Install Cloudflare 1.1.1.1 DoH Profile (Safari)")
                                    .font(.system(size: 13, weight: .semibold))
                            }
                            .foregroundColor(palette.accentForeground)
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 10)
                            .background(palette.accent)
                            .cornerRadius(6)
                        }
                        .buttonStyle(.plain)
                    }
                    .padding(12)
                    .background(palette.surface)
                    .overlay(
                        RoundedRectangle(cornerRadius: 8)
                            .stroke(palette.border, lineWidth: 1)
                    )
                    .cornerRadius(8)
                }

                HStack(spacing: 10) {
                    Button(action: {
                        tab.reloadOrStop()
                    }) {
                        Text("Try Again")
                            .font(.system(size: 13, weight: .semibold))
                            .foregroundColor(palette.accentForeground)
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 10)
                            .background(palette.accent)
                            .cornerRadius(6)
                    }
                    .buttonStyle(.plain)

                    if tabManager.activeTabShieldActive {
                        Button(action: {
                            tabManager.toggleShieldForActiveTab()
                        }) {
                            Text("Pause Shield & Retry")
                                .font(.system(size: 13, weight: .medium))
                                .foregroundColor(palette.foreground)
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 10)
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

                Button(action: {
                    tab.resetToNewTab()
                }) {
                    Text("Back to New Tab")
                        .font(.system(size: 12, weight: .medium, design: .monospaced))
                        .foregroundColor(palette.muted)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 8)
                }
                .buttonStyle(.plain)
            }
            .padding(.horizontal, 18)
            .padding(.bottom, 24)
        }
        .background(palette.background)
    }
}
