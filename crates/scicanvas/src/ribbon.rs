//! 选项卡式功能区（类似 Word）、文件页和 Ctrl+K 命令面板。
//!
//! 这里只负责显示和收集点击：被点击的命令 id 写进 `clicked`，由 app.rs 在绘制结束后执行。
//! 这样渲染时只需要只读地访问程序状态。

use eframe::egui::{self, vec2, Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Stroke};

use crate::app::SciApp;
use crate::commands::{self, Command};
use crate::icons;
use crate::theme::Palette;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ctx {
    Book,
    Graph,
}

pub enum Item {
    /// 大按钮：图标在上，文字在下。
    Big(&'static str),
    /// 一列小按钮（最多三个）。
    Smalls(&'static [&'static str]),
    /// 展开的图类型画廊（带缩略图）。
    Gallery(&'static [&'static str]),
    Scales,
}

pub struct Group {
    pub label: &'static str,
    pub items: &'static [Item],
}

pub struct Tab {
    pub id: &'static str,
    pub label: &'static str,
    /// 上下文选项卡：只在激活对应窗口时出现。
    pub ctx: Option<Ctx>,
    pub groups: &'static [Group],
}

use Item::*;

pub(crate) const PLOT_TYPES: &[&str] = &[
    "plot.linesym",
    "plot.line",
    "plot.scatter",
    "plot.bar",
    "plot.spline",
    "plot.spline_symbol",
    "plot.step_horizontal",
    "plot.step_vertical",
    "plot.offset_line",
    "plot.waterfall",
    "plot.line_series",
    "plot.function",
    "plot.column_scatter",
    "plot.bubble",
    "plot.color_scatter",
    "plot.bubble_color",
    "plot.error_band",
    "plot.stacked_bar",
    "plot.percent_stacked_bar",
    "plot.floating_bar",
    "plot.horizontal_bar",
    "plot.stacked_horizontal_bar",
    "plot.percent_stacked_horizontal_bar",
    "plot.vertical_drop",
    "plot.area",
    "plot.stacked_area",
    "plot.fill_between",
    "plot.histogram",
    "plot.qq",
    "plot.box",
    "plot.violin",
    "plot.pie",
    "plot.polar_line",
    "plot.polar_scatter",
];

pub(crate) const PLOT_CATEGORIES: &[(&str, &[&str])] = &[
    (
        "线",
        &[
            "plot.line",
            "plot.linesym",
            "plot.spline",
            "plot.spline_symbol",
            "plot.step_horizontal",
            "plot.step_vertical",
            "plot.offset_line",
            "plot.waterfall",
            "plot.line_series",
            "plot.function",
        ],
    ),
    (
        "点",
        &[
            "plot.scatter",
            "plot.column_scatter",
            "plot.bubble",
            "plot.color_scatter",
            "plot.bubble_color",
            "plot.error_band",
        ],
    ),
    (
        "柱/条",
        &[
            "plot.bar",
            "plot.stacked_bar",
            "plot.percent_stacked_bar",
            "plot.floating_bar",
            "plot.horizontal_bar",
            "plot.stacked_horizontal_bar",
            "plot.percent_stacked_horizontal_bar",
            "plot.vertical_drop",
        ],
    ),
    ("面积", &["plot.area", "plot.stacked_area", "plot.fill_between"]),
    ("统计", &["plot.histogram", "plot.qq", "plot.box", "plot.violin"]),
    ("专业", &["plot.pie", "plot.polar_line", "plot.polar_scatter"]),
];

