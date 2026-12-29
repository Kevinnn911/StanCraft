// File: apps/beyondcraft-ios/Sources/Engine/WebViewContainer.swift

import SwiftUI
import UIKit
import WebKit

struct WebViewContainer: UIViewRepresentable {
    @ObservedObject var tab: BrowserTab
    @ObservedObject var tabManager: TabManager

    func makeCoordinator() -> Coordinator {
        Coordinator(tab: tab, tabManager: tabManager)
    }

    func makeUIView(context: Context) -> WKWebView {
        let allowlisted = tabManager.storage.isAllowlisted(host: tab.url?.host)
        let webView = tab.ensureWebView(
            shieldEngine: tabManager.shield,
            shieldEnabled: tabManager.storage.settings.shieldEnabled,
            hostAllowlisted: allowlisted
        )
        webView.navigationDelegate = context.coordinator
        webView.uiDelegate = context.coordinator

        if webView.scrollView.refreshControl == nil {
            let refresh = UIRefreshControl()
            refresh.addTarget(
                context.coordinator,
                action: #selector(Coordinator.handleRefresh(_:)),
                for: .valueChanged
            )
            webView.scrollView.refreshControl = refresh
        }

        return webView
    }

    func updateUIView(_ uiView: WKWebView, context: Context) {
        uiView.navigationDelegate = context.coordinator
        uiView.uiDelegate = context.coordinator
    }

    @MainActor
    final class Coordinator: NSObject, WKNavigationDelegate, WKUIDelegate {
        private weak var tab: BrowserTab?
        private weak var tabManager: TabManager?

        init(tab: BrowserTab, tabManager: TabManager) {
            self.tab = tab
            self.tabManager = tabManager
        }

        @objc func handleRefresh(_ sender: UIRefreshControl) {
            tab?.webView?.reload()
            sender.endRefreshing()
        }

        func webView(
            _ webView: WKWebView,
            decidePolicyFor navigationAction: WKNavigationAction,
            preferences: WKWebpagePreferences,
            decisionHandler: @escaping (WKNavigationActionPolicy, WKWebpagePreferences) -> Void
        ) {
            if let tab = self.tab {
                preferences.preferredContentMode = tab.desktopMode ? .desktop : .mobile
            }

            guard let url = navigationAction.request.url else {
                decisionHandler(.allow, preferences)
                return
            }

            let scheme = (url.scheme ?? "").lowercased()
            if scheme == "mailto" || scheme == "tel" || scheme == "sms" {
                UIApplication.shared.open(url, options: [:], completionHandler: nil)
                decisionHandler(.cancel, preferences)
                return
            }

            if navigationAction.targetFrame?.isMainFrame == true,
               (scheme == "http" || scheme == "https"),
               let tabManager = self.tabManager {
                let allowlisted = tabManager.storage.isAllowlisted(host: url.host)
                tabManager.shield.apply(
                    to: webView.configuration.userContentController,
                    enabled: tabManager.storage.settings.shieldEnabled,
                    hostAllowlisted: allowlisted
                )
            }

            decisionHandler(.allow, preferences)
        }

        func webView(_ webView: WKWebView, didFinish navigation: WKNavigation!) {
            webView.scrollView.refreshControl?.endRefreshing()
            guard let currentURL = webView.url?.absoluteString,
                  let tab = self.tab,
                  let tabManager = self.tabManager else { return }

            if !tab.isPrivate {
                let title = webView.title ?? webView.url?.host ?? currentURL
                tabManager.storage.recordHistory(title: title, url: currentURL)
            }
        }

        func webView(_ webView: WKWebView, didFail navigation: WKNavigation!, withError error: Error) {
            webView.scrollView.refreshControl?.endRefreshing()
        }

        func webView(
            _ webView: WKWebView,
            didFailProvisionalNavigation navigation: WKNavigation!,
            withError error: Error
        ) {
            webView.scrollView.refreshControl?.endRefreshing()
        }

        // Handle target="_blank" and window.open while blocking streaming pop-under ad networks.
        func webView(
            _ webView: WKWebView,
            createWebViewWith configuration: WKWebViewConfiguration,
            for navigationAction: WKNavigationAction,
            windowFeatures: WKWindowFeatures
        ) -> WKWebView? {
            let targetURL = navigationAction.request.url
            guard let tab = self.tab, let tabManager = self.tabManager else {
                return nil
            }

            let blocked = tabManager.shield.shouldBlockPopup(
                url: targetURL,
                shieldEnabled: tabManager.storage.settings.shieldEnabled,
                blockPopups: tabManager.storage.settings.blockPopups
            )
            if blocked {
                tabManager.showToast("Blocked popup ad")
                return nil
            }

            if let url = targetURL {
                tabManager.openNewTab(url: url, isPrivate: tab.isPrivate, select: true)
            }
            return nil
        }
    }
}
