// File: apps/beyondcraft/src-tauri/src/layout.rs

use serde::{Deserialize, Serialize};

pub const TOP_BAR_HORIZONTAL_NO_BM: f64 = 78.0;
pub const TOP_BAR_HORIZONTAL_WITH_BM: f64 = 106.0;
pub const TOP_BAR_VERTICAL_NO_BM: f64 = 42.0;
pub const TOP_BAR_VERTICAL_WITH_BM: f64 = 70.0;
pub const TOP_BAR_ZEN: f64 = 42.0;
pub const SIDEBAR_VERTICAL_WIDTH: f64 = 240.0;
pub const SIDEBAR_DRAWER_WIDTH: f64 = 320.0;
pub const SPLIT_DIVIDER_PX: f64 = 4.0;
pub const OMNIBOX_DROPDOWN_HEIGHT: f64 = 244.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LayoutMode {
    #[default]
    Horizontal,
    Vertical,
    Zen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SidebarDrawer {
    #[default]
    None,
    Bookmarks,
    History,
    Downloads,
    Extensions,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LayoutRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowLayoutConfig {
    pub window_width: f64,
    pub window_height: f64,
    pub mode: LayoutMode,
    pub show_bookmarks_bar: bool,
    pub drawer: SidebarDrawer,
    pub split_active: bool,
    pub split_ratio: f64,
    pub overlay_open: bool,
    #[serde(default)]
    pub omnibox_dropdown_open: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComputedLayout {
    pub top_bar: LayoutRect,
    pub sidebar: Option<LayoutRect>,
    pub primary_content: LayoutRect,
    pub secondary_content: Option<LayoutRect>,
    pub overlay: Option<LayoutRect>,
}

pub fn compute_window_layout(cfg: &WindowLayoutConfig) -> ComputedLayout {
    let w = cfg.window_width.max(320.0);
    let h = cfg.window_height.max(240.0);

    let base_top_h = match cfg.mode {
        LayoutMode::Horizontal => {
            if cfg.show_bookmarks_bar {
                TOP_BAR_HORIZONTAL_WITH_BM
            } else {
                TOP_BAR_HORIZONTAL_NO_BM
            }
        }
        LayoutMode::Vertical => {
            if cfg.show_bookmarks_bar {
                TOP_BAR_VERTICAL_WITH_BM
            } else {
                TOP_BAR_VERTICAL_NO_BM
            }
        }
        LayoutMode::Zen => TOP_BAR_ZEN,
    };

    // Inline omnibox dropdown expands the top bar cleanly without spawning a focus-stealing
    // overlay webview or blacking out the active webpage underneath.
    let top_h = if cfg.omnibox_dropdown_open && !cfg.overlay_open {
        (base_top_h + OMNIBOX_DROPDOWN_HEIGHT).min((h - 120.0).max(base_top_h))
    } else {
        base_top_h
    };

    let top_bar = LayoutRect {
        x: 0.0,
        y: 0.0,
        width: w,
        height: top_h,
    };

    let content_h = (h - top_h).max(1.0);

    let sidebar_w = if cfg.drawer != SidebarDrawer::None {
        SIDEBAR_DRAWER_WIDTH.min(w * 0.45)
    } else if cfg.mode == LayoutMode::Vertical {
        SIDEBAR_VERTICAL_WIDTH.min(w * 0.35)
    } else {
        0.0
    };

    let sidebar = if sidebar_w > 0.0 {
        Some(LayoutRect {
            x: 0.0,
            y: top_h,
            width: sidebar_w,
            height: content_h,
        })
    } else {
        None
    };

    let avail_x = sidebar_w;
    let avail_w = (w - sidebar_w).max(1.0);

    let (primary_content, secondary_content) = if cfg.split_active && avail_w >= 480.0 {
        let ratio = cfg.split_ratio.clamp(0.25, 0.75);
        let left_w = ((avail_w - SPLIT_DIVIDER_PX) * ratio).floor().max(1.0);
        let right_x = avail_x + left_w + SPLIT_DIVIDER_PX;
        let right_w = (avail_w - left_w - SPLIT_DIVIDER_PX).max(1.0);
        (
            LayoutRect {
                x: avail_x,
                y: top_h,
                width: left_w,
                height: content_h,
            },
            Some(LayoutRect {
                x: right_x,
                y: top_h,
                width: right_w,
                height: content_h,
            }),
        )
    } else {
        (
            LayoutRect {
                x: avail_x,
                y: top_h,
                width: avail_w,
                height: content_h,
            },
            None,
        )
    };

    let overlay = if cfg.overlay_open {
        Some(LayoutRect {
            x: 0.0,
            y: top_h,
            width: w,
            height: content_h,
        })
    } else {
        None
    };

    ComputedLayout {
        top_bar,
        sidebar,
        primary_content,
        secondary_content,
        overlay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_computes_non_overlapping_rects_for_top_vertical_zen_and_split_view() {
        let horiz = compute_window_layout(&WindowLayoutConfig {
            window_width: 1280.0,
            window_height: 800.0,
            mode: LayoutMode::Horizontal,
            show_bookmarks_bar: true,
            drawer: SidebarDrawer::None,
            split_active: false,
            split_ratio: 0.5,
            overlay_open: false,
            omnibox_dropdown_open: false,
        });
        assert!(horiz.sidebar.is_none());
        assert_eq!(horiz.primary_content.y, horiz.top_bar.height);
        assert_eq!(horiz.top_bar.height + horiz.primary_content.height, 800.0);

        let omnibox_inline = compute_window_layout(&WindowLayoutConfig {
            window_width: 1280.0,
            window_height: 800.0,
            mode: LayoutMode::Horizontal,
            show_bookmarks_bar: true,
            drawer: SidebarDrawer::None,
            split_active: false,
            split_ratio: 0.5,
            overlay_open: false,
            omnibox_dropdown_open: true,
        });
        assert!(omnibox_inline.overlay.is_none());
        assert_eq!(
            omnibox_inline.top_bar.height,
            TOP_BAR_HORIZONTAL_WITH_BM + OMNIBOX_DROPDOWN_HEIGHT
        );
        assert_eq!(omnibox_inline.primary_content.y, omnibox_inline.top_bar.height);
        assert!(omnibox_inline.primary_content.height > 400.0);

        let vert_split = compute_window_layout(&WindowLayoutConfig {
            window_width: 1280.0,
            window_height: 800.0,
            mode: LayoutMode::Vertical,
            show_bookmarks_bar: false,
            drawer: SidebarDrawer::None,
            split_active: true,
            split_ratio: 0.5,
            overlay_open: true,
            omnibox_dropdown_open: false,
        });
        let sb = vert_split.sidebar.expect("vertical sidebar");
        let right = vert_split.secondary_content.expect("split right");
        assert!(vert_split.overlay.is_some());
        assert_eq!(vert_split.primary_content.x, sb.width);
        assert!(right.x > vert_split.primary_content.x + vert_split.primary_content.width);
        assert!(right.x + right.width <= 1280.01);
    }
}