pub static TABS: &[Tab] = &[
    Tab {
        id: "home",
        label: "开始",
        ctx: None,
        groups: &[
            Group {
                label: "项目",
                items: &[
                    Big("book.new"),
                    Smalls(&["graph.new", "note.new", "project.folder.new"]),
                    Smalls(&["file.open", "file.save", "file.import"]),
                ],
            },
            Group {
                label: "编辑",
                items: &[
                    Smalls(&["edit.undo", "edit.redo"]),
                    Smalls(&["edit.copy", "edit.paste", "edit.clear"]),
                ],
            },
            Group {
                label: "快速绘图",
                items: &[Big("plot.linesym"), Smalls(&["plot.line", "plot.scatter", "plot.bar"])],
            },
            Group {
                label: "分析",
                items: &[Big("fit.linear"), Smalls(&["math.smooth", "stats.columns"])],
            },
            Group {
                label: "窗口",
                items: &[Smalls(&["win.cascade", "win.tile", "win.minall"])],
            },
        ],
    },
    Tab {
        id: "plot",
        label: "绘图",
        ctx: None,
        groups: &[
            Group {
                label: "二维图",
                items: &[Gallery(PLOT_TYPES), Big("plot.builder")],
            },
            Group {
                label: "多面板",
                items: &[Smalls(&[
                    "plot.panels_stacked",
                    "plot.panels_side",
                    "plot.panels_grid4",
                ])],
            },
            Group {
                label: "图形",
                items: &[
                    Big("graph.props"),
                    Smalls(&["graph.export", "graph.export_pdf", "graph.export_png"]),
                    Smalls(&["graph.copy"]),
                ],
            },
            Group {
                label: "模板",
                items: &[Smalls(&[
                    "graph.template.save",
                    "graph.template.apply",
                    "graph.template.batch",
                ])],
            },
        ],
    },
    Tab {
        id: "analysis",
        label: "分析",
        ctx: None,
        groups: &[
            Group {
                label: "数据选择",
                items: &[Big("analysis.curves")],
            },
            Group {
                label: "拟合",
                items: &[
                    Big("fit.linear"),
                    Big("fit.poly"),
                    Big("fit.nonlinear"),
                    Smalls(&["fit.global", "fit.peaks", "fit.mlr"]),
                    Smalls(&["fit.compare", "fit.calibration", "fit.reports"]),
                ],
            },
            Group {
                label: "数学",
                items: &[
                    Smalls(&["math.smooth", "math.diff", "math.integ"]),
                    Smalls(&["math.norm", "math.interp", "math.colmath"]),
                    Smalls(&["math.average", "math.diff_sg"]),
                ],
            },
            Group {
                label: "信号处理",
                items: &[
                    Big("signal.baseline"),
                    Big("signal.peaks"),
                    Smalls(&["signal.fft", "signal.ifft", "signal.filter"]),
                    Smalls(&["signal.convolve", "signal.correlate"]),
                ],
            },
        ],
    },
    Tab {
        id: "stats",
        label: "统计",
        ctx: None,
        groups: &[
            Group {
                label: "描述统计",
                items: &[
                    Big("stats.columns"),
                    Big("stats.rows"),
                    Big("stats.frequency"),
                    Smalls(&["stats.whole", "stats.compare", "stats.summary"]),
                ],
            },
            Group {
                label: "假设检验",
                items: &[
                    Big("stats.ttest"),
                    Big("stats.anova"),
                    Big("stats.anova2"),
                    Big("stats.correlation"),
                ],
            },
            Group {
                label: "数据检验",
                items: &[
                    Big("stats.normality"),
                    Big("stats.grubbs"),
                    Big("stats.dixon"),
                    Big("stats.ks2"),
                ],
            },
        ],
    },
    Tab {
        id: "sheet",
        label: "工作表",
        ctx: Some(Ctx::Book),
        groups: &[
            Group {
                label: "选区",
                items: &[
                    Smalls(&["edit.copy", "edit.paste", "edit.clear"]),
                    Smalls(&["edit.find", "edit.replace"]),
                ],
            },
            Group {
                label: "列角色",
                items: &[
                    Smalls(&["col.setX", "col.setY", "col.setZ"]),
                    Smalls(&["col.setXError", "col.setYError", "col.setLabel"]),
                    Smalls(&["col.setIgnore"]),
                ],
            },
            Group {
                label: "行",
                items: &[Smalls(&["row.insert", "row.delete"])],
            },
            Group {
                label: "列",
                items: &[
                    Big("col.props"),
                    Big("col.setvalues"),
                    Big("col.fill"),
                    Smalls(&["col.insert", "col.delete", "data.recalc"]),
                    Smalls(&["col.clear", "col.left", "col.right"]),
                ],
            },
            Group {
                label: "排序",
                items: &[Smalls(&["sort.asc", "sort.desc", "sort.custom"])],
            },
            Group {
                label: "变换",
                items: &[
                    Smalls(&["book.transpose", "sheet.stack", "sheet.split"]),
                    Smalls(&["sheet.reduce", "sheet.freeze", "sheet.unfreeze"]),
                ],
            },
            Group {
                label: "模板",
                items: &[Smalls(&["book.template.save", "book.template.open"])],
            },
            Group {
                label: "导出",
                items: &[Smalls(&["book.export_csv", "project.export_xlsx"])],
            },
            Group {
                label: "绘图",
                items: &[Big("plot.linesym"), Smalls(&["plot.line", "plot.scatter", "plot.bar"])],
            },
        ],
    },
    Tab {
        id: "graph",
        label: "图形",
        ctx: Some(Ctx::Graph),
        groups: &[
            Group {
                label: "图类型",
                items: &[Gallery(PLOT_TYPES)],
            },
            Group {
                label: "坐标轴",
                items: &[
                    Scales,
                    Smalls(&["graph.grid", "graph.reference.vertical", "graph.reference.horizontal"]),
                ],
            },
            Group {
                label: "图例与标签",
                items: &[Smalls(&["graph.legend", "graph.labels", "graph.legend.auto"])],
            },
            Group {
                label: "标注",
                items: &[
                    Smalls(&["graph.text.add", "graph.text.manage", "graph.shape.line"]),
                    Smalls(&["graph.shape.rect", "graph.shape.ellipse", "graph.shape.arrow"]),
                ],
            },
            Group {
                label: "设置",
                items: &[
                    Smalls(&["graph.props", "layer.contents", "graph.themes"]),
                    Smalls(&["layer.add", "layer.remove"]),
                    Smalls(&["graph.style.copy", "graph.style.paste"]),
                ],
            },
            Group {
                label: "导出",
                items: &[
                    Smalls(&["graph.export", "graph.export_pdf", "graph.export_png"]),
                    Smalls(&["graph.export_tiff", "graph.export_batch", "graph.copy"]),
                ],
            },
        ],
    },
    Tab {
        id: "view",
        label: "视图",
        ctx: None,
        groups: &[
            Group {
                label: "主题",
                items: &[Smalls(&["theme.light", "theme.dark", "theme.system"])],
            },
            Group {
                label: "显示",
                items: &[Big("view.explorer"), Smalls(&["ribbon.toggle"])],
            },
            Group {
                label: "窗口",
                items: &[
                    Smalls(&["win.cascade", "win.tile", "win.minall"]),
                    Smalls(&["win.showall", "win.hideall", "win.reset"]),
                ],
            },
            Group {
                label: "帮助",
                items: &[Big("help.show"), Smalls(&["palette.open", "help.about"])],
            },
        ],
    },
];

const QAT: &[&str] = &[
    "book.new",
    "file.import",
    "file.save",
    "edit.undo",
    "edit.redo",
    "graph.export",
];
const BACKSTAGE_NAV: &[&str] = &[
    "project.new",
    "book.new",
    "book.template.open",
    "",
    "file.open",
    "file.recent",
    "file.save",
    "file.saveas",
    "file.import",
    "",
    "graph.export",
    "graph.export_pdf",
    "graph.export_png",
    "graph.export_tiff",
    "graph.export_batch",
    "project.export_xlsx",
    "book.export_csv",
    "note.export",
    "",
    "help.show",
    "help.about",
    "",
    "project.reset",
    "app.quit",
];

pub struct PaletteState {
    pub query: String,
    pub sel: usize,
    pub focus: bool,
}

/// 功能区自己的界面状态。
pub struct UiState {
    pub tab: &'static str,
    pub collapsed: bool,
    /// 折叠时单击选项卡临时弹出的面板。
    pub flyout: bool,
    pub backstage: bool,
    pub(crate) recent_open: Option<usize>,
    pub palette: Option<PaletteState>,
    /// 上一帧选项卡栏所在区域，用来判断是否点在弹出面板外面。
    tab_rect: Rect,
}

impl Default for UiState {
    fn default() -> Self {
        UiState {
            tab: "home",
            collapsed: false,
            flyout: false,
            backstage: false,
            recent_open: None,
            palette: None,
            tab_rect: Rect::NOTHING,
        }
    }
}

impl UiState {
    pub fn open_palette(&mut self) {
        self.backstage = false;
        self.palette = Some(PaletteState {
            query: String::new(),
            sel: 0,
            focus: true,
        });
    }

    pub fn toggle_collapsed(&mut self) {
        self.collapsed = !self.collapsed;
        self.flyout = false;
    }
}

fn visible_tabs(ctx: Option<Ctx>) -> impl Iterator<Item = &'static Tab> {
    TABS.iter().filter(move |t| t.ctx.is_none() || t.ctx == ctx)
}

