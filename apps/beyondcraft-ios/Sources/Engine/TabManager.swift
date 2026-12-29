// File: apps/beyondcraft-ios/Sources/Engine/TabManager.swift

import Combine
import Foundation
import UIKit
import WebKit

@MainActor
final class TabManager: ObservableObject {
    let storage: BrowserStorage
    let shield: ShieldEngine

    @Published var tabs: [BrowserTab]
    @Published var activeTabID: UUID
    @Published var isPrivateMode: Bool = false
    @Published var toastMessage: String?

    private var cancellables: Set<AnyCancellable> = []
    private var toastTask: Task<Void, Never>?

    private static let maxLiveWebViews = 6

    init(storage: BrowserStorage? = nil, shield: ShieldEngine? = nil) {
        let resolvedStorage = storage ?? BrowserStorage()
        let resolvedShield = shield ?? ShieldEngine()
        self.storage = resolvedStorage
        self.shield = resolvedShield

        let initialTab = BrowserTab(isPrivate: false)
        self.tabs = [initialTab]
        self.activeTabID = initialTab.id

        // Reapply native content blocker rules to any already-mounted WebView once compiled.
        resolvedShield.$compiledRuleList
            .receive(on: RunLoop.main)
            .sink { [weak self] _ in
                self?.reapplyShieldToAllTabs()
            }
            .store(in: &cancellables)

        // Evict inactive background WKWebViews automatically under iOS memory pressure.
        NotificationCenter.default.publisher(for: UIApplication.didReceiveMemoryWarningNotification)
            .receive(on: RunLoop.main)
            .sink { [weak self] _ in
                self?.evictInactiveWebViews(keepCount: 1)
            }
            .store(in: &cancellables)
    }

    var activeTab: BrowserTab {
        if let match = tabs.first(where: { $0.id == activeTabID }) {
            return match
        }
        if let firstInMode = visibleTabs.first {
            activeTabID = firstInMode.id
            return firstInMode
        }
        let fresh = BrowserTab(isPrivate: isPrivateMode)
        tabs.append(fresh)
        activeTabID = fresh.id
        return fresh
    }

    var visibleTabs: [BrowserTab] {
        tabs.filter { $0.isPrivate == isPrivateMode }
    }

    var activeTabHostAllowlisted: Bool {
        storage.isAllowlisted(host: activeTab.url?.host)
    }

    var activeTabShieldActive: Bool {
        storage.settings.shieldEnabled && !activeTabHostAllowlisted
    }

    func setPrivateMode(_ enabled: Bool) {
        guard isPrivateMode != enabled else { return }
        isPrivateMode = enabled
        if let existing = tabs.first(where: { $0.isPrivate == enabled }) {
            activateTab(id: existing.id)
        } else {
            openNewTab(url: nil, isPrivate: enabled, select: true)
        }
    }

    @discardableResult
    func openNewTab(url: URL? = nil, isPrivate: Bool? = nil, select: Bool = true) -> BrowserTab {
        let targetPrivate = isPrivate ?? isPrivateMode
        let tab = BrowserTab(isPrivate: targetPrivate, initialURL: url)
        tabs.append(tab)
        if select {
            isPrivateMode = targetPrivate
            activeTabID = tab.id
            tab.lastActiveAt = Date()
        }
        if let url {
            let allowlisted = storage.isAllowlisted(host: url.host)
            tab.load(
                url: url,
                shieldEngine: shield,
                shieldEnabled: storage.settings.shieldEnabled,
                hostAllowlisted: allowlisted
            )
            evictInactiveWebViews(keepCount: Self.maxLiveWebViews)
        }
        return tab
    }

    func activateTab(id: UUID) {
        guard let tab = tabs.first(where: { $0.id == id }) else { return }
        isPrivateMode = tab.isPrivate
        activeTabID = tab.id
        tab.lastActiveAt = Date()
        evictInactiveWebViews(keepCount: Self.maxLiveWebViews)
    }

