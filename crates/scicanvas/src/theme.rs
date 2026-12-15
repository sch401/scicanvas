//! 界面主题：浅色“石板”和深色“石墨”两套，跟随系统自动切换。
//!
//! egui 的 Style 管控件外观；Palette 放 egui 不认识的、本程序自己用的颜色
//! （工作区背景、表头行、选中列、项目管理器图标等）。

use eframe::egui::{self, vec2, Color32, FontFamily, FontId, Margin, Rounding, Shadow, Stroke, TextStyle, Theme};

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

/// 本程序自己用到的颜色。
#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub dark: bool,
    /// 强调色：当前窗口标题、选中状态、链接。
    pub accent: Color32,
    pub accent_fill: Color32,
    /// 强调色、危险色和深色遮罩上的文字与图标。
    pub on_accent: Color32,
    pub hud_bg: Color32,
    pub danger: Color32,
    pub error: Color32,
    pub warn: Color32,
    /// 多文档工作区的底色。
    pub workspace: Color32,
    pub canvas: Color32,
    pub mint: Color32,
    pub soft: Color32,
    pub grid: Color32,
    /// 工作表“长名称 / 单位 / 注释”三行的底色。
    pub meta_bg: Color32,
    /// 选中列的底色。
    pub sel_bg: Color32,
    pub meta_sel_bg: Color32,
    /// 项目管理器里“表”“图”标记的颜色。
    /// 次要文字。
    pub weak: Color32,
    /// 正文文字。
    pub ink: Color32,
    /// 功能区面板底色。
    pub panel: Color32,
    /// 标题栏和选项卡栏底色。
    pub chrome: Color32,
    pub search: Color32,
    pub keycap: Color32,
    /// 上下文选项卡（工作表 / 图形）的标识色。
    pub ctx: Color32,
    pub hover: Color32,
    pub hover_line: Color32,
    pub press: Color32,
    pub line: Color32,
    /// 文件页左侧导航底色。
    pub backstage: Color32,
    /// 子窗口内容底色。
    pub window: Color32,
    /// 当前子窗口标题栏（渐变左、右），其他子窗口标题栏。
    pub title: Color32,
    pub title2: Color32,
    pub title_in: Color32,
}

impl Palette {
    /// 遮罩和阴影：黑色加透明度，两个主题相同。
    pub fn scrim(&self, alpha: u8) -> Color32 {
        Color32::from_black_alpha(alpha)
    }

    pub fn on_accent_alpha(&self, alpha: u8) -> Color32 {
        Color32::from_rgba_unmultiplied(self.on_accent.r(), self.on_accent.g(), self.on_accent.b(), alpha)
    }
}

struct Tokens {
    dark: bool,
    ink: Color32,
    weak: Color32,
    accent: Color32,
    accent_fill: Color32,
    danger: Color32,
    error: Color32,
    warn: Color32,
    panel: Color32,
    window: Color32,
    workspace: Color32,
    field: Color32,
    stripe: Color32,
    line: Color32,
    line_strong: Color32,
    button: Color32,
    hover: Color32,
    hover_line: Color32,
    press: Color32,
    open: Color32,
    open_line: Color32,
    selection: Color32,
    meta_bg: Color32,
    sel_bg: Color32,
    meta_sel_bg: Color32,
    shadow: u8,
}

/// 浅色“石板”：白色窗口、冷灰面板、蓝色强调。
const LIGHT: Tokens = Tokens {
    dark: false,
    ink: hex(0x192C43),
    weak: hex(0x586B80),
    accent: hex(0x185DC7),
    accent_fill: hex(0x185DC7),
    danger: hex(0xC33348),
    error: hex(0xB22F46),
    warn: hex(0x895500),
    panel: hex(0xF5F8FC),
    window: hex(0xFFFFFF),
    workspace: hex(0xEAF0F7),
    field: hex(0xFFFFFF),
    stripe: hex(0xF7FAFD),
    line: hex(0xD9E2EE),
    line_strong: hex(0xBFCFE0),
    button: hex(0xF9FBFE),
    hover: hex(0xE9F2FF),
    hover_line: hex(0x8EB6F5),
    press: hex(0xCDE2FF),
    open: hex(0xEDF5FF),
    open_line: hex(0xB1D0FC),
    selection: hex(0xD0E6FF),
    meta_bg: hex(0xF0F5FA),
    sel_bg: hex(0xE3F0FF),
    meta_sel_bg: hex(0xC9E2FF),
    shadow: 38,
};