/// 绘制标题栏、选项卡栏和功能区。被点击的命令写进 `clicked`。
pub fn show(ctx: &egui::Context, app: &SciApp, st: &mut UiState, pal: &Palette, clicked: &mut Option<&'static str>) {
    icons::install_loaders(ctx);
    let active_ctx = app.active_ctx();
    if !visible_tabs(active_ctx).any(|t| t.id == st.tab) {
        st.tab = "home";
    }
    let dark = pal.dark;

    egui::TopBottomPanel::top("ribbon")
        .frame(egui::Frame::none().fill(pal.panel))
        .show_separator_line(false)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(4.0, 0.0);
            // 标题栏：快速访问 + 名称 + 搜索 + 窗口按钮；空白处拖动移窗、双击最大化
            let title_rect = Rect::from_min_size(
                ui.cursor().min,
                vec2(ui.available_width(), crate::chrome::CAPTION_HEIGHT),
            );
            crate::chrome::store_caption(ctx, title_rect);
            crate::chrome::drag_area(ui, title_rect);
            ui.painter().rect_filled(title_rect, 0., pal.chrome);
            ui.allocate_ui_with_layout(title_rect.size(), Layout::left_to_right(Align::Center), |ui| {
                ui.add_space(crate::theme::space::M);
                let (logo, _) = ui.allocate_exact_size(vec2(25., 25.), Sense::hover());
                crate::theme::brand_mark(ui.painter(), logo, pal);
                ui.add_space(2.);
                ui.label(
                    RichText::new("SciCanvas")
                        .size(crate::theme::size::BRAND)
                        .strong()
                        .color(pal.on_accent),
                );
                ui.add_space(crate::theme::space::S);
                let (divider, _) = ui.allocate_exact_size(vec2(1., 19.), Sense::hover());
                ui.painter().rect_filled(divider, 0., pal.on_accent_alpha(56));
                ui.add_space(4.);
                for id in QAT {
                    if let Some(c) = commands::find(id) {
                        if icon_button(ui, app, c, pal).clicked() {
                            *clicked = Some(c.id);
                        }
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if crate::chrome::buttons(ui, pal) {
                        *clicked = Some("app.quit");
                    }
                    ui.add_space(crate::theme::space::M);
                    if command_search(ui, pal).clicked() {
                        *clicked = Some("palette.open");
                    }
                    if ui.available_width() > 96. {
                        let slot = ui.available_rect_before_wrap().shrink2(vec2(10., 0.));
                        let title = app.doc_title();
                        let label = egui::WidgetText::from(RichText::new(&title).color(pal.on_accent_alpha(222)));
                        let galley = label.into_galley(
                            ui,
                            Some(egui::TextWrapMode::Truncate),
                            slot.width(),
                            egui::TextStyle::Body,
                        );
                        let half = galley.size().x / 2.;
                        let center = title_rect.center().x.max(slot.left() + half).min(slot.right() - half);
                        ui.painter().with_clip_rect(slot).galley(
                            egui::pos2(center - half, title_rect.center().y - galley.size().y / 2.),
                            galley,
                            pal.on_accent,
                        );
                    }
                });
            });

            // 选项卡栏
            let tabs_resp = ui.horizontal(|ui| {
                ui.add_space(crate::theme::space::S);
                if file_tab(ui, pal).clicked() {
                    st.backstage = true;
                    st.palette = None;
                }
                for t in visible_tabs(active_ctx) {
                    let r = tab_button(ui, t, st.tab == t.id, pal);
                    if r.clicked() {
                        st.tab = t.id;
                        if st.collapsed {
                            st.flyout = true;
                        }
                    }
                    if r.double_clicked() {
                        st.toggle_collapsed();
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.add_space(crate::theme::space::S);
                    let name = if st.collapsed { "chevrondown" } else { "chevron" };
                    let b = egui::ImageButton::new(icons::icon(name, dark).fit_to_exact_size(vec2(14.0, 14.0)))
                        .frame(false);
                    if ui
                        .add(b)
                        .on_hover_text(if st.collapsed {
                            "展开功能区（Ctrl+F1）"
                        } else {
                            "折叠功能区（Ctrl+F1）"
                        })
                        .clicked()
                    {
                        st.toggle_collapsed();
                    }
                });
            });
            st.tab_rect = tabs_resp.response.rect;

            if !st.collapsed {
                panel(ui, app, st.tab, pal, clicked);
            }
        });

    // 折叠状态下单击选项卡：临时弹出面板
    if st.collapsed && st.flyout {
        let pos = st.tab_rect.left_bottom();
        let area = egui::Area::new(egui::Id::new("ribbon-flyout"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ctx, |ui| {
                ui.set_width(ctx.screen_rect().width());
                panel(ui, app, st.tab, pal, clicked);
            });
        let outside = press_outside_transient(ctx, area.response.layer_id, &[area.response.rect, st.tab_rect]);
        if outside || clicked.is_some() {
            st.flyout = false;
        }
    }
}

fn command_search(ui: &mut egui::Ui, pal: &Palette) -> egui::Response {
    let w = (ui.available_width() * 0.48).clamp(28., 250.);
    let (r, resp) = ui.allocate_exact_size(vec2(w, 27.), Sense::click());
    let p = ui.painter();
    p.rect(
        r,
        7.,
        if resp.hovered() { pal.keycap } else { pal.search },
        Stroke::new(1.0_f32, pal.keycap),
    );
    let ic = egui::pos2(r.left() + 14., r.center().y);
    icons::icon("search", true).paint_at(ui, Rect::from_center_size(ic, vec2(16., 16.)));
    if w > 105. {
        p.text(
            ic + vec2(15., 0.),
            Align2::LEFT_CENTER,
            "搜索命令",
            FontId::proportional(crate::theme::size::COMPACT),
            pal.on_accent_alpha(220),
        );
    }
    if w > 155. {
        let key = Rect::from_center_size(r.right_center() - vec2(30., 0.), vec2(48., 18.));
        p.rect_filled(key, 4., pal.keycap);
        p.text(
            key.center(),
            Align2::CENTER_CENTER,
            "Ctrl+K",
            FontId::monospace(crate::theme::size::SMALL),
            pal.on_accent,
        );
    }
    resp.on_hover_text("搜索任何命令（Ctrl+K）")
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn panel(ui: &mut egui::Ui, app: &SciApp, tab_id: &str, pal: &Palette, clicked: &mut Option<&'static str>) {
    let Some(tab) = TABS.iter().find(|t| t.id == tab_id) else {
        return;
    };
    egui::Frame::none()
        .fill(pal.panel)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .inner_margin(egui::Margin {
            left: 10.0,
            right: 10.0,
            top: 4.0,
            bottom: 2.0,
        })
        .show(ui, |ui| {
            let available = ui.available_width();
            let preview_count = gallery_preview_count(ui, tab, available);
            let widths: Vec<_> = tab
                .groups
                .iter()
                .map(|group| group_width(ui, group, preview_count))
                .collect();
            let spacing = 12.0;
            let total = widths.iter().sum::<f32>() + spacing * widths.len().saturating_sub(1) as f32;
            let visible = if total <= available {
                widths.len()
            } else {
                let mut used = 0.0;
                let mut count = 0;
                for width in widths {
                    let next = used + if count == 0 { 0.0 } else { spacing } + width;
                    if next + spacing + 105.0 > available {
                        break;
                    }
                    used = next;
                    count += 1;
                }
                count
            };
            ui.set_min_width(available);
            ui.horizontal_top(|ui| {
                ui.set_min_height(92.0);
                for (index, group_item) in tab.groups.iter().take(visible).enumerate() {
                    if index > 0 {
                        ui.separator();
                    }
                    group(ui, app, group_item, preview_count, pal, clicked);
                }
                if visible < tab.groups.len() {
                    if visible > 0 {
                        ui.separator();
                    }
                    overflow_group(ui, app, &tab.groups[visible..], pal, clicked);
                }
            });
        });
}

fn group(
    ui: &mut egui::Ui,
    app: &SciApp,
    g: &Group,
    preview_count: usize,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
        let items = ui.horizontal_top(|ui| {
            ui.set_min_height(72.0);
            for it in g.items {
                match it {
                    Big(id) => {
                        if let Some(c) = commands::find(id) {
                            if big_button(ui, app, c, pal).clicked() {
                                *clicked = Some(c.id);
                            }
                        }
                    }
                    Smalls(ids) => {
                        ui.vertical(|ui| {
                            for id in *ids {
                                if let Some(c) = commands::find(id) {
                                    if small_button(ui, app, c, pal, clicked, false).clicked() {
                                        *clicked = Some(c.id);
                                    }
                                }
                            }
                        });
                    }
                    Gallery(ids) => plot_gallery(ui, ids, preview_count, app, pal, clicked),
                    Scales => {
                        ui.vertical(|ui| {
                            scale_menu(ui, true, app, clicked);
                            scale_menu(ui, false, app, clicked);
                            if let Some(command) = commands::find("graph.reference.manage") {
                                if small_button(ui, app, command, pal, clicked, false).clicked() {
                                    *clicked = Some(command.id);
                                }
                            }
                        });
                    }
                }
            }
        });
        let w = items.response.rect.width().max(40.0);
        ui.add_space((72.0 - items.response.rect.height()).max(0.0));
        let (rect, _) = ui.allocate_exact_size(vec2(w, 16.0), Sense::hover());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            g.label,
            FontId::proportional(crate::theme::size::SMALL),
            pal.weak,
        );
    });
}

