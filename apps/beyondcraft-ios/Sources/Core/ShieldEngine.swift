// File: apps/beyondcraft-ios/Sources/Core/ShieldEngine.swift

import Foundation
import WebKit

@MainActor
final class ShieldEngine: ObservableObject {
    @Published private(set) var compiledRuleList: WKContentRuleList?
    @Published private(set) var ruleCount: Int = 0
    @Published private(set) var blockedPopupCount: Int = 0

    private static let ruleListIdentifier = "com.craftbyalbert.beyondcraft.shield.v1"

    private static let popupAdDomains: [String] = [
        "popads.net",
        "popcash.net",
        "propellerads.com",
        "adsterra.com",
        "exoclick.com",
        "juicyads.com",
        "trafficjunky.net",
        "profitablegate.com",
        "profitabledisplaynetwork.com",
        "profitablecpmrate.com",
        "highrevenuegate.com",
        "highperformanceformat.com",
        "effectivegatecpm.com",
        "topcreativeformat.com",
        "monetag.com",
        "alwingulla.com",
        "glizauvo.net",
        "hilltopads.net",
        "clickadu.com",
        "plugrush.com",
        "tsyndicate.com",
        "realsrv.com",
        "exosrv.com",
        "trafficstars.com",
        "onclickalgo.com",
        "onclickperformance.com",
        "onclickmax.com",
        "onclkds.com",
        "pushub.net",
        "pushame.com",
        "popunder.net",
        "popmyads.com",
        "adcash.com",
        "admaven.com",
        "richpush.co",
        "galaksion.com",
        "adskeeper.com",
        "adskeeper.co.uk",
        "acscdn.com",
        "clksite.com",
        "deloplen.com",
        "o333o.com",
        "wpadmngr.com",
        "inpagepush.com",
        "doubleclick.net",
        "googlesyndication.com",
        "taboola.com",
        "outbrain.com",
        "mgid.com"
    ]

    private static let verificationExemptHosts: [String] = [
        "challenges.cloudflare.com",
        "recaptcha.net",
        "hcaptcha.com",
        "accounts.google.com"
    ]

    init() {
        loadAndCompileRules()
    }

    func loadAndCompileRules() {
        guard let url = Bundle.main.url(forResource: "ContentBlockerRules", withExtension: "json"),
              let rawString = try? String(contentsOf: url, encoding: .utf8) else {
            return
        }

        if let data = rawString.data(using: .utf8),
           let parsed = try? JSONSerialization.jsonObject(with: data) as? [[String: Any]] {
            self.ruleCount = parsed.count
        }

        WKContentRuleListStore.default().compileContentRuleList(
            forIdentifier: Self.ruleListIdentifier,
            encodedContentRuleList: rawString
        ) { [weak self] ruleList, _ in
            Task { @MainActor in
                self?.compiledRuleList = ruleList
            }
        }
    }

    func apply(to controller: WKUserContentController, enabled: Bool, hostAllowlisted: Bool) {
        controller.removeAllContentRuleLists()
        if enabled, !hostAllowlisted, let list = compiledRuleList {
            controller.add(list)
        }
    }

    func shouldBlockPopup(url: URL?, shieldEnabled: Bool, blockPopups: Bool) -> Bool {
        guard shieldEnabled, blockPopups, let url else { return false }
        guard let host = url.host?.lowercased() else { return false }

        // Never interfere with verification or authentication challenges.
        for exempt in Self.verificationExemptHosts {
            if host == exempt || host.hasSuffix("." + exempt) {
                return false
            }
        }
        if url.path.lowercased().contains("/cdn-cgi/challenge-platform/") {
            return false
        }

        for blocked in Self.popupAdDomains {
            if host == blocked || host.hasSuffix("." + blocked) {
                blockedPopupCount += 1
                return true
            }
        }
        return false
    }
}