/// 深色“石墨”：深蓝灰底、柔和对比、亮蓝强调。
const DARK: Tokens = Tokens {
    dark: true,
    ink: hex(0xE4EDF9),
    weak: hex(0xABBDD1),
    accent: hex(0x89BAFF),
    accent_fill: hex(0x2363CD),
    danger: hex(0xC33348),
    error: hex(0xFF96A1),
    warn: hex(0xF7C570),
    panel: hex(0x152135),
    window: hex(0x1A293E),
    workspace: hex(0x0C1626),
    field: hex(0x101E32),
    stripe: hex(0x1E3048),
    line: hex(0x31455F),
    line_strong: hex(0x405B79),
    button: hex(0x223650),
    hover: hex(0x263F5F),
    hover_line: hex(0x507EAF),
    press: hex(0x2D527C),
    open: hex(0x233C5D),
    open_line: hex(0x3C608C),
    selection: hex(0x284D77),
    meta_bg: hex(0x20334B),
    sel_bg: hex(0x203E60),
    meta_sel_bg: hex(0x28537F),
    shadow: 110,
};

fn tokens(theme: Theme) -> &'static Tokens {
    match theme {
        Theme::Light => &LIGHT,
        Theme::Dark => &DARK,
    }
}

pub fn palette(theme: Theme) -> Palette {
    let t = tokens(theme);
    Palette {
        dark: t.dark,
        accent: t.accent,
        accent_fill: t.accent_fill,
        on_accent: Color32::WHITE,
        hud_bg: if t.dark {
            Color32::from_rgba_unmultiplied(30, 34, 42, 225)
        } else {
            Color32::from_rgba_unmultiplied(236, 240, 246, 225)
        },
        danger: t.danger,
        error: t.error,
        warn: t.warn,
        workspace: t.workspace,
        canvas: if t.dark { hex(0x122137) } else { hex(0xF0F4F9) },
        mint: hex(0x68E7D0),
        soft: if t.dark { hex(0x173F44) } else { hex(0xDDF6F2) },
        grid: if t.dark { hex(0x2A3E56) } else { hex(0xE4EBF3) },
        meta_bg: t.meta_bg,
        sel_bg: t.sel_bg,
        meta_sel_bg: t.meta_sel_bg,
        weak: t.weak,
        ink: t.ink,
        panel: if t.dark { hex(0x19293F) } else { t.window },
        search: if t.dark { hex(0x1C304B) } else { hex(0x223F68) },
        keycap: if t.dark { hex(0x354B69) } else { hex(0x3B5981) },
        chrome: if t.dark { hex(0x0A1528) } else { hex(0x102B54) },
        ctx: if t.dark { hex(0x62DFCB) } else { hex(0x00766B) },
        hover: t.hover,
        hover_line: t.hover_line,
        press: t.press,
        line: t.line,
        backstage: if t.dark { hex(0x101F35) } else { hex(0x153465) },
        window: t.window,
        title: t.accent,
        title2: if t.dark { hex(0x64E4CE) } else { hex(0x12AFAD) },
        title_in: if t.dark { hex(0x1B2D44) } else { hex(0xF7FAFD) },
    }
}

fn widget(bg: Color32, weak_bg: Color32, line: Stroke, fg: Color32, fg_width: f32) -> egui::style::WidgetVisuals {
    egui::style::WidgetVisuals {
        bg_fill: bg,
        weak_bg_fill: weak_bg,
        bg_stroke: line,
        rounding: Rounding::same(5.0),
        fg_stroke: Stroke::new(fg_width, fg),
        expansion: 0.0,
    }
}