fn text_width(ui: &egui::Ui, text: &str, font: FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), font, ui.visuals().text_color())
        .size()
        .x
}

fn menu_width(ui: &egui::Ui, text: &str) -> f32 {
    let font = egui::TextStyle::Button.resolve(ui.style());
    text_width(ui, text, font) + 2.0 * ui.spacing().button_padding.x + 12.0
}

fn group_width(ui: &egui::Ui, group: &Group, preview_count: usize) -> f32 {
    let font = FontId::proportional(crate::theme::size::COMPACT);
    let widths = group.items.iter().map(|item| match item {
        Big(id) => commands::find(id).map_or(0.0, |c| (text_width(ui, c.label, font.clone()) + 14.0).max(58.0)),
        Smalls(ids) => ids
            .iter()
            .filter_map(|id| commands::find(id))
            .map(|c| text_width(ui, c.label, font.clone()) + 34.0)
            .fold(0.0, f32::max),
        Scales => menu_width(ui, "X 刻度类型").max(
            commands::find("graph.reference.manage")
                .map_or(0.0, |command| text_width(ui, command.label, font.clone()) + 34.0),
        ),
        Gallery(ids) => {
            let tiles = ids
                .iter()
                .take(preview_count)
                .filter_map(|id| commands::find(id))
                .map(|command| gallery_tile_width(ui, command) + 2.0)
                .sum::<f32>();
            tiles + menu_width(ui, "▾") + 4.0
        }
    });
    (widths.sum::<f32>() + 2.0 * group.items.len().saturating_sub(1) as f32 + 6.0).max(40.0)
}

fn gallery_tile_width(ui: &egui::Ui, command: &Command) -> f32 {
    (text_width(ui, command.label, FontId::proportional(crate::theme::size::LABEL)) + 12.0).max(72.0)
}

fn gallery_preview_count(ui: &egui::Ui, tab: &Tab, available: f32) -> usize {
    let Some((index, ids)) = tab.groups.iter().enumerate().find_map(|(index, group)| {
        group.items.iter().find_map(|item| match item {
            Gallery(ids) => Some((index, *ids)),
            _ => None,
        })
    }) else {
        return 0;
    };
    let widths: Vec<_> = tab.groups.iter().map(|group| group_width(ui, group, 0)).collect();
    let total = widths.iter().sum::<f32>() + 12.0 * widths.len().saturating_sub(1) as f32;
    let prefix = widths[..=index].iter().sum::<f32>() + 12.0 * index as f32;
    let mut cumulative = Vec::with_capacity(ids.len() + 1);
    cumulative.push(0.0);
    for id in ids {
        let width = commands::find(id).map_or(0.0, |command| gallery_tile_width(ui, command) + 2.0);
        cumulative.push(cumulative.last().copied().unwrap_or_default() + width);
    }
    let preferred = ids.len().min(4);
    let budget = if tab.id == "graph" || total + cumulative[preferred] <= available {
        (available - total).max(0.0)
    } else {
        (available - prefix - 117.0).max(0.0)
    };
    let limit = ids.len();
    (0..=limit)
        .rev()
        .find(|&count| cumulative[count] <= budget)
        .unwrap_or(0)
}

fn plot_gallery(
    ui: &mut egui::Ui,
    ids: &'static [&'static str],
    preview_count: usize,
    app: &SciApp,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
) {
    egui::Frame::none()
        .fill(pal.title_in)
        .stroke(Stroke::new(1.0_f32, pal.line))
        .rounding(7.0)
        .inner_margin(2.0)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                for id in ids.iter().take(preview_count) {
                    if let Some(command) = commands::find(id) {
                        if gallery_tile(ui, app, command, pal, clicked, None, false).clicked() {
                            *clicked = Some(command.id);
                        }
                    }
                }
                ui.vertical(|ui| {
                    ui.add_space(crate::theme::space::L);
                    plot_menu(ui, ids, app, pal, clicked);
                });
            });
        });
}

fn thumbnail_grid(
    ui: &mut egui::Ui,
    ids: &'static [&'static str],
    app: &SciApp,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
) {
    let _ = ids;
    let tile_width = PLOT_CATEGORIES
        .iter()
        .flat_map(|(_, ids)| *ids)
        .filter_map(|id| commands::find(id))
        .map(|command| gallery_tile_width(ui, command))
        .fold(72.0_f32, f32::max);
    let height = (ui.ctx().screen_rect().height() - 150.0).clamp(120.0, 540.0);
    // 图库按每次滚轮的实际距离移动，停下后小图块不会在按下和松开之间滑走。
    let viewport = Rect::from_min_size(
        ui.cursor().min,
        vec2(3. * tile_width + 2. * crate::theme::space::XS, height),
    );
    if ui.rect_contains_pointer(viewport) {
        ui.input_mut(|input| input.smooth_scroll_delta.y = input.raw_scroll_delta.y);
    }
    egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
        for (category, ids) in PLOT_CATEGORIES {
            ui.label(egui::RichText::new(*category).strong().color(pal.accent));
            egui::Grid::new(("plot-menu-grid", category))
                .num_columns(3)
                .min_col_width(tile_width)
                .spacing(vec2(crate::theme::space::XS, crate::theme::space::XS))
                .show(ui, |ui| {
                    for (index, id) in ids.iter().enumerate() {
                        if let Some(command) = commands::find(id) {
                            let response = gallery_tile(ui, app, command, pal, clicked, Some(tile_width), true);
                            #[cfg(test)]
                            ui.data_mut(|data| {
                                data.insert_temp(egui::Id::new(("gallery-grid-tile", command.id)), response.rect)
                            });
                            if response.clicked() {
                                *clicked = Some(command.id);
                            }
                            if clicked.is_some() {
                                ui.close_menu();
                            }
                        }
                        if index % 3 == 2 {
                            ui.end_row();
                        }
                    }
                });
            ui.add_space(crate::theme::space::S);
        }
    });
}

