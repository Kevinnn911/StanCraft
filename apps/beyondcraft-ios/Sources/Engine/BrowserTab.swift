// File: apps/beyondcraft-ios/Sources/Engine/BrowserTab.swift

import Foundation
import UIKit
import WebKit

struct TabLoadError: Equatable {
    let code: Int
    let domain: String
    let message: String
    let failingURL: String

    var isLikelyDNSOrNetworkBlock: Bool {
        if domain == NSURLErrorDomain {
            let dnsOrTlsCodes: Set<Int> = [
                NSURLErrorTimedOut,
                NSURLErrorCannotFindHost,
                NSURLErrorCannotConnectToHost,
                NSURLErrorNetworkConnectionLost,
                NSURLErrorDNSLookupFailed,
                NSURLErrorNotConnectedToInternet,
                NSURLErrorSecureConnectionFailed,
                NSURLErrorServerCertificateHasBadDate,
                NSURLErrorServerCertificateUntrusted,
                NSURLErrorServerCertificateHasUnknownRoot,
                NSURLErrorServerCertificateNotYetValid
            ]
            return dnsOrTlsCodes.contains(code)
        }
        return false
    }
}

@MainActor
final class BrowserTab: ObservableObject, Identifiable {
    let id: UUID
    let isPrivate: Bool

    @Published var title: String
    @Published var url: URL?
    @Published var isLoading: Bool = false
    @Published var estimatedProgress: Double = 0.0
    @Published var canGoBack: Bool = false
    @Published var canGoForward: Bool = false
    @Published var desktopMode: Bool = false
    @Published var loadError: TabLoadError?

    var lastActiveAt: Date = Date()
    private(set) var webView: WKWebView?
    private var observations: [NSKeyValueObservation] = []

    // Standard Safari iOS compatibility token so sites do not reject bare WKWebView UAs.
    private static let safariUserAgentToken = "Version/18.0 Mobile/15E148 Safari/604.1"

    var isNewTab: Bool {
        url == nil
    }

    var displayHost: String {
        OmniboxResolver.displayHost(for: url)
    }

    var isSecure: Bool {
        url?.scheme?.lowercased() == "https"
    }

    init(id: UUID = UUID(), isPrivate: Bool = false, initialURL: URL? = nil) {
        self.id = id
        self.isPrivate = isPrivate
        self.url = initialURL
        self.title = initialURL?.host ?? "New Tab"
    }

    func ensureWebView(
        shieldEngine: ShieldEngine,
        shieldEnabled: Bool,
        hostAllowlisted: Bool
    ) -> WKWebView {
        if let existing = webView {
            return existing
        }

        let config = WKWebViewConfiguration()
        config.websiteDataStore = isPrivate ? .nonPersistent() : .default()
        config.applicationNameForUserAgent = Self.safariUserAgentToken
        config.allowsInlineMediaPlayback = true
        config.allowsPictureInPictureMediaPlayback = true
        config.mediaTypesRequiringUserActionForPlayback = .all
        config.preferences.javaScriptCanOpenWindowsAutomatically = false
        config.defaultWebpagePreferences.preferredContentMode = desktopMode ? .desktop : .mobile

        // Apply native WebKit Content Blocker with zero injected JS bridge on external pages.
        shieldEngine.apply(
            to: config.userContentController,
            enabled: shieldEnabled,
            hostAllowlisted: hostAllowlisted
        )

        let wv = WKWebView(frame: .zero, configuration: config)
        wv.allowsBackForwardNavigationGestures = true
        wv.allowsLinkPreview = true
        wv.isFindInteractionEnabled = true
        wv.isOpaque = true
        wv.backgroundColor = .systemBackground
        wv.scrollView.backgroundColor = .systemBackground

        attachObservers(to: wv)
        self.webView = wv

        if let target = url {
            wv.load(URLRequest(url: target))
        }
        return wv
    }

    func load(
        url target: URL,
        shieldEngine: ShieldEngine,
        shieldEnabled: Bool,
        hostAllowlisted: Bool
    ) {
        self.url = target
        self.title = target.host ?? target.absoluteString
        self.loadError = nil
        self.lastActiveAt = Date()

        let wv = ensureWebView(
            shieldEngine: shieldEngine,
            shieldEnabled: shieldEnabled,
            hostAllowlisted: hostAllowlisted
        )
        shieldEngine.apply(
            to: wv.configuration.userContentController,
            enabled: shieldEnabled,
            hostAllowlisted: hostAllowlisted
        )
        wv.load(URLRequest(url: target))
    }

    func resetToNewTab() {
        releaseWebViewForMemoryPressure()
        url = nil
        title = "New Tab"
        loadError = nil
        isLoading = false
        estimatedProgress = 0.0
        canGoBack = false
        canGoForward = false
    }

    func goBack() {
        loadError = nil
        webView?.goBack()
    }

    func goForward() {
        loadError = nil
        webView?.goForward()
    }

    func reloadOrStop() {
        guard let wv = webView else { return }
        if isLoading {
            wv.stopLoading()
        } else {
            loadError = nil
            if let current = wv.url ?? url {
                wv.load(URLRequest(url: current))
            } else {
                wv.reload()
            }
        }
    }

    func toggleDesktopMode() {
        desktopMode.toggle()
        loadError = nil
        guard let wv = webView else { return }
        wv.configuration.defaultWebpagePreferences.preferredContentMode = desktopMode ? .desktop : .mobile
        if let current = wv.url ?? url {
            wv.load(URLRequest(url: current))
        } else {
            wv.reload()
        }
    }

    func presentFindInPage() {
        webView?.findInteraction?.presentFindNavigator(showingReplace: false)
    }

    func releaseWebViewForMemoryPressure() {
        observations.forEach { $0.invalidate() }
        observations.removeAll()
        if let wv = webView {
            wv.stopLoading()
            wv.navigationDelegate = nil
            wv.uiDelegate = nil
            wv.removeFromSuperview()
        }
        webView = nil
        isLoading = false
        estimatedProgress = 0.0
    }

    private func attachObservers(to wv: WKWebView) {
        observations.forEach { $0.invalidate() }
        observations.removeAll()

        observations.append(
            wv.observe(\.title, options: [.new]) { [weak self] _, change in
                guard let newTitle = change.newValue ?? nil, !newTitle.isEmpty else { return }
                Task { @MainActor [weak self] in
                    self?.title = newTitle
                }
            }
        )

        observations.append(
            wv.observe(\.url, options: [.new]) { [weak self] _, change in
                guard let newURL = change.newValue ?? nil else { return }
                Task { @MainActor [weak self] in
                    guard let self else { return }
                    if self.url != newURL {
                        self.url = newURL
                    }
                }
            }
        )

        observations.append(
            wv.observe(\.isLoading, options: [.new]) { [weak self] _, change in
                let loading = change.newValue ?? false
                Task { @MainActor [weak self] in
                    self?.isLoading = loading
                }
            }
        )

        observations.append(
            wv.observe(\.estimatedProgress, options: [.new]) { [weak self] _, change in
                let progress = change.newValue ?? 0.0
                Task { @MainActor [weak self] in
                    self?.estimatedProgress = progress
                }
            }
        )

        observations.append(
            wv.observe(\.canGoBack, options: [.new]) { [weak self] _, change in
                let value = change.newValue ?? false
                Task { @MainActor [weak self] in
                    self?.canGoBack = value
                }
            }
        )

        observations.append(
            wv.observe(\.canGoForward, options: [.new]) { [weak self] _, change in
                let value = change.newValue ?? false
                Task { @MainActor [weak self] in
                    self?.canGoForward = value
                }
            }
        )
    }
}
