// File: apps/beyondcraft-ios/Sources/Views/SettingsView.swift

import SwiftUI
import UIKit

struct SettingsView: View {
    @ObservedObject var tabManager: TabManager
    @ObservedObject var storage: BrowserStorage
    @ObservedObject var shield: ShieldEngine
    let palette: BeyondPalette
    let onOpenURL: (URL) -> Void
    let onDismiss: () -> Void

    @State private var confirmClearData: Bool = false

    var body: some View {
        NavigationStack {
            Form {
                Section("Search & Navigation") {
                    Picker(
                        "Search Engine",
                        selection: Binding(
                            get: { storage.settings.searchEngine },
                            set: { newValue in
                                storage.settings.searchEngine = newValue
                                storage.saveSettings()
                            }
                        )
                    ) {
                        ForEach(SearchEngine.allCases) { engine in
                            Text(engine.displayName).tag(engine)
                        }
                    }

                    Picker(
                        "Address Bar Position",
                        selection: Binding(
                            get: { storage.settings.toolbarPosition },
                            set: { newValue in
                                storage.settings.toolbarPosition = newValue
                                storage.saveSettings()
                            }
                        )
                    ) {
                        ForEach(ToolbarPosition.allCases) { position in
                            Text(position.displayName).tag(position)
                        }
                    }

                    Picker(
                        "Theme",
                        selection: Binding(
                            get: { storage.settings.themeMode },
                            set: { newValue in
                                storage.settings.themeMode = newValue
                                storage.saveSettings()
                            }
                        )
                    ) {
                        ForEach(ThemeMode.allCases) { mode in
                            Text(mode.displayName).tag(mode)
                        }
                    }
                }

                Section("Beyonder Shield (Native WebKit Blocker)") {
                    Toggle(
                        "Block Ads & Trackers",
                        isOn: Binding(
                            get: { storage.settings.shieldEnabled },
                            set: { newValue in
                                storage.settings.shieldEnabled = newValue
                                storage.saveSettings()
                                tabManager.reapplyShieldToAllTabs()
                            }
                        )
                    )

                    Toggle(
                        "Block Streaming Pop-Unders",
                        isOn: Binding(
                            get: { storage.settings.blockPopups },
                            set: { newValue in
                                storage.settings.blockPopups = newValue
                                storage.saveSettings()
                            }
                        )
                    )

                    HStack {
                        Text("Compiled Native Rules")
                        Spacer()
                        Text("\(shield.ruleCount)")
                            .font(.system(.body, design: .monospaced))
                            .foregroundColor(palette.muted)
                    }

                    HStack {
                        Text("Blocked Pop-Unders (Session)")
                        Spacer()
                        Text("\(shield.blockedPopupCount)")
                            .font(.system(.body, design: .monospaced))
                            .foregroundColor(palette.muted)
                    }
                }

                if !storage.settings.allowlistedHosts.isEmpty {
                    Section("Shield Paused Sites") {
                        ForEach(storage.settings.allowlistedHosts, id: \.self) { host in
                            HStack {
                                Text(host)
                                    .font(.system(size: 13, design: .monospaced))
                                Spacer()
                                Button("Resume Shield") {
                                    storage.toggleAllowlist(host: host)
                                    tabManager.reapplyShieldToAllTabs()
                                }
                                .font(.system(size: 12, weight: .medium))
                            }
                        }
                    }
                }

                Section("Encrypted DNS on iOS (Cloudflare DoH)") {
                    Text(
                        "iOS applies DNS-over-HTTPS at the system level. Install the free Cloudflare 1.1.1.1 DoH profile via Safari (not a VPN, zero speed loss), then enable it in iOS Settings -> General -> VPN & Device Management -> Profile Downloaded."
                    )
                    .font(.system(size: 12))
                    .foregroundColor(palette.muted)

                    Button(action: {
                        if let profileURL = BeyondCraftConstants.cloudflareDoHProfileURL {
                            UIApplication.shared.open(profileURL, options: [:], completionHandler: nil)
                        }
                    }) {
                        Label("Install Cloudflare 1.1.1.1 DoH Profile", systemImage: "network")
                    }
                }

                Section("Privacy & Storage") {
                    Button(role: .destructive) {
                        confirmClearData = true
                    } label: {
                        Label("Clear History, Cookies & Cache", systemImage: "trash")
                    }
                }

                Section("About") {
                    HStack {
                        Text("BeyondCraft iOS")
                        Spacer()
                        Text("v3.1.0")
                            .font(.system(.body, design: .monospaced))
                            .foregroundColor(palette.muted)
                    }
                    HStack {
                        Text("Engine")
                        Spacer()
                        Text("Native SwiftUI + WKWebView")
                            .font(.system(size: 12, design: .monospaced))
                            .foregroundColor(palette.muted)
                    }
                    HStack {
                        Text("License")
                        Spacer()
                        Text("MIT OR Apache-2.0")
                            .font(.system(size: 12, design: .monospaced))
                            .foregroundColor(palette.muted)
                    }
                }
            }
            .navigationTitle("Settings")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .navigationBarTrailing) {
                    Button("Done") {
                        onDismiss()
                    }
                    .fontWeight(.semibold)
                }
            }
            .alert("Clear All Browsing Data?", isPresented: $confirmClearData) {
                Button("Cancel", role: .cancel) {}
                Button("Clear Data", role: .destructive) {
                    tabManager.clearAllWebsiteData()
                }
            } message: {
                Text("This clears browsing history, website cookies, and cached web data. Bookmarks are kept.")
            }
        }
    }
}