fn plot_menu(
    ui: &mut egui::Ui,
    ids: &'static [&'static str],
    app: &SciApp,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
) {
    let response = ui
        .menu_image_button(
            icons::icon("chevrondown", pal.dark).fit_to_exact_size(vec2(12., 12.)),
            |ui| thumbnail_grid(ui, ids, app, pal, clicked),
        )
        .response;
    #[cfg(test)]
    ui.ctx()
        .data_mut(|data| data.insert_temp(egui::Id::new("ribbon-gallery-menu-rect"), response.rect));
    response.on_hover_text("展开全部图形类型");
}

fn overflow_group(
    ui: &mut egui::Ui,
    app: &SciApp,
    groups: &[Group],
    pal: &Palette,
    clicked: &mut Option<&'static str>,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 1.0);
        let items = ui.horizontal_top(|ui| {
            ui.set_min_height(72.0);
            ui.menu_image_text_button(
                icons::icon("chevrondown", pal.dark).fit_to_exact_size(vec2(12., 12.)),
                "更多功能",
                |ui| {
                    for group in groups {
                        ui.menu_button(group.label, |ui| {
                            for item in group.items {
                                match item {
                                    Big(id) => {
                                        if let Some(command) = commands::find(id) {
                                            if small_button(ui, app, command, pal, clicked, true).clicked() {
                                                *clicked = Some(command.id);
                                            }
                                        }
                                    }
                                    Smalls(ids) => {
                                        for id in *ids {
                                            if let Some(command) = commands::find(id) {
                                                if small_button(ui, app, command, pal, clicked, true).clicked() {
                                                    *clicked = Some(command.id);
                                                }
                                            }
                                        }
                                    }
                                    Gallery(ids) => thumbnail_grid(ui, ids, app, pal, clicked),
                                    Scales => {
                                        scale_menu(ui, true, app, clicked);
                                        scale_menu(ui, false, app, clicked);
                                    }
                                }
                                if clicked.is_some() {
                                    ui.close_menu();
                                }
                            }
                        });
                    }
                },
            );
        });
        let width = items.response.rect.width().max(40.0);
        ui.add_space((72.0 - items.response.rect.height()).max(0.0));
        let (rect, _) = ui.allocate_exact_size(vec2(width, 16.0), Sense::hover());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "更多",
            FontId::proportional(crate::theme::size::SMALL),
            pal.weak,
        );
    });
}

fn button_bg(ui: &egui::Ui, rect: Rect, resp: &egui::Response, enabled: bool, checked: bool, pal: &Palette) {
    let (fill, stroke) = if enabled && resp.is_pointer_button_down_on() {
        (pal.press, Stroke::new(1.0_f32, pal.hover_line))
    } else if enabled && resp.hovered() {
        (pal.hover, Stroke::new(1.0_f32, pal.hover_line))
    } else if checked {
        (pal.sel_bg, Stroke::new(1.0_f32, pal.hover_line))
    } else {
        return;
    };
    ui.painter().rect(rect, 6.0, fill, stroke);
}

fn dim(enabled: bool, pal: &Palette) -> Color32 {
    if enabled {
        pal.on_accent
    } else {
        pal.on_accent_alpha(105)
    }
}

fn text_color(enabled: bool, pal: &Palette) -> Color32 {
    if enabled {
        pal.ink
    } else {
        pal.ink.gamma_multiply(0.42)
    }
}

fn big_button(ui: &mut egui::Ui, app: &SciApp, c: &Command, pal: &Palette) -> egui::Response {
    let enabled = (c.when)(app).is_ok();
    let checked = c.checked.is_some_and(|f| f(app));
    let galley = ui.painter().layout_no_wrap(
        c.label.to_string(),
        FontId::proportional(crate::theme::size::COMPACT),
        text_color(enabled, pal),
    );
    let size = vec2((galley.size().x + 14.0).max(58.0), 70.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    button_bg(ui, rect, &resp, enabled, checked, pal);
    let icon_rect = Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 22.0), vec2(27.0, 27.0));
    if enabled && !resp.hovered() && !checked {
        ui.painter().rect_filled(icon_rect.expand(4.), 8., pal.meta_bg);
    }
    icons::large_icon(c.icon, pal.dark)
        .tint(dim(enabled, pal))
        .paint_at(ui, icon_rect);
    let text_pos = egui::pos2(rect.center().x - galley.size().x / 2.0, rect.top() + 44.0);
    ui.painter().galley(text_pos, galley, pal.ink);
    resp.on_hover_text(commands::tooltip(app, c))
}

fn plot_control(
    ui: &mut egui::Ui,
    rect: Rect,
    c: &Command,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
    in_menu: bool,
    enabled: bool,
) -> egui::Response {
    let example = crate::examples::ALL
        .iter()
        .find(|e| e.plot_command == c.id)
        .filter(|_| in_menu);
    let button = Rect::from_min_size(egui::pos2(rect.right() - 18., rect.top()), vec2(18., 18.));
    let body = if example.is_some() {
        Rect::from_min_max(rect.min, egui::pos2(button.left(), rect.bottom()))
    } else {
        rect
    };
    let mut response = ui.interact(
        body,
        ui.make_persistent_id(("plot-body", c.id)),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if let Some(example) = example {
        let example_id = ui.make_persistent_id(("plot-example", c.id));
        if ui.rect_contains_pointer(rect) || response.has_focus() || ui.memory(|m| m.has_focus(example_id)) {
            let r = ui.interact(button, example_id, Sense::click());
            button_bg(ui, button, &r, true, false, pal);
            icons::icon("open", pal.dark)
                .tint(pal.ink)
                .paint_at(ui, button.shrink(3.));
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new(("gallery-example-button", c.id)), button));
            if r.clicked() {
                *clicked = Some(example.command);
                ui.close_menu();
            }
            r.on_hover_text("打开示例");
        }
    }
    response.rect = rect;
    response
}

