// File: apps/beyondcraft-ios/Sources/Views/TabSwitcherView.swift

import SwiftUI

struct TabSwitcherView: View {
    @ObservedObject var tabManager: TabManager
    let palette: BeyondPalette
    let onDismiss: () -> Void

    private let columns = [
        GridItem(.flexible(), spacing: 10),
        GridItem(.flexible(), spacing: 10)
    ]

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                // Mode Selector: Standard vs Private
                HStack(spacing: 8) {
                    modeButton(title: "Tabs", isPrivate: false)
                    modeButton(title: "Private", isPrivate: true)
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 10)
                .background(palette.surface)

                Divider().background(palette.border)

                ScrollView {
                    LazyVGrid(columns: columns, spacing: 10) {
                        ForEach(tabManager.visibleTabs) { tab in
                            TabCardView(
                                tab: tab,
                                isActive: tab.id == tabManager.activeTabID,
                                palette: palette,
                                onSelect: {
                                    tabManager.activateTab(id: tab.id)
                                    onDismiss()
                                },
                                onClose: {
                                    tabManager.closeTab(id: tab.id)
                                }
                            )
                        }
                    }
                    .padding(16)
                }
                .background(palette.background)

                Divider().background(palette.border)

                // Bottom Control Strip
                HStack {
                    Button("Close All") {
                        tabManager.closeAllTabs(inPrivate: tabManager.isPrivateMode)
                    }
                    .font(.system(size: 13, weight: .medium))
                    .foregroundColor(palette.danger)
                    .buttonStyle(.plain)

                    Spacer()

                    Button(action: {
                        tabManager.openNewTab(url: nil, isPrivate: tabManager.isPrivateMode, select: true)
                        onDismiss()
                    }) {
                        HStack(spacing: 6) {
                            Image(systemName: "plus")
                                .font(.system(size: 13, weight: .bold))
                            Text("New Tab")
                                .font(.system(size: 13, weight: .semibold))
                        }
                        .foregroundColor(palette.accentForeground)
                        .padding(.horizontal, 14)
                        .padding(.vertical, 8)
                        .background(palette.accent)
                        .cornerRadius(6)
                    }
                    .buttonStyle(.plain)

                    Spacer()

                    Button("Done") {
                        onDismiss()
                    }
                    .font(.system(size: 13, weight: .semibold))
                    .foregroundColor(palette.foreground)
                    .buttonStyle(.plain)
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
                .background(palette.surface)
            }
            .navigationTitle(tabManager.isPrivateMode ? "Private Tabs" : "Open Tabs")
            .navigationBarTitleDisplayMode(.inline)
        }
    }

    private func modeButton(title: String, isPrivate: Bool) -> some View {
        let selected = tabManager.isPrivateMode == isPrivate
        return Button(action: {
            tabManager.setPrivateMode(isPrivate)
        }) {
            HStack(spacing: 6) {
                if isPrivate {
                    Image(systemName: "eye.slash")
                        .font(.system(size: 12))
                }
                Text(title)
                    .font(.system(size: 13, weight: .semibold))
            }
            .foregroundColor(selected ? palette.accentForeground : palette.muted)
            .frame(maxWidth: .infinity)
            .frame(height: 34)
            .background(selected ? (isPrivate ? palette.privateAccent : palette.accent) : palette.background)
            .overlay(
                RoundedRectangle(cornerRadius: 6)
                    .stroke(palette.border, lineWidth: 1)
            )
            .cornerRadius(6)
        }
        .buttonStyle(.plain)
    }
}

private struct TabCardView: View {
    @ObservedObject var tab: BrowserTab
    let isActive: Bool
    let palette: BeyondPalette
    let onSelect: () -> Void
    let onClose: () -> Void

    var body: some View {
        Button(action: onSelect) {
            VStack(alignment: .leading, spacing: 8) {
                HStack(alignment: .center, spacing: 6) {
                    Image(systemName: tab.isPrivate ? "eye.slash" : (tab.isNewTab ? "plus.square" : "globe"))
                        .font(.system(size: 11))
                        .foregroundColor(tab.isPrivate ? palette.privateAccent : palette.muted)

                    Text(tab.title)
                        .font(.system(size: 13, weight: .semibold))
                        .foregroundColor(palette.foreground)
                        .lineLimit(1)

                    Spacer(minLength: 4)

                    Button(action: onClose) {
                        Image(systemName: "xmark")
                            .font(.system(size: 11, weight: .bold))
                            .foregroundColor(palette.muted)
                            .frame(width: 22, height: 22)
                            .background(palette.background)
                            .cornerRadius(4)
                    }
                    .buttonStyle(.plain)
                }

                Spacer(minLength: 16)

                Text(tab.isNewTab ? "beyondcraft://newtab" : tab.displayHost)
                    .font(.system(size: 11, design: .monospaced))
                    .foregroundColor(palette.muted)
                    .lineLimit(1)
            }
            .padding(12)
            .frame(height: 108, alignment: .topLeading)
            .background(palette.surface)
            .overlay(
                RoundedRectangle(cornerRadius: 8)
                    .stroke(
                        isActive ? (tab.isPrivate ? palette.privateAccent : palette.foreground) : palette.border,
                        lineWidth: isActive ? 1.5 : 1
                    )
            )
            .cornerRadius(8)
        }
        .buttonStyle(.plain)
    }
}