    func closeTab(id: UUID) {
        guard let idx = tabs.firstIndex(where: { $0.id == id }) else { return }
        let removed = tabs.remove(at: idx)
        removed.releaseWebViewForMemoryPressure()

        let remainingInMode = tabs.filter { $0.isPrivate == removed.isPrivate }
        if remainingInMode.isEmpty {
            let replacement = BrowserTab(isPrivate: removed.isPrivate)
            tabs.append(replacement)
            if activeTabID == id {
                activeTabID = replacement.id
            }
        } else if activeTabID == id {
            let fallback = remainingInMode.last ?? remainingInMode[0]
            activeTabID = fallback.id
            fallback.lastActiveAt = Date()
        }
    }

    func closeAllTabs(inPrivate: Bool) {
        let toRemove = tabs.filter { $0.isPrivate == inPrivate }
        for tab in toRemove {
            tab.releaseWebViewForMemoryPressure()
        }
        tabs.removeAll { $0.isPrivate == inPrivate }
        let fresh = BrowserTab(isPrivate: inPrivate)
        tabs.append(fresh)
        if isPrivateMode == inPrivate {
            activeTabID = fresh.id
        }
    }

    func navigateActiveTab(input: String) {
        let resolution = OmniboxResolver.resolve(
            input: input,
            defaultEngine: storage.settings.searchEngine
        )
        switch resolution {
        case .openURL(let url):
            navigateActiveTab(url: url)
        case .openNewTab:
            activeTab.resetToNewTab()
        case .blockedScheme(let scheme):
            showToast("Blocked unsafe scheme: \(scheme):")
        }
    }

    func navigateActiveTab(url: URL) {
        let tab = activeTab
        let allowlisted = storage.isAllowlisted(host: url.host)
        tab.load(
            url: url,
            shieldEngine: shield,
            shieldEnabled: storage.settings.shieldEnabled,
            hostAllowlisted: allowlisted
        )
        evictInactiveWebViews(keepCount: Self.maxLiveWebViews)
    }

    func toggleShieldForActiveTab() {
        guard let host = activeTab.url?.host, !host.isEmpty else {
            toggleGlobalShield()
            return
        }
        storage.toggleAllowlist(host: host)
        let allowlisted = storage.isAllowlisted(host: host)
        if let wv = activeTab.webView {
            shield.apply(
                to: wv.configuration.userContentController,
                enabled: storage.settings.shieldEnabled,
                hostAllowlisted: allowlisted
            )
            wv.reload()
        }
        showToast(allowlisted ? "Shield paused on \(host)" : "Shield active on \(host)")
    }

    func toggleGlobalShield() {
        storage.settings.shieldEnabled.toggle()
        storage.saveSettings()
        reapplyShieldToAllTabs()
        activeTab.webView?.reload()
        showToast(storage.settings.shieldEnabled ? "Beyonder Shield enabled" : "Beyonder Shield disabled")
    }

    func reapplyShieldToAllTabs() {
        for tab in tabs {
            guard let wv = tab.webView else { continue }
            let allowlisted = storage.isAllowlisted(host: tab.url?.host)
            shield.apply(
                to: wv.configuration.userContentController,
                enabled: storage.settings.shieldEnabled,
                hostAllowlisted: allowlisted
            )
        }
    }

    func clearAllWebsiteData() {
        storage.clearHistory()
        let dataTypes = WKWebsiteDataStore.allWebsiteDataTypes()
        WKWebsiteDataStore.default().removeData(ofTypes: dataTypes, modifiedSince: .distantPast) { [weak self] in
            Task { @MainActor [weak self] in
                self?.showToast("Browsing data cleared")
            }
        }
    }

    func showToast(_ message: String) {
        toastTask?.cancel()
        toastMessage = message
        toastTask = Task { [weak self] in
            try? await Task.sleep(nanoseconds: 2_200_000_000)
            guard !Task.isCancelled else { return }
            self?.toastMessage = nil
        }
    }

    private func evictInactiveWebViews(keepCount: Int) {
        let liveTabs = tabs.filter { $0.webView != nil }
        guard liveTabs.count > keepCount else { return }

        let candidates = liveTabs
            .filter { $0.id != activeTabID }
            .sorted { $0.lastActiveAt < $1.lastActiveAt }

        let excess = liveTabs.count - keepCount
        for tab in candidates.prefix(excess) {
            tab.releaseWebViewForMemoryPressure()
        }
    }
}