fn small_button(
    ui: &mut egui::Ui,
    app: &SciApp,
    c: &Command,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
    in_menu: bool,
) -> egui::Response {
    let enabled = (c.when)(app).is_ok();
    let checked = c.checked.is_some_and(|f| f(app));
    let galley = ui.painter().layout_no_wrap(
        c.label.to_string(),
        FontId::proportional(crate::theme::size::COMPACT),
        text_color(enabled, pal),
    );
    let extra = if in_menu && crate::examples::ALL.iter().any(|e| e.plot_command == c.id) {
        20.
    } else {
        0.
    };
    let size = vec2(galley.size().x + 34.0 + extra, 23.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = plot_control(ui, rect, c, pal, clicked, in_menu, enabled);
    button_bg(ui, rect, &resp, enabled, checked, pal);
    let icon_rect = Rect::from_min_size(egui::pos2(rect.left() + 5.0, rect.center().y - 8.5), vec2(17.0, 17.0));
    icons::icon(c.icon, pal.dark)
        .tint(dim(enabled, pal))
        .paint_at(ui, icon_rect);
    let text_pos = egui::pos2(rect.left() + 28.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(text_pos, galley, pal.ink);
    // 图型命令（如“图形”选项卡里的图类型）与画廊相同：悬停显示缩略图、用法和示例
    if crate::examples::ALL.iter().any(|e| e.plot_command == c.id) {
        resp.on_hover_ui(|ui| plot_hover(ui, app, c, clicked, in_menu))
    } else {
        resp.on_hover_text(commands::tooltip(app, c))
    }
}

/// 图型命令的悬停说明：较大的缩略图、用途与数据排列说明，以及“打开示例”。
fn plot_hover(ui: &mut egui::Ui, app: &SciApp, c: &Command, clicked: &mut Option<&'static str>, in_menu: bool) {
    ui.set_max_width(300.0);
    if app.active_graph_id().is_some() {
        ui.strong("将当前图形改为此类型");
    }
    ui.strong(c.label);
    if let Some(example) = crate::examples::ALL.iter().find(|e| e.plot_command == c.id) {
        let kind = c.id.split('.').nth(1).unwrap_or("line");
        ui.add(icons::thumb(kind).fit_to_exact_size(vec2(145.0, 100.0)));
        ui.label(example.description);
        ui.separator();
        if in_menu {
            ui.weak("点击磁贴右上角的按钮打开示例");
        } else if ui.button("打开示例").clicked() {
            *clicked = Some(example.command);
        }
    }
    if let Err(reason) = (c.when)(app) {
        ui.label(reason);
    }
}

fn gallery_tile(
    ui: &mut egui::Ui,
    app: &SciApp,
    c: &Command,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
    width: Option<f32>,
    in_menu: bool,
) -> egui::Response {
    let enabled = (c.when)(app).is_ok();
    let label = ui.painter().layout_no_wrap(
        c.label.to_owned(),
        FontId::proportional(crate::theme::size::LABEL),
        text_color(enabled, pal),
    );
    let width = width.unwrap_or_else(|| (label.size().x + 12.0).max(72.0));
    let (rect, _) = ui.allocate_exact_size(vec2(width, 62.), Sense::hover());
    let resp = plot_control(ui, rect, c, pal, clicked, in_menu, enabled);
    let checked = app.active_layer().is_some_and(|layer| {
        crate::examples::ALL
            .iter()
            .any(|e| e.plot_command == c.id && e.kind == layer.plot_type)
    });
    button_bg(ui, rect, &resp, enabled, checked, pal);
    let kind = c.id.split('.').nth(1).unwrap_or("line");
    let thumb_rect = Rect::from_center_size(egui::pos2(rect.center().x, rect.top() + 24.0), vec2(58.0, 40.0));
    icons::thumb(kind).tint(dim(enabled, pal)).paint_at(ui, thumb_rect);
    ui.painter().rect_stroke(
        thumb_rect,
        3.0,
        Stroke::new(1.0_f32, if checked { pal.accent } else { pal.line }),
    );
    ui.painter().text(
        egui::pos2(rect.center().x, rect.bottom() - 9.0),
        Align2::CENTER_CENTER,
        c.label,
        FontId::proportional(crate::theme::size::LABEL),
        text_color(enabled, pal),
    );
    resp.on_hover_ui(|ui| plot_hover(ui, app, c, clicked, in_menu))
}

fn icon_button(ui: &mut egui::Ui, app: &SciApp, c: &Command, pal: &Palette) -> egui::Response {
    let enabled = (c.when)(app).is_ok();
    let (rect, resp) = ui.allocate_exact_size(vec2(27., 28.), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() {
        ui.painter().rect_filled(
            rect,
            5.,
            pal.on_accent_alpha(if resp.is_pointer_button_down_on() { 55 } else { 31 }),
        );
    }
    icons::icon(c.icon, true)
        .tint(dim(enabled, pal))
        .paint_at(ui, Rect::from_center_size(rect.center(), vec2(18., 18.)));
    resp.on_hover_text(commands::tooltip(app, c))
}

fn file_tab(ui: &mut egui::Ui, pal: &Palette) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(62., 34.), Sense::click());
    let p = ui.painter();
    p.rect_filled(
        r.shrink2(vec2(2., 4.)),
        6.,
        if resp.hovered() { pal.backstage } else { pal.accent_fill },
    );
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        "文件",
        FontId::proportional(crate::theme::size::BODY),
        pal.on_accent,
    );
    resp.on_hover_text("新建、打开、保存、导出")
}

fn tab_button(ui: &mut egui::Ui, t: &Tab, selected: bool, pal: &Palette) -> egui::Response {
    let color = if t.ctx.is_some() {
        pal.ctx
    } else if selected {
        pal.accent
    } else {
        pal.ink
    };
    let font = FontId::proportional(crate::theme::size::BODY);
    let galley = ui.painter().layout_no_wrap(t.label.to_string(), font, color);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + 30., 34.), Sense::click());
    let p = ui.painter();
    if resp.hovered() || t.ctx.is_some() {
        p.rect_filled(
            rect.shrink2(vec2(1., 4.)),
            6.,
            if t.ctx.is_some() { pal.soft } else { pal.hover },
        );
    }
    if selected {
        let bar = Rect::from_center_size(rect.center_bottom() - vec2(0., 1.75), vec2(galley.size().x + 12., 3.));
        p.rect_filled(bar, 1.5, color);
    }
    p.galley(rect.center() - galley.size() / 2., galley, color);
    resp.on_hover_text(match t.ctx {
        Some(Ctx::Book) => "工作簿工具：激活工作簿时出现",
        Some(Ctx::Graph) => "图形工具：激活图形时出现",
        None => "双击折叠或展开功能区",
    })
}

