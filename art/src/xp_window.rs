//! Windows XP's window parts as 4x masters (XP folder windows, second round, step 1): stand-ins made
//! by a worker on 2026-11-30 from luna.msstyles' and shell32's 1x parts, drawn again at 4 times the
//! size (not XP's own pixels, not yet the owner's). Laid above size 1 in the "upscaled" way by
//! `core::luna` (`luna::master`). Written by `tools/dev/xp-window-kit.ps1`: do not edit by hand.
//! A picture that is the same pixel for pixel under several names is stored once.

use crate::{Art, Depth, Entry, Look};

const XP: &[Look] = &[Look::WinXp];

const fn xp(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: XP, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

const CAPTION_ACTIVE: &[u8] = include_bytes!("../assets/xp4/window/caption-active.rgba");
const CAPTION_BUTTON_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/caption-button-disabled.rgba");
const CAPTION_BUTTON_HOT: &[u8] = include_bytes!("../assets/xp4/window/caption-button-hot.rgba");
const CAPTION_BUTTON_INACTIVE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/caption-button-inactive-disabled.rgba");
const CAPTION_BUTTON_INACTIVE_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/caption-button-inactive-normal.rgba");
const CAPTION_BUTTON_INACTIVE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/caption-button-inactive-pressed.rgba");
const CAPTION_BUTTON_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/caption-button-normal.rgba");
const CAPTION_INACTIVE: &[u8] = include_bytes!("../assets/xp4/window/caption-inactive.rgba");
const CAPTION_MAXIMIZED_ACTIVE: &[u8] = include_bytes!("../assets/xp4/window/caption-maximized-active.rgba");
const CAPTION_MAXIMIZED_INACTIVE: &[u8] = include_bytes!("../assets/xp4/window/caption-maximized-inactive.rgba");
const CLOSE_BUTTON_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/close-button-disabled.rgba");
const CLOSE_BUTTON_HOT: &[u8] = include_bytes!("../assets/xp4/window/close-button-hot.rgba");
const CLOSE_BUTTON_INACTIVE_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/close-button-inactive-normal.rgba");
const CLOSE_BUTTON_INACTIVE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/close-button-inactive-pressed.rgba");
const CLOSE_BUTTON_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/close-button-normal.rgba");
const COMBO_ARROW_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/combo-arrow-disabled.rgba");
const COMBO_ARROW_HOT: &[u8] = include_bytes!("../assets/xp4/window/combo-arrow-hot.rgba");
const COMBO_BUTTON_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/combo-button-disabled.rgba");
const COMBO_BUTTON_HOT: &[u8] = include_bytes!("../assets/xp4/window/combo-button-hot.rgba");
const COMBO_BUTTON_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/combo-button-normal.rgba");
const COMBO_BUTTON_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/combo-button-pressed.rgba");
const FRAME_BOTTOM_ACTIVE: &[u8] = include_bytes!("../assets/xp4/window/frame-bottom-active.rgba");
const FRAME_BOTTOM_INACTIVE: &[u8] = include_bytes!("../assets/xp4/window/frame-bottom-inactive.rgba");
const FRAME_LEFT_ACTIVE: &[u8] = include_bytes!("../assets/xp4/window/frame-left-active.rgba");
const FRAME_LEFT_INACTIVE: &[u8] = include_bytes!("../assets/xp4/window/frame-left-inactive.rgba");
const FRAME_RIGHT_ACTIVE: &[u8] = include_bytes!("../assets/xp4/window/frame-right-active.rgba");
const FRAME_RIGHT_INACTIVE: &[u8] = include_bytes!("../assets/xp4/window/frame-right-inactive.rgba");
const GLYPH_CLOSE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-close-disabled.rgba");
const GLYPH_CLOSE_HOT: &[u8] = include_bytes!("../assets/xp4/window/glyph-close-hot.rgba");
const GLYPH_CLOSE_INACTIVE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-close-inactive-disabled.rgba");
const GLYPH_CLOSE_INACTIVE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-close-inactive-pressed.rgba");
const GLYPH_CLOSE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-close-pressed.rgba");
const GLYPH_HELP_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-help-disabled.rgba");
const GLYPH_HELP_HOT: &[u8] = include_bytes!("../assets/xp4/window/glyph-help-hot.rgba");
const GLYPH_HELP_INACTIVE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-help-inactive-disabled.rgba");
const GLYPH_HELP_INACTIVE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-help-inactive-pressed.rgba");
const GLYPH_HELP_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-help-pressed.rgba");
const GLYPH_MAXIMIZE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-maximize-disabled.rgba");
const GLYPH_MAXIMIZE_HOT: &[u8] = include_bytes!("../assets/xp4/window/glyph-maximize-hot.rgba");
const GLYPH_MAXIMIZE_INACTIVE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-maximize-inactive-disabled.rgba");
const GLYPH_MAXIMIZE_INACTIVE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-maximize-inactive-pressed.rgba");
const GLYPH_MAXIMIZE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-maximize-pressed.rgba");
const GLYPH_MINIMIZE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-minimize-disabled.rgba");
const GLYPH_MINIMIZE_HOT: &[u8] = include_bytes!("../assets/xp4/window/glyph-minimize-hot.rgba");
const GLYPH_MINIMIZE_INACTIVE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-minimize-inactive-disabled.rgba");
const GLYPH_MINIMIZE_INACTIVE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-minimize-inactive-pressed.rgba");
const GLYPH_MINIMIZE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-minimize-pressed.rgba");
const GLYPH_RESTORE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-restore-disabled.rgba");
const GLYPH_RESTORE_HOT: &[u8] = include_bytes!("../assets/xp4/window/glyph-restore-hot.rgba");
const GLYPH_RESTORE_INACTIVE_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/glyph-restore-inactive-disabled.rgba");
const GLYPH_RESTORE_INACTIVE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-restore-inactive-pressed.rgba");
const GLYPH_RESTORE_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/glyph-restore-pressed.rgba");
const GO_ARROW_HOT: &[u8] = include_bytes!("../assets/xp4/window/go-arrow-hot.rgba");
const GO_ARROW_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/go-arrow-normal.rgba");
const HEADER_BACKGROUND: &[u8] = include_bytes!("../assets/xp4/window/header-background.rgba");
const HEADER_ITEM_HOT: &[u8] = include_bytes!("../assets/xp4/window/header-item-hot.rgba");
const HEADER_ITEM_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/header-item-normal.rgba");
const HEADER_ITEM_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/header-item-pressed.rgba");
const REBAR_BACKGROUND: &[u8] = include_bytes!("../assets/xp4/window/rebar-background.rgba");
const REBAR_GRIPPER: &[u8] = include_bytes!("../assets/xp4/window/rebar-gripper.rgba");
const SCROLL_ARROW_DOWN_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-down-disabled.rgba");
const SCROLL_ARROW_DOWN_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-down-hot.rgba");
const SCROLL_ARROW_DOWN_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-down-normal.rgba");
const SCROLL_ARROW_DOWN_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-down-pressed.rgba");
const SCROLL_ARROW_LEFT_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-left-disabled.rgba");
const SCROLL_ARROW_LEFT_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-left-hot.rgba");
const SCROLL_ARROW_LEFT_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-left-normal.rgba");
const SCROLL_ARROW_LEFT_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-left-pressed.rgba");
const SCROLL_ARROW_RIGHT_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-right-hot.rgba");
const SCROLL_ARROW_RIGHT_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/scroll-arrow-right-normal.rgba");
const SCROLL_GLYPH_DOWN_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-down-disabled.rgba");
const SCROLL_GLYPH_DOWN_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-down-hot.rgba");
const SCROLL_GLYPH_LEFT_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-left-disabled.rgba");
const SCROLL_GLYPH_LEFT_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-left-hot.rgba");
const SCROLL_GLYPH_RIGHT_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-right-disabled.rgba");
const SCROLL_GLYPH_RIGHT_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-right-hot.rgba");
const SCROLL_GLYPH_UP_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-up-disabled.rgba");
const SCROLL_GLYPH_UP_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-glyph-up-hot.rgba");
const SCROLL_GRIPPER_HORIZONTAL_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-gripper-horizontal-disabled.rgba");
const SCROLL_GRIPPER_HORIZONTAL_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-gripper-horizontal-hot.rgba");
const SCROLL_GRIPPER_HORIZONTAL_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/scroll-gripper-horizontal-normal.rgba");
const SCROLL_GRIPPER_HORIZONTAL_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-gripper-horizontal-pressed.rgba");
const SCROLL_GRIPPER_VERTICAL_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-gripper-vertical-hot.rgba");
const SCROLL_GRIPPER_VERTICAL_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/scroll-gripper-vertical-normal.rgba");
const SCROLL_GRIPPER_VERTICAL_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-gripper-vertical-pressed.rgba");
const SCROLL_THUMB_HORIZONTAL_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-horizontal-disabled.rgba");
const SCROLL_THUMB_HORIZONTAL_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-horizontal-hot.rgba");
const SCROLL_THUMB_HORIZONTAL_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-horizontal-normal.rgba");
const SCROLL_THUMB_HORIZONTAL_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-horizontal-pressed.rgba");
const SCROLL_THUMB_VERTICAL_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-vertical-disabled.rgba");
const SCROLL_THUMB_VERTICAL_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-vertical-hot.rgba");
const SCROLL_THUMB_VERTICAL_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-vertical-normal.rgba");
const SCROLL_THUMB_VERTICAL_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-thumb-vertical-pressed.rgba");
const SCROLL_TRACK_HORIZONTAL_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-track-horizontal-disabled.rgba");
const SCROLL_TRACK_HORIZONTAL_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-track-horizontal-pressed.rgba");
const SCROLL_TRACK_VERTICAL_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/scroll-track-vertical-disabled.rgba");
const SCROLL_TRACK_VERTICAL_HOT: &[u8] = include_bytes!("../assets/xp4/window/scroll-track-vertical-hot.rgba");
const SCROLL_TRACK_VERTICAL_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/scroll-track-vertical-pressed.rgba");
const SIZE_GRIP_LEFT: &[u8] = include_bytes!("../assets/xp4/window/size-grip-left.rgba");
const SIZE_GRIP_RIGHT: &[u8] = include_bytes!("../assets/xp4/window/size-grip-right.rgba");
const TAB_PANE: &[u8] = include_bytes!("../assets/xp4/window/tab-pane.rgba");
const TAB_TOP_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/tab-top-disabled.rgba");
const TAB_TOP_FOCUSED: &[u8] = include_bytes!("../assets/xp4/window/tab-top-focused.rgba");
const TAB_TOP_HOT: &[u8] = include_bytes!("../assets/xp4/window/tab-top-hot.rgba");
const TAB_TOP_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/tab-top-normal.rgba");
const TAB_TOP_SELECTED: &[u8] = include_bytes!("../assets/xp4/window/tab-top-selected.rgba");
const TASKPANE_BUTTON_NORMAL_COLLAPSE: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-normal-collapse.rgba");
const TASKPANE_BUTTON_NORMAL_COLLAPSE_HOT: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-normal-collapse-hot.rgba");
const TASKPANE_BUTTON_NORMAL_EXPAND: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-normal-expand.rgba");
const TASKPANE_BUTTON_NORMAL_EXPAND_HOT: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-normal-expand-hot.rgba");
const TASKPANE_BUTTON_SPECIAL_COLLAPSE: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-special-collapse.rgba");
const TASKPANE_BUTTON_SPECIAL_COLLAPSE_HOT: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-special-collapse-hot.rgba");
const TASKPANE_BUTTON_SPECIAL_EXPAND: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-special-expand.rgba");
const TASKPANE_BUTTON_SPECIAL_EXPAND_HOT: &[u8] = include_bytes!("../assets/xp4/window/taskpane-button-special-expand-hot.rgba");
const TASKPANE_HEADER_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/taskpane-header-normal.rgba");
const TASKPANE_HEADER_SPECIAL: &[u8] = include_bytes!("../assets/xp4/window/taskpane-header-special.rgba");
const THROBBER: &[u8] = include_bytes!("../assets/xp4/window/throbber.rgba");
const TOOLBAR_BUTTON_CHECKED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-button-checked.rgba");
const TOOLBAR_BUTTON_HOT: &[u8] = include_bytes!("../assets/xp4/window/toolbar-button-hot.rgba");
const TOOLBAR_BUTTON_HOT_CHECKED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-button-hot-checked.rgba");
const TOOLBAR_BUTTON_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-button-pressed.rgba");
const TOOLBAR_PICTURE_BACK_HOT: &[u8] = include_bytes!("../assets/xp4/window/toolbar-picture-back-hot.rgba");
const TOOLBAR_PICTURE_BACK_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/toolbar-picture-back-normal.rgba");
const TOOLBAR_PICTURE_FOLDERS_HOT: &[u8] = include_bytes!("../assets/xp4/window/toolbar-picture-folders-hot.rgba");
const TOOLBAR_PICTURE_FOLDERS_NORMAL: &[u8] = include_bytes!("../assets/xp4/window/toolbar-picture-folders-normal.rgba");
const TOOLBAR_SEPARATOR: &[u8] = include_bytes!("../assets/xp4/window/toolbar-separator.rgba");
const TOOLBAR_SPLIT_ARROW_CHECKED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-arrow-checked.rgba");
const TOOLBAR_SPLIT_ARROW_DISABLED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-arrow-disabled.rgba");
const TOOLBAR_SPLIT_BUTTON_CHECKED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-button-checked.rgba");
const TOOLBAR_SPLIT_BUTTON_HOT: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-button-hot.rgba");
const TOOLBAR_SPLIT_BUTTON_HOT_CHECKED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-button-hot-checked.rgba");
const TOOLBAR_SPLIT_BUTTON_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-button-pressed.rgba");
const TOOLBAR_SPLIT_DROPDOWN_CHECKED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-dropdown-checked.rgba");
const TOOLBAR_SPLIT_DROPDOWN_HOT: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-dropdown-hot.rgba");
const TOOLBAR_SPLIT_DROPDOWN_HOT_CHECKED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-dropdown-hot-checked.rgba");
const TOOLBAR_SPLIT_DROPDOWN_PRESSED: &[u8] = include_bytes!("../assets/xp4/window/toolbar-split-dropdown-pressed.rgba");

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    xp("xp4/window/caption-active", CAPTION_ACTIVE), // 66x29 at 1x
    xp("xp4/window/caption-button-disabled", CAPTION_BUTTON_DISABLED), // 21x21 at 1x
    xp("xp4/window/caption-button-hot", CAPTION_BUTTON_HOT), // 21x21 at 1x
    xp("xp4/window/caption-button-inactive-disabled", CAPTION_BUTTON_INACTIVE_DISABLED), // 21x21 at 1x
    xp("xp4/window/caption-button-inactive-hot", CAPTION_BUTTON_HOT), // 21x21 at 1x
    xp("xp4/window/caption-button-inactive-normal", CAPTION_BUTTON_INACTIVE_NORMAL), // 21x21 at 1x
    xp("xp4/window/caption-button-inactive-pressed", CAPTION_BUTTON_INACTIVE_PRESSED), // 21x21 at 1x
    xp("xp4/window/caption-button-normal", CAPTION_BUTTON_NORMAL), // 21x21 at 1x
    xp("xp4/window/caption-button-pressed", CAPTION_BUTTON_INACTIVE_PRESSED), // 21x21 at 1x
    xp("xp4/window/caption-inactive", CAPTION_INACTIVE), // 66x29 at 1x
    xp("xp4/window/caption-maximized-active", CAPTION_MAXIMIZED_ACTIVE), // 66x29 at 1x
    xp("xp4/window/caption-maximized-inactive", CAPTION_MAXIMIZED_INACTIVE), // 66x29 at 1x
    xp("xp4/window/close-button-disabled", CLOSE_BUTTON_DISABLED), // 21x21 at 1x
    xp("xp4/window/close-button-hot", CLOSE_BUTTON_HOT), // 21x21 at 1x
    xp("xp4/window/close-button-inactive-disabled", CLOSE_BUTTON_DISABLED), // 21x21 at 1x
    xp("xp4/window/close-button-inactive-hot", CLOSE_BUTTON_HOT), // 21x21 at 1x
    xp("xp4/window/close-button-inactive-normal", CLOSE_BUTTON_INACTIVE_NORMAL), // 21x21 at 1x
    xp("xp4/window/close-button-inactive-pressed", CLOSE_BUTTON_INACTIVE_PRESSED), // 21x21 at 1x
    xp("xp4/window/close-button-normal", CLOSE_BUTTON_NORMAL), // 21x21 at 1x
    xp("xp4/window/close-button-pressed", CLOSE_BUTTON_INACTIVE_PRESSED), // 21x21 at 1x
    xp("xp4/window/combo-arrow-disabled", COMBO_ARROW_DISABLED), // 10x7 at 1x
    xp("xp4/window/combo-arrow-hot", COMBO_ARROW_HOT), // 10x7 at 1x
    xp("xp4/window/combo-arrow-normal", COMBO_ARROW_HOT), // 10x7 at 1x
    xp("xp4/window/combo-arrow-pressed", COMBO_ARROW_HOT), // 10x7 at 1x
    xp("xp4/window/combo-button-disabled", COMBO_BUTTON_DISABLED), // 15x16 at 1x
    xp("xp4/window/combo-button-hot", COMBO_BUTTON_HOT), // 15x16 at 1x
    xp("xp4/window/combo-button-normal", COMBO_BUTTON_NORMAL), // 15x16 at 1x
    xp("xp4/window/combo-button-pressed", COMBO_BUTTON_PRESSED), // 15x16 at 1x
    xp("xp4/window/frame-bottom-active", FRAME_BOTTOM_ACTIVE), // 49x5 at 1x
    xp("xp4/window/frame-bottom-inactive", FRAME_BOTTOM_INACTIVE), // 49x5 at 1x
    xp("xp4/window/frame-left-active", FRAME_LEFT_ACTIVE), // 5x31 at 1x
    xp("xp4/window/frame-left-inactive", FRAME_LEFT_INACTIVE), // 5x31 at 1x
    xp("xp4/window/frame-right-active", FRAME_RIGHT_ACTIVE), // 5x31 at 1x
    xp("xp4/window/frame-right-inactive", FRAME_RIGHT_INACTIVE), // 5x31 at 1x
    xp("xp4/window/glyph-close-disabled", GLYPH_CLOSE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-close-hot", GLYPH_CLOSE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-close-inactive-disabled", GLYPH_CLOSE_INACTIVE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-close-inactive-hot", GLYPH_CLOSE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-close-inactive-normal", GLYPH_CLOSE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-close-inactive-pressed", GLYPH_CLOSE_INACTIVE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-close-normal", GLYPH_CLOSE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-close-pressed", GLYPH_CLOSE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-help-disabled", GLYPH_HELP_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-help-hot", GLYPH_HELP_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-help-inactive-disabled", GLYPH_HELP_INACTIVE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-help-inactive-hot", GLYPH_HELP_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-help-inactive-normal", GLYPH_HELP_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-help-inactive-pressed", GLYPH_HELP_INACTIVE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-help-normal", GLYPH_HELP_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-help-pressed", GLYPH_HELP_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-disabled", GLYPH_MAXIMIZE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-hot", GLYPH_MAXIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-inactive-disabled", GLYPH_MAXIMIZE_INACTIVE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-inactive-hot", GLYPH_MAXIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-inactive-normal", GLYPH_MAXIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-inactive-pressed", GLYPH_MAXIMIZE_INACTIVE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-normal", GLYPH_MAXIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-maximize-pressed", GLYPH_MAXIMIZE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-disabled", GLYPH_MINIMIZE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-hot", GLYPH_MINIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-inactive-disabled", GLYPH_MINIMIZE_INACTIVE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-inactive-hot", GLYPH_MINIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-inactive-normal", GLYPH_MINIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-inactive-pressed", GLYPH_MINIMIZE_INACTIVE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-normal", GLYPH_MINIMIZE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-minimize-pressed", GLYPH_MINIMIZE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-restore-disabled", GLYPH_RESTORE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-restore-hot", GLYPH_RESTORE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-restore-inactive-disabled", GLYPH_RESTORE_INACTIVE_DISABLED), // 13x13 at 1x
    xp("xp4/window/glyph-restore-inactive-hot", GLYPH_RESTORE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-restore-inactive-normal", GLYPH_RESTORE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-restore-inactive-pressed", GLYPH_RESTORE_INACTIVE_PRESSED), // 13x13 at 1x
    xp("xp4/window/glyph-restore-normal", GLYPH_RESTORE_HOT), // 13x13 at 1x
    xp("xp4/window/glyph-restore-pressed", GLYPH_RESTORE_PRESSED), // 13x13 at 1x
    xp("xp4/window/go-arrow-hot", GO_ARROW_HOT), // 20x20 at 1x
    xp("xp4/window/go-arrow-normal", GO_ARROW_NORMAL), // 20x20 at 1x
    xp("xp4/window/header-background", HEADER_BACKGROUND), // 1x17 at 1x
    xp("xp4/window/header-item-hot", HEADER_ITEM_HOT), // 18x18 at 1x
    xp("xp4/window/header-item-normal", HEADER_ITEM_NORMAL), // 18x18 at 1x
    xp("xp4/window/header-item-pressed", HEADER_ITEM_PRESSED), // 18x18 at 1x
    xp("xp4/window/rebar-background", REBAR_BACKGROUND), // 320x13 at 1x
    xp("xp4/window/rebar-gripper", REBAR_GRIPPER), // 6x10 at 1x
    xp("xp4/window/scroll-arrow-down-disabled", SCROLL_ARROW_DOWN_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-down-hot", SCROLL_ARROW_DOWN_HOT), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-down-normal", SCROLL_ARROW_DOWN_NORMAL), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-down-pressed", SCROLL_ARROW_DOWN_PRESSED), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-left-disabled", SCROLL_ARROW_LEFT_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-left-hot", SCROLL_ARROW_LEFT_HOT), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-left-normal", SCROLL_ARROW_LEFT_NORMAL), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-left-pressed", SCROLL_ARROW_LEFT_PRESSED), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-right-disabled", SCROLL_ARROW_LEFT_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-right-hot", SCROLL_ARROW_RIGHT_HOT), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-right-normal", SCROLL_ARROW_RIGHT_NORMAL), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-right-pressed", SCROLL_ARROW_LEFT_PRESSED), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-up-disabled", SCROLL_ARROW_DOWN_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-up-hot", SCROLL_ARROW_DOWN_HOT), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-up-normal", SCROLL_ARROW_DOWN_NORMAL), // 17x17 at 1x
    xp("xp4/window/scroll-arrow-up-pressed", SCROLL_ARROW_DOWN_PRESSED), // 17x17 at 1x
    xp("xp4/window/scroll-glyph-down-disabled", SCROLL_GLYPH_DOWN_DISABLED), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-down-hot", SCROLL_GLYPH_DOWN_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-down-normal", SCROLL_GLYPH_DOWN_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-down-pressed", SCROLL_GLYPH_DOWN_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-left-disabled", SCROLL_GLYPH_LEFT_DISABLED), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-left-hot", SCROLL_GLYPH_LEFT_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-left-normal", SCROLL_GLYPH_LEFT_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-left-pressed", SCROLL_GLYPH_LEFT_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-right-disabled", SCROLL_GLYPH_RIGHT_DISABLED), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-right-hot", SCROLL_GLYPH_RIGHT_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-right-normal", SCROLL_GLYPH_RIGHT_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-right-pressed", SCROLL_GLYPH_RIGHT_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-up-disabled", SCROLL_GLYPH_UP_DISABLED), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-up-hot", SCROLL_GLYPH_UP_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-up-normal", SCROLL_GLYPH_UP_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-glyph-up-pressed", SCROLL_GLYPH_UP_HOT), // 9x9 at 1x
    xp("xp4/window/scroll-gripper-horizontal-disabled", SCROLL_GRIPPER_HORIZONTAL_DISABLED), // 8x8 at 1x
    xp("xp4/window/scroll-gripper-horizontal-hot", SCROLL_GRIPPER_HORIZONTAL_HOT), // 8x8 at 1x
    xp("xp4/window/scroll-gripper-horizontal-normal", SCROLL_GRIPPER_HORIZONTAL_NORMAL), // 8x8 at 1x
    xp("xp4/window/scroll-gripper-horizontal-pressed", SCROLL_GRIPPER_HORIZONTAL_PRESSED), // 8x8 at 1x
    xp("xp4/window/scroll-gripper-vertical-disabled", SCROLL_GRIPPER_HORIZONTAL_DISABLED), // 8x8 at 1x
    xp("xp4/window/scroll-gripper-vertical-hot", SCROLL_GRIPPER_VERTICAL_HOT), // 8x8 at 1x
    xp("xp4/window/scroll-gripper-vertical-normal", SCROLL_GRIPPER_VERTICAL_NORMAL), // 8x8 at 1x
    xp("xp4/window/scroll-gripper-vertical-pressed", SCROLL_GRIPPER_VERTICAL_PRESSED), // 8x8 at 1x
    xp("xp4/window/scroll-thumb-horizontal-disabled", SCROLL_THUMB_HORIZONTAL_DISABLED), // 22x15 at 1x
    xp("xp4/window/scroll-thumb-horizontal-hot", SCROLL_THUMB_HORIZONTAL_HOT), // 22x15 at 1x
    xp("xp4/window/scroll-thumb-horizontal-normal", SCROLL_THUMB_HORIZONTAL_NORMAL), // 22x15 at 1x
    xp("xp4/window/scroll-thumb-horizontal-pressed", SCROLL_THUMB_HORIZONTAL_PRESSED), // 22x15 at 1x
    xp("xp4/window/scroll-thumb-vertical-disabled", SCROLL_THUMB_VERTICAL_DISABLED), // 15x22 at 1x
    xp("xp4/window/scroll-thumb-vertical-hot", SCROLL_THUMB_VERTICAL_HOT), // 15x22 at 1x
    xp("xp4/window/scroll-thumb-vertical-normal", SCROLL_THUMB_VERTICAL_NORMAL), // 15x22 at 1x
    xp("xp4/window/scroll-thumb-vertical-pressed", SCROLL_THUMB_VERTICAL_PRESSED), // 15x22 at 1x
    xp("xp4/window/scroll-track-horizontal-disabled", SCROLL_TRACK_HORIZONTAL_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-track-horizontal-hot", SCROLL_TRACK_HORIZONTAL_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-track-horizontal-normal", SCROLL_TRACK_HORIZONTAL_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-track-horizontal-pressed", SCROLL_TRACK_HORIZONTAL_PRESSED), // 17x17 at 1x
    xp("xp4/window/scroll-track-vertical-disabled", SCROLL_TRACK_VERTICAL_DISABLED), // 17x17 at 1x
    xp("xp4/window/scroll-track-vertical-hot", SCROLL_TRACK_VERTICAL_HOT), // 17x17 at 1x
    xp("xp4/window/scroll-track-vertical-normal", SCROLL_TRACK_VERTICAL_HOT), // 17x17 at 1x
    xp("xp4/window/scroll-track-vertical-pressed", SCROLL_TRACK_VERTICAL_PRESSED), // 17x17 at 1x
    xp("xp4/window/size-grip-left", SIZE_GRIP_LEFT), // 32x8 at 1x
    xp("xp4/window/size-grip-right", SIZE_GRIP_RIGHT), // 32x8 at 1x
    xp("xp4/window/tab-pane", TAB_PANE), // 48x48 at 1x
    xp("xp4/window/tab-top-disabled", TAB_TOP_DISABLED), // 18x18 at 1x
    xp("xp4/window/tab-top-focused", TAB_TOP_FOCUSED), // 18x18 at 1x
    xp("xp4/window/tab-top-hot", TAB_TOP_HOT), // 18x18 at 1x
    xp("xp4/window/tab-top-normal", TAB_TOP_NORMAL), // 18x18 at 1x
    xp("xp4/window/tab-top-selected", TAB_TOP_SELECTED), // 18x18 at 1x
    xp("xp4/window/taskpane-button-normal-collapse", TASKPANE_BUTTON_NORMAL_COLLAPSE), // 21x23 at 1x
    xp("xp4/window/taskpane-button-normal-collapse-hot", TASKPANE_BUTTON_NORMAL_COLLAPSE_HOT), // 21x23 at 1x
    xp("xp4/window/taskpane-button-normal-expand", TASKPANE_BUTTON_NORMAL_EXPAND), // 21x23 at 1x
    xp("xp4/window/taskpane-button-normal-expand-hot", TASKPANE_BUTTON_NORMAL_EXPAND_HOT), // 21x23 at 1x
    xp("xp4/window/taskpane-button-special-collapse", TASKPANE_BUTTON_SPECIAL_COLLAPSE), // 21x23 at 1x
    xp("xp4/window/taskpane-button-special-collapse-hot", TASKPANE_BUTTON_SPECIAL_COLLAPSE_HOT), // 21x23 at 1x
    xp("xp4/window/taskpane-button-special-expand", TASKPANE_BUTTON_SPECIAL_EXPAND), // 21x23 at 1x
    xp("xp4/window/taskpane-button-special-expand-hot", TASKPANE_BUTTON_SPECIAL_EXPAND_HOT), // 21x23 at 1x
    xp("xp4/window/taskpane-header-normal", TASKPANE_HEADER_NORMAL), // 186x21 at 1x
    xp("xp4/window/taskpane-header-special", TASKPANE_HEADER_SPECIAL), // 186x21 at 1x
    xp("xp4/window/throbber", THROBBER), // 22x22 at 1x
    xp("xp4/window/toolbar-button-checked", TOOLBAR_BUTTON_CHECKED), // 20x23 at 1x
    xp("xp4/window/toolbar-button-hot", TOOLBAR_BUTTON_HOT), // 20x23 at 1x
    xp("xp4/window/toolbar-button-hot-checked", TOOLBAR_BUTTON_HOT_CHECKED), // 20x23 at 1x
    xp("xp4/window/toolbar-button-pressed", TOOLBAR_BUTTON_PRESSED), // 20x23 at 1x
    xp("xp4/window/toolbar-picture-back-hot", TOOLBAR_PICTURE_BACK_HOT), // 24x24 at 1x
    xp("xp4/window/toolbar-picture-back-normal", TOOLBAR_PICTURE_BACK_NORMAL), // 24x24 at 1x
    xp("xp4/window/toolbar-picture-folders-hot", TOOLBAR_PICTURE_FOLDERS_HOT), // 24x24 at 1x
    xp("xp4/window/toolbar-picture-folders-normal", TOOLBAR_PICTURE_FOLDERS_NORMAL), // 24x24 at 1x
    xp("xp4/window/toolbar-separator", TOOLBAR_SEPARATOR), // 8x5 at 1x
    xp("xp4/window/toolbar-split-arrow-checked", TOOLBAR_SPLIT_ARROW_CHECKED), // 5x3 at 1x
    xp("xp4/window/toolbar-split-arrow-disabled", TOOLBAR_SPLIT_ARROW_DISABLED), // 5x3 at 1x
    xp("xp4/window/toolbar-split-arrow-hot", TOOLBAR_SPLIT_ARROW_CHECKED), // 5x3 at 1x
    xp("xp4/window/toolbar-split-arrow-hot-checked", TOOLBAR_SPLIT_ARROW_CHECKED), // 5x3 at 1x
    xp("xp4/window/toolbar-split-arrow-normal", TOOLBAR_SPLIT_ARROW_CHECKED), // 5x3 at 1x
    xp("xp4/window/toolbar-split-arrow-pressed", TOOLBAR_SPLIT_ARROW_CHECKED), // 5x3 at 1x
    xp("xp4/window/toolbar-split-button-checked", TOOLBAR_SPLIT_BUTTON_CHECKED), // 24x23 at 1x
    xp("xp4/window/toolbar-split-button-hot", TOOLBAR_SPLIT_BUTTON_HOT), // 24x23 at 1x
    xp("xp4/window/toolbar-split-button-hot-checked", TOOLBAR_SPLIT_BUTTON_HOT_CHECKED), // 24x23 at 1x
    xp("xp4/window/toolbar-split-button-pressed", TOOLBAR_SPLIT_BUTTON_PRESSED), // 24x23 at 1x
    xp("xp4/window/toolbar-split-dropdown-checked", TOOLBAR_SPLIT_DROPDOWN_CHECKED), // 11x23 at 1x
    xp("xp4/window/toolbar-split-dropdown-hot", TOOLBAR_SPLIT_DROPDOWN_HOT), // 11x23 at 1x
    xp("xp4/window/toolbar-split-dropdown-hot-checked", TOOLBAR_SPLIT_DROPDOWN_HOT_CHECKED), // 11x23 at 1x
    xp("xp4/window/toolbar-split-dropdown-pressed", TOOLBAR_SPLIT_DROPDOWN_PRESSED), // 11x23 at 1x
];