fn visuals(t: &Tokens) -> egui::Visuals {
    let mut v = if t.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.override_text_color = None;
    v.panel_fill = t.panel;
    v.window_fill = t.window;
    v.window_stroke = Stroke::new(1.0_f32, t.line_strong);
    v.window_rounding = Rounding::same(10.0);
    v.window_shadow = Shadow {
        offset: vec2(0.0, 9.0),
        blur: 28.0,
        spread: 0.0,
        color: Color32::from_black_alpha(t.shadow),
    };
    v.popup_shadow = Shadow {
        offset: vec2(0.0, 3.0),
        blur: 18.0,
        spread: 0.0,
        color: Color32::from_black_alpha(t.shadow),
    };
    // 最上层窗口的标题栏用强调色淡底（取自 widgets.open.weak_bg_fill）
    v.window_highlight_topmost = true;
    v.menu_rounding = Rounding::same(8.0);
    v.faint_bg_color = t.stripe;
    v.extreme_bg_color = t.field;
    v.code_bg_color = t.stripe;
    v.hyperlink_color = t.accent;
    v.selection.bg_fill = t.selection;
    v.selection.stroke = Stroke::new(1.0_f32, t.accent);
    v.text_cursor.stroke = Stroke::new(2.0_f32, t.accent);
    v.striped = true;
    v.collapsing_header_frame = false;
    v.indent_has_left_vline = true;
    v.slider_trailing_fill = true;

    v.widgets.noninteractive = widget(t.window, t.panel, Stroke::new(1.0_f32, t.line), t.ink, 1.0);
    v.widgets.inactive = widget(t.button, t.button, Stroke::new(1.0_f32, t.line), t.ink, 1.0);
    v.widgets.hovered = widget(t.hover, t.hover, Stroke::new(1.0_f32, t.hover_line), t.ink, 1.5);
    v.widgets.active = widget(t.press, t.press, Stroke::new(1.0_f32, t.accent), t.ink, 1.5);
    v.widgets.open = widget(t.open, t.open, Stroke::new(1.0_f32, t.open_line), t.ink, 1.0);
    v
}

fn style(theme: Theme) -> egui::Style {
    let t = tokens(theme);
    let mut s = egui::Style {
        visuals: visuals(t),
        text_styles: [
            (TextStyle::Heading, FontId::new(size::HEADING, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(size::BODY, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(size::BODY, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(size::SMALL, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(size::MONO, FontFamily::Monospace)),
        ]
        .into(),
        ..Default::default()
    };
    s.spacing.item_spacing = vec2(7.0, 5.0);
    s.spacing.button_padding = vec2(8.0, 3.0);
    s.spacing.interact_size.y = 23.0;
    s.spacing.menu_margin = Margin::same(7.0);
    s.spacing.window_margin = Margin::same(10.0);
    s.spacing.indent = 14.0;
    s
}

/// 注册两套样式；egui 按系统深浅色自动选用。
pub fn install(ctx: &egui::Context) {
    ctx.set_style_of(Theme::Light, style(Theme::Light));
    ctx.set_style_of(Theme::Dark, style(Theme::Dark));
    ctx.options_mut(|o| o.fallback_theme = Theme::Light);
    ctx.set_theme(egui::ThemePreference::System);
}

pub fn palette_for(ctx: &egui::Context) -> Palette {
    palette(ctx.theme())
}
/// 直接按逻辑尺寸画出应用图标，避免小尺寸位图被放大。
pub fn brand_mark(painter: &egui::Painter, rect: egui::Rect, pal: &Palette) {
    let unit = rect.width() / 24.;
    let pt = |x, y| rect.min + vec2(x, y) * unit;
    painter.rect_filled(rect, 5.5 * unit, pal.accent_fill);
    let axis = Stroke::new(1.4 * unit, pal.on_accent_alpha(215));
    painter.line_segment([pt(4., 5.), pt(4., 20.)], axis);
    painter.line_segment([pt(4., 20.), pt(21., 20.)], axis);
    let points = [pt(5., 15.), pt(10., 10.), pt(14., 12.), pt(19., 5.)];
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], Stroke::new(1.7 * unit, pal.on_accent));
    }
    for p in points {
        painter.circle_filled(p, 1.65 * unit, pal.mint);
    }
}

/// 各面板的分组标题，避免调整整套出版画布的颜色和字体。
pub fn section(ui: &mut egui::Ui, title: &str) {
    let pal = palette_for(ui.ctx());
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(3., 15.), egui::Sense::hover());
        ui.painter().rect_filled(r, 1.5, pal.ctx);
        ui.label(egui::RichText::new(title).size(size::HEADING).strong().color(pal.ink));
    });
}