/// 文件页（Backstage）。返回要打开的窗口（单击项目内容时）。
pub fn backstage(
    ctx: &egui::Context,
    app: &SciApp,
    st: &mut UiState,
    pal: &Palette,
    clicked: &mut Option<&'static str>,
) -> Option<u64> {
    let mut open = None;
    let dark = pal.dark;
    egui::SidePanel::left("backstage-nav")
        .resizable(false)
        .exact_width(226.0)
        .frame(
            egui::Frame::none()
                .fill(pal.backstage)
                .inner_margin(egui::Margin::symmetric(0.0, 12.0)),
        )
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 2.0);
            if nav_item(ui, "back", "返回", "Esc", true, pal).clicked() {
                st.backstage = false;
            }
            ui.add_space(crate::theme::space::S);
            egui::ScrollArea::vertical().show(ui, |ui| {
                for id in BACKSTAGE_NAV {
                    if id.is_empty() {
                        ui.separator();
                        continue;
                    }
                    if let Some(c) = commands::find(id) {
                        let enabled = (c.when)(app).is_ok();
                        let r = nav_item(ui, c.icon, c.label, c.keys, enabled, pal);
                        if enabled && r.clicked() {
                            st.backstage = false;
                            *clicked = Some(c.id);
                        }
                    }
                }
            });
        });
    egui::CentralPanel::default()
        .frame(
            egui::Frame::none()
                .fill(ctx.style().visuals.window_fill)
                .inner_margin(egui::Margin::symmetric(36.0, 28.0)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                if !app.settings.recent.is_empty() {
                    crate::theme::section(ui, "最近打开");
                    for (index, path) in app.settings.recent.iter().enumerate() {
                        if ui
                            .add(
                                egui::Button::image_and_text(
                                    icons::icon("open", dark).fit_to_exact_size(vec2(17., 17.)),
                                    path.display().to_string(),
                                )
                                .frame(false)
                                .min_size(vec2(0., 28.)),
                            )
                            .clicked()
                        {
                            st.recent_open = Some(index);
                            *clicked = Some("file.recent");
                            st.backstage = false;
                        }
                    }
                    ui.separator();
                }
                ui.heading(RichText::new("当前项目").size(crate::theme::size::TITLE));
                ui.add_space(14.0);
                let nb = app.project.books.len();
                let ng = app.project.graphs.len();
                ui.label(
                    RichText::new(format!(
                        "项目内容 · {} 个工作簿，{} 个图形，{} 个 Note",
                        nb,
                        ng,
                        app.project.notes.len()
                    ))
                    .strong()
                    .color(pal.weak),
                );
                ui.add_space(crate::theme::space::S);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                    for b in &app.project.books {
                        let sub = format!("工作簿 · {} 列 × {} 行", b.columns.len(), b.nrows());
                        if project_card(ui, "book", &b.name, &sub, dark, pal).clicked() {
                            open = Some(b.id);
                        }
                    }
                    for g in &app.project.graphs {
                        let sub = if g.page.layers().len() == 1 {
                            format!("图形 · {}", g.first_layer().plot_type.label())
                        } else {
                            format!("图形 · {} 个图层", g.page.layers().len())
                        };
                        if project_card(ui, "graph", &g.name, &sub, dark, pal).clicked() {
                            open = Some(g.id);
                        }
                    }
                    for note in &app.project.notes {
                        if project_card(ui, "note", &note.name, "Note · 文本与计算结果", dark, pal).clicked() {
                            open = Some(note.id);
                        }
                    }
                });
                ui.add_space(20.0);
                crate::theme::section(ui, "保存位置");
                ui.add_space(crate::theme::space::XS);
                let where_ = match &app.project_path {
                    Some(p) => format!("当前项目文件：{}", p.display()),
                    None => "当前项目还没有保存。用“保存项目”存为 .scv 文件。".to_string(),
                };
                ui.label(where_);
                ui.add_space(20.0);
                crate::theme::section(ui, "常用快捷键");
                ui.add_space(crate::theme::space::XS);
                egui::Grid::new("backstage-keys")
                    .num_columns(2)
                    .spacing([18.0, 4.0])
                    .show(ui, |ui| {
                        let mut shortcuts: Vec<_> = commands::commands()
                            .iter()
                            .filter(|c| !commands::shortcut_bindings(c).is_empty())
                            .collect();
                        shortcuts.sort_by_key(|c| (c.group, c.label));
                        for c in shortcuts {
                            ui.label(RichText::new(c.keys).monospace().color(pal.accent));
                            ui.label(c.label);
                            ui.end_row();
                        }
                        ui.label(RichText::new("双击选项卡").monospace());
                        ui.label("折叠 / 展开功能区");
                        ui.end_row();
                    });
            });
        });
    open
}

fn nav_item(ui: &mut egui::Ui, icon: &str, label: &str, keys: &str, enabled: bool, pal: &Palette) -> egui::Response {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 36.0), if enabled { Sense::click() } else { Sense::hover() });
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect.shrink2(vec2(6., 1.)), 6.0, pal.on_accent_alpha(38));
    }
    let alpha = if enabled { 255 } else { 120 };
    // 图标在蓝底上统一染成白色
    icons::icon(icon, true).tint(pal.on_accent_alpha(alpha)).paint_at(
        ui,
        Rect::from_min_size(egui::pos2(rect.left() + 18.0, rect.center().y - 9.0), vec2(18.0, 18.0)),
    );
    let white = pal.on_accent_alpha(alpha);
    ui.painter().text(
        egui::pos2(rect.left() + 46.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(crate::theme::size::MENU),
        white,
    );
    if !keys.is_empty() {
        ui.painter().text(
            egui::pos2(rect.right() - 14.0, rect.center().y),
            Align2::RIGHT_CENTER,
            keys,
            FontId::proportional(crate::theme::size::SMALL),
            pal.on_accent_alpha(alpha / 2 + 40),
        );
    }
    resp
}

fn project_card(ui: &mut egui::Ui, icon: &str, name: &str, sub: &str, dark: bool, pal: &Palette) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(230.0, 52.0), Sense::click());
    let stroke = if resp.hovered() { pal.accent } else { pal.line };
    ui.painter().rect(
        rect,
        8.0,
        if resp.hovered() { pal.hover } else { pal.title_in },
        Stroke::new(1.0_f32, stroke),
    );
    icons::icon(icon, dark).paint_at(
        ui,
        Rect::from_min_size(egui::pos2(rect.left() + 12.0, rect.center().y - 11.0), vec2(22.0, 22.0)),
    );
    ui.painter().text(
        egui::pos2(rect.left() + 44.0, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(crate::theme::size::BODY),
        pal.ink,
    );
    ui.painter().text(
        egui::pos2(rect.left() + 44.0, rect.top() + 35.0),
        Align2::LEFT_CENTER,
        sub,
        FontId::proportional(crate::theme::size::SMALL),
        pal.weak,
    );
    resp
}

/// 命令面板（Ctrl+K）：输入关键词，方向键选择，回车执行。
fn palette_commands(query: &str, app: &SciApp) -> Vec<&'static Command> {
    let q = query.trim().to_lowercase();
    let mut list: Vec<&'static Command> = commands::commands()
        .iter()
        .filter(|c| {
            q.is_empty()
                || c.label.to_lowercase().contains(&q)
                || c.group.to_lowercase().contains(&q)
                || c.kw.to_lowercase().contains(&q)
                || c.id.to_lowercase().contains(&q)
        })
        .collect();
    // 可用的命令排在前面
    list.sort_by_key(|c| (c.when)(app).is_err());
    list
}

