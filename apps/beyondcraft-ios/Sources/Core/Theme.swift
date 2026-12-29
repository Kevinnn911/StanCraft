// File: apps/beyondcraft-ios/Sources/Core/Theme.swift

import SwiftUI

struct BeyondPalette {
    let background: Color
    let surface: Color
    let surfaceElevated: Color
    let border: Color
    let foreground: Color
    let muted: Color
    let accent: Color
    let accentForeground: Color
    let shieldGreen: Color
    let privateAccent: Color
    let danger: Color

    static func resolve(for colorScheme: ColorScheme) -> BeyondPalette {
        if colorScheme == .light {
            return BeyondPalette(
                background: Color(red: 1.0, green: 1.0, blue: 1.0),
                surface: Color(red: 0.969, green: 0.969, blue: 0.973),
                surfaceElevated: Color(red: 0.957, green: 0.957, blue: 0.961),
                border: Color(red: 0.894, green: 0.894, blue: 0.906),
                foreground: Color(red: 0.035, green: 0.035, blue: 0.043),
                muted: Color(red: 0.443, green: 0.443, blue: 0.478),
                accent: Color(red: 0.094, green: 0.094, blue: 0.106),
                accentForeground: Color(red: 0.98, green: 0.98, blue: 0.98),
                shieldGreen: Color(red: 0.086, green: 0.639, blue: 0.290),
                privateAccent: Color(red: 0.486, green: 0.227, blue: 0.929),
                danger: Color(red: 0.863, green: 0.149, blue: 0.149)
            )
        }
        return BeyondPalette(
            background: Color(red: 0.035, green: 0.035, blue: 0.043),
            surface: Color(red: 0.067, green: 0.067, blue: 0.075),
            surfaceElevated: Color(red: 0.094, green: 0.094, blue: 0.106),
            border: Color(red: 0.153, green: 0.153, blue: 0.165),
            foreground: Color(red: 0.980, green: 0.980, blue: 0.980),
            muted: Color(red: 0.631, green: 0.631, blue: 0.667),
            accent: Color(red: 0.980, green: 0.980, blue: 0.980),
            accentForeground: Color(red: 0.035, green: 0.035, blue: 0.043),
            shieldGreen: Color(red: 0.133, green: 0.773, blue: 0.369),
            privateAccent: Color(red: 0.655, green: 0.545, blue: 0.980),
            danger: Color(red: 0.937, green: 0.267, blue: 0.267)
        )
    }
}