/// 界面字号档位，出版画布使用自身字号。
pub mod size {
    pub const MICRO: f32 = 10.5;
    pub const SMALL: f32 = 11.0;
    pub const LABEL: f32 = 11.5;
    pub const COMPACT: f32 = 12.0;
    pub const MONO_SMALL: f32 = 12.0;
    pub const MONO: f32 = 13.0;
    pub const BODY: f32 = 13.5;
    pub const BRAND: f32 = 17.;
    pub const MENU: f32 = 13.5;
    pub const HUD: f32 = 12.5;
    pub const HEADING: f32 = 15.0;
    pub const INPUT: f32 = 15.0;
    pub const TITLE: f32 = 22.0;
    pub const OVERLAY: f32 = 24.0;
}

#[cfg(test)]
mod consistency_tests {
    use super::*;
    fn contrast(a: Color32, b: Color32) -> f32 {
        let lum = |c: Color32| {
            let linear = |v: u8| {
                let v = f32::from(v) / 255.;
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
        };
        let (a, b) = (lum(a), lum(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn semantic_colors_have_readable_contrast_in_both_themes() {
        for theme in [Theme::Light, Theme::Dark] {
            let p = palette(theme);
            for color in [p.accent_fill, p.danger] {
                assert!(contrast(color, Color32::WHITE) >= 4.5, "{theme:?} {color:?}");
            }
            for color in [p.error, p.warn, p.weak] {
                assert!(
                    contrast(color, p.window) >= 4.5,
                    "{theme:?} {color:?}: {}",
                    contrast(color, p.window)
                );
            }
            assert!(contrast(p.ink, p.window) >= 7.);
        }
    }
    #[test]
    fn overlay_and_accent_tokens_preserve_existing_colors() {
        for (theme, expected) in [
            (Theme::Light, Color32::from_rgba_unmultiplied(236, 240, 246, 225)),
            (Theme::Dark, Color32::from_rgba_unmultiplied(30, 34, 42, 225)),
        ] {
            let pal = palette(theme);
            assert_eq!(pal.hud_bg, expected);
            assert_eq!(pal.on_accent, Color32::WHITE);
            assert_eq!(pal.scrim(110), Color32::from_black_alpha(110));
            assert_eq!(
                pal.on_accent_alpha(105),
                Color32::from_rgba_unmultiplied(255, 255, 255, 105)
            );
        }
    }
    #[test]
    fn interface_colors_and_type_sizes_use_named_tokens() {
        fn scan(dir: &std::path::Path) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.file_name().is_some_and(|n| n == "_gpt_session") {
                    continue;
                }
                if path.is_dir() {
                    scan(&path);
                    continue;
                }
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                if path.file_name().is_some_and(|n| n == "theme.rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap();
                let exempt = path.components().any(|c| c.as_os_str() == "icons")
                    || path
                        .file_name()
                        .is_some_and(|n| ["plot.rs", "export.rs"].iter().any(|v| n == *v));
                for pattern in [
                    "Color32::from_rgb(",
                    "Color32::from_rgba_unmultiplied(",
                    "Color32::from_gray(",
                    "Color32::WHITE",
                    "Color32::BLACK",
                    "from_white_alpha(",
                    "from_black_alpha(",
                    "from_rgba_premultiplied(",
                ] {
                    assert!(
                        exempt || !text.contains(pattern),
                        "界面颜色应使用 theme：{} {pattern}",
                        path.display()
                    );
                }
                for pattern in ["FontId::proportional(", "FontId::monospace(", ".size("] {
                    for rest in text.split(pattern).skip(1) {
                        assert!(
                            !rest.trim_start().starts_with(|c: char| c.is_ascii_digit()),
                            "字号应使用 theme：{} {pattern}",
                            path.display()
                        );
                    }
                }
            }
        }
        scan(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    }
}

pub mod space {
    pub const CONTROL_GAP: f32 = 6.;
    pub const XS: f32 = 4.;
    pub const S: f32 = 8.;
    pub const M: f32 = 12.;
    pub const L: f32 = 16.;
}

pub mod dialog {
    pub const SMALL: f32 = 404.;
    pub const MEDIUM: f32 = 480.;
    pub const LARGE: f32 = 640.;
    pub const LABEL_WIDTH: f32 = 104.;
}