pub fn palette(ctx: &egui::Context, app: &SciApp, st: &mut UiState, pal: &Palette, clicked: &mut Option<&'static str>) {
    let Some(ps) = st.palette.as_mut() else { return };
    let list = palette_commands(&ps.query, app);
    let previous = ps.sel;
    if !list.is_empty() {
        ps.sel = ps.sel.min(list.len() - 1);
    }

    let mut run: Option<&'static str> = None;
    let mut close = false;
    let mut open = true;
    crate::dialogs::window(ctx, "命令面板")
        .id(egui::Id::new("scicanvas-palette"))
        .open(&mut open)
        .resizable(false)
        .default_width(520.)
        .default_height(440.)
        .show(ctx, |ui| {
            let ctx = ui.ctx().clone();
            let (up, down, enter, esc) = ctx.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
                )
            });
            if esc {
                close = true;
                return;
            }
            if up {
                ps.sel = ps.sel.saturating_sub(1);
            }
            if down && ps.sel + 1 < list.len() {
                ps.sel += 1;
            }
            let mut scroll = up || down || previous != ps.sel;
            if enter {
                if let Some(c) = list.get(ps.sel) {
                    run = Some(c.id);
                }
            }

            let te = ui.add(
                egui::TextEdit::singleline(&mut ps.query)
                    .hint_text("输入功能名称，例如 拟合、排序、导出")
                    .desired_width(f32::INFINITY)
                    .font(FontId::proportional(crate::theme::size::INPUT)),
            );
            if ps.focus {
                te.request_focus();
                ps.focus = false;
            }
            if te.changed() {
                ps.sel = 0;
                scroll = true;
            }
            ui.separator();
            let _scroll_output = egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                if list.is_empty() {
                    ui.label(RichText::new("没有找到匹配的命令").color(pal.weak));
                }
                for (i, c) in list.iter().enumerate() {
                    let ok = (c.when)(app);
                    let selected = i == ps.sel;
                    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
                    if selected {
                        ui.painter().rect_filled(rect, 6.0, pal.accent_fill);
                        if scroll {
                            resp.scroll_to_me(None);
                        }
                    } else if resp.hovered() {
                        ui.painter().rect_filled(rect, 5.0, pal.hover);
                    }
                    let fg = if selected {
                        pal.on_accent
                    } else if ok.is_ok() {
                        pal.ink
                    } else {
                        pal.ink.gamma_multiply(0.45)
                    };
                    let sub = if selected { pal.on_accent_alpha(200) } else { pal.weak };
                    let icon_tint = if ok.is_ok() {
                        pal.on_accent
                    } else {
                        pal.on_accent_alpha(110)
                    };
                    icons::icon(c.icon, pal.dark || selected).tint(icon_tint).paint_at(
                        ui,
                        Rect::from_min_size(egui::pos2(rect.left() + 10.0, rect.center().y - 9.0), vec2(18.0, 18.0)),
                    );
                    ui.painter().text(
                        egui::pos2(rect.left() + 38.0, rect.top() + 12.0),
                        Align2::LEFT_CENTER,
                        c.label,
                        FontId::proportional(crate::theme::size::MENU),
                        fg,
                    );
                    let detail = match ok {
                        Ok(()) => c.group.to_string(),
                        Err(why) => format!("{} · {}", c.group, why),
                    };
                    ui.painter().text(
                        egui::pos2(rect.left() + 38.0, rect.top() + 28.0),
                        Align2::LEFT_CENTER,
                        detail,
                        FontId::proportional(crate::theme::size::SMALL),
                        sub,
                    );
                    if !c.keys.is_empty() {
                        ui.painter().text(
                            egui::pos2(rect.right() - 10.0, rect.center().y),
                            Align2::RIGHT_CENTER,
                            c.keys,
                            FontId::monospace(crate::theme::size::SMALL),
                            sub,
                        );
                    }
                    if resp.clicked() {
                        run = Some(c.id);
                    }
                }
            });
            #[cfg(test)]
            ctx.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("palette-scroll"),
                    (_scroll_output.state.offset.y, _scroll_output.inner_rect),
                )
            });
            ui.add_space(crate::theme::space::XS);
            ui.label(RichText::new("↑ ↓ 选择 · 回车执行 · Esc 关闭").small().color(pal.weak));
        });
    // 内嵌模式中点击面板外关闭；桌面窗口使用系统关闭按钮。
    if ctx.embed_viewports()
        && press_outside_transient(
            ctx,
            egui::LayerId::new(egui::Order::Middle, egui::Id::new("scicanvas-palette")),
            &[],
        )
    {
        close = true;
    }
    if let Some(id) = run {
        *clicked = Some(id);
        close = true;
    }
    if close || !open {
        st.palette = None;
    }
}

pub(crate) fn scale_menu(ui: &mut egui::Ui, x: bool, app: &SciApp, clicked: &mut Option<&'static str>) {
    let axis = if x { "X" } else { "Y" };
    let current = app.active_layer().map(|l| {
        if x {
            l.effective_x_scale()
        } else {
            l.effective_y_scale()
        }
    });
    let label = format!("{axis}：{}", current.map_or("刻度", |s| s.label()));
    ui.add_enabled_ui(
        app.active_layer()
            .is_some_and(|layer| !x || layer.projection.is_cartesian()),
        |ui| {
            ui.menu_button(label, |ui| {
                if let Some(layer) = app.active_layer() {
                    let mut scale = if x {
                        layer.effective_x_scale()
                    } else {
                        layer.effective_y_scale()
                    };
                    let before = scale;
                    crate::dialogs::axis_scale_options(ui, &mut scale);
                    if scale != before {
                        *clicked = Some(crate::commands::axis_scale_command(x, scale));
                        ui.close_menu();
                    }
                }
            });
        },
    )
    .response
    .on_disabled_hover_text("极坐标角度轴不支持切换刻度类型");
}

fn press_outside_transient(ctx: &egui::Context, own_layer: egui::LayerId, extra_rects: &[Rect]) -> bool {
    let (pressed, pos) = ctx.input(|i| (i.pointer.any_pressed(), i.pointer.interact_pos()));
    pressed
        && pos.is_some_and(|p| {
            !extra_rects.iter().any(|r| r.contains(p))
                && ctx.layer_id_at(p).is_none_or(|layer| {
                    layer != own_layer && !matches!(layer.order, egui::Order::Foreground | egui::Order::Tooltip)
                })
        })
}

#[cfg(test)]
mod export_tests {
    use super::*;
    #[test]
    fn pdf_export_is_registered_without_growing_the_ribbon_rows() {
        let command = commands::find("graph.export_pdf").unwrap();
        assert!(!command.modifies);
        assert!(BACKSTAGE_NAV.contains(&command.id));
        let mut entries = 0;
        for tab in TABS {
            for group in tab.groups {
                for item in group.items {
                    if let Smalls(ids) = item {
                        if ids.contains(&command.id) {
                            assert!(ids.len() <= 3, "{} / {}", tab.id, group.label);
                            entries += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(entries, 2, "home and graph export entry points");
    }
}
