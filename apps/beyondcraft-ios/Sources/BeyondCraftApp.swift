// File: apps/beyondcraft-ios/Sources/BeyondCraftApp.swift

import SwiftUI

@main
struct BeyondCraftApp: App {
    @StateObject private var tabManager = TabManager()

    var body: some Scene {
        WindowGroup {
            BrowserRootView(
                tabManager: tabManager,
                storage: tabManager.storage,
                shield: tabManager.shield
            )
        }
    }
}
