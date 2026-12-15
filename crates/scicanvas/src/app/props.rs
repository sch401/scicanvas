//! 绘图属性窗口：保持各分区的绘制顺序与实时编辑事务。

use super::*;
use scicanvas_core::plotspec::{default_x, BookLookup, DataRef};

impl SciApp {
    pub(super) fn reference_window(&mut self, ctx: &egui::Context) {
        let Some((gid, index)) = self.reference_for else { return };
        let Some(graph) = self.project.graph(gid) else {
            self.reference_for = None;
            return;
        };
        let Some(before) = graph.page.layers().get(index).cloned() else {
            self.reference_for = None;
            return;
        };
        let title = format!("参考线 — {} / 图层 {}", graph.name, index + 1);
        let mut after = before.clone();
        let mut group = None;
        let mut open = true;
        dialogs::window(ctx, &title)
            .id(egui::Id::new("reference-lines-window"))
            .open(&mut open)
            .default_width(480.)
            .show(ctx, |ui| {
                dialogs::live_hint(ui);
                dialogs::form(ui, "reference-lines-editor", |ui| {
                    reference_lines(ui, &mut after, gid, &mut group);
                });
            });
        if after != before {
            self.edit_grouped("编辑参考线", group, |project| {
                project.graph_mut(gid).unwrap().page.layers_mut()[index] = after
            });
        }
        if !open {
            self.reference_for = None;
        }
    }

    pub(super) fn props_window(&mut self, ctx: &egui::Context) {
        let Some(gid) = self.props_for else { return };
        let Some(g0) = self.project.graph(gid) else {
            self.props_for = None;
            return;
        };
        let graph_before = g0.clone();
        let options = source_options(&self.project);
        let mut props_layer = self.layer_index(gid);
        let title = format!("绘图属性 — {}", g0.name);
        let history_group = &mut self.history_group;
        let project = &mut self.project;

        let mut open = true;
        let mut function_edit = None;
        dialogs::window(ctx, &title)
            .id(egui::Id::new("scicanvas-props"))
            .open(&mut open)
            .default_width(crate::theme::dialog::SMALL)
            .default_height(ctx.screen_rect().height() * 0.87)
            .show(ctx, |ui| {
                ui.spacing_mut().interact_size.y = 22.;
                ui.spacing_mut().item_spacing.y = 4.;
                let actual = crate::plot::cached_layout(
                    ui,
                    egui::Id::new(("props-ranges", gid)),
                    &graph_before,
                    project,
                    vec![],
                );
                let books = &project.books;
                let lookup = |id| books.iter().find(|book| book.id == id);
                let Some(graph) = project.graphs.iter_mut().find(|graph| graph.id == gid) else {
                    return;
                };
                props_section(ui, "page", "页面与图层", false, |ui| {
                    page(ui, graph, history_group);
                    props_layer = page_layout(ui, graph, props_layer, history_group);
                    layer(ui, graph, gid, props_layer, history_group);
                });
                let page_scale = graph.page.scale();
                let inherit =
                    [true, false].map(|x| graph.page.layers()[props_layer].inherits_linked_ticks(&graph.page, x));
                let g = &mut graph.page.layers_mut()[props_layer];
                let cols = g
                    .book_id
                    .and_then(|id| options.column_options.get(&id))
                    .cloned()
                    .unwrap_or_default();
                props_section(ui, "data", "数据", true, |ui| {
                    data_source(ui, g, &options.book_specs);
                    columns(ui, g, &cols);
                    for source in g.plot_sources(false) {
                        ui.label(format!("行范围 · {}", source.col));
                        ui.push_id(("data-rows", &source), |ui| source_rows(ui, g, &source, history_group));
                        ui.end_row();
                    }
                    foreign_curves(
                        ui,
                        g,
                        &options.book_specs,
                        &options.curve_options,
                        &options.curve_names,
                        &lookup,
                    );
                    if g.plot_type == PlotType::FloatingBar {
                        ui.label("浮动柱下端");
                        crate::builder::floating_columns(ui, g, &cols);
                        ui.end_row();
                    }
                });
                props_section(ui, "axes", "坐标轴", true, |ui| {
                    titles(ui, g, history_group);
                    let fixed_x = g.x_uses_fixed_ticks(&lookup);
                    axes(ui, g, history_group, &actual.layers[props_layer].axes, fixed_x, inherit);
                    axis_style_controls(ui, &mut g.axis_style, page_scale, history_group);
                    ui.label("网格与边框");
                    ui.horizontal_wrapped(|ui| {
                        ui.checkbox(&mut g.grid, "网格线");
                        ui.checkbox(&mut g.frame, "四边框");
                    });
                    ui.end_row();
                    ui.label("刻度方向");
                    ui.horizontal_wrapped(|ui| {
                        for dir in scicanvas_core::page::TickDir::ALL {
                            ui.radio_value(&mut g.tick_dir, dir, dir.label());
                        }
                    });
                    ui.end_row();
                });
                let specific = if g.plot_type == PlotType::Histogram {
                    Some("直方图")
                } else if g.offset.is_some() || matches!(g.plot_type, PlotType::OffsetLine | PlotType::Waterfall) {
                    Some("偏移与瀑布")
                } else if !g.projection.is_cartesian() {
                    Some("极坐标")
                } else {
                    None
                };
                if let Some(title) = specific {
                    props_section(ui, "specific", title, true, |ui| {
                        histogram_options(ui, g, history_group);
                        curve_offset_options(ui, g, history_group);
                        if let scicanvas_core::page::Projection::Polar { degrees } = &mut g.projection {
                            ui.label("角度单位");
                            edit_group(&ui.checkbox(degrees, "度（取消为弧度）"), history_group);
                            ui.end_row();
                        }
                    });
                }
                if matches!(g.plot_type, PlotType::ColorScatter | PlotType::BubbleColor)
                    || g.styles().values().any(|s| s.color_column.is_some())
                {
                    props_section(ui, "color-mapping", "颜色映射", true, |ui| {
                        color_mapping(ui, g, history_group)
                    });
                }
                props_section(ui, "appearance", "外观", false, |ui| {
                    layer_style(ui, g, history_group);
                });
                curve_style(ui, g, gid, props_layer, &cols, &options, history_group);
                props_section(ui, "annotations", "标注", false, |ui| {
                    labels(ui, g, &cols, history_group);
                    error_bars(ui, g, history_group);
                    reference_lines(ui, g, gid, history_group);
                });
                if !g.functions.is_empty() {
                    props_section(ui, "functions", "函数曲线", false, |ui| {
                        function_edit = function_properties(ui, g, history_group);
                    });
                }
            });
        if let Some(message) = ctx.data_mut(|d| d.remove_temp::<String>(egui::Id::new("axis-spacing-notice"))) {
            self.set_status(StatusKind::Warn, message);
        }
        if self.project.graph(gid).unwrap() != &graph_before {
            ctx.request_repaint();
            let after = std::mem::replace(self.project.graph_mut(gid).unwrap(), graph_before);
            self.edit_grouped("绘图属性", self.history_group, |project| {
                *project.graph_mut(gid).unwrap() = after;
            });
        }
        if let Some(index) = function_edit {
            self.edit_function_plot(gid, props_layer, index);
        }
        if props_layer != self.layer_index(gid) {
            self.select_layer(gid, props_layer);
        }
        if !open {
            self.props_for = None;
        }
    }
}

fn props_section(ui: &mut egui::Ui, key: &str, title: &str, open: bool, content: impl FnOnce(&mut dialogs::Form<'_>)) {
    let pal = crate::theme::palette_for(ui.ctx());
    egui::CollapsingHeader::new(RichText::new(title).color(pal.accent).strong())
        .id_salt(("props-section", key))
        .default_open(open)
        .show(ui, |ui| {
            ui.add_space(4.);
            dialogs::form(ui, ("props-form", key), content);
        });
}

fn color_mapping(ui: &mut dialogs::Form<'_>, g: &mut scicanvas_core::page::Layer, group: &mut Option<egui::Id>) {
    use scicanvas_core::{colormap::ColorMap, page::ColorScale};
    ui.label("色表");
    let response = egui::ComboBox::from_id_salt("props-color-map")
        .selected_text(g.color_map.label())
        .show_ui(ui, |ui| {
            for color_map in [ColorMap::Classic, ColorMap::Viridis, ColorMap::Colorblind] {
                ui.selectable_value(&mut g.color_map, color_map, color_map.label());
            }
        })
        .response;
    edit_group(&response, group);
    ui.end_row();
    let mut scale = g.color_scale.clone().unwrap_or_default();
    let before = scale.clone();
    ui.label("色阶条");
    edit_group(&ui.checkbox(&mut scale.visible, "显示色阶条"), group);
    ui.end_row();
    ui.label("色阶条位置");
    ui.horizontal(|ui| {
        let mut manual = scale.position.is_some();
        if ui.radio_value(&mut manual, false, "自动").changed() {
            scale.position = None;
        }
        if ui.radio_value(&mut manual, true, "手动").changed() {
            scale.position = Some([0.8, 0.15]);
        }
    });
    ui.end_row();
    if let Some(pos) = &mut scale.position {
        ui.label("位置 X / Y");
        ui.horizontal(|ui| {
            for value in pos {
                let mut percent = *value * 100.;
                let response = ui.add(
                    egui::DragValue::new(&mut percent)
                        .range(0.0..=100.0)
                        .speed(0.1)
                        .suffix("%"),
                );
                if response.changed() {
                    *value = percent / 100.;
                }
                edit_group(&response, group);
            }
        });
        ui.end_row();
    }
    if scale != before {
        g.color_scale = if scale == ColorScale::default() {
            None
        } else {
            Some(scale)
        };
    }
}

type CurveOptions = HashMap<u64, Vec<(String, String, Option<String>)>>;

#[derive(Clone, Default)]
struct MappingColumns {
    color: Vec<(String, String)>,
    size: Vec<(String, String)>,
    symbol: Vec<(String, String)>,
}

struct SourceOptions {
    column_options: HashMap<u64, Vec<(String, String)>>,
    book_specs: Vec<(u64, String, Option<scicanvas_core::plotspec::PlotSpec>)>,
    curve_options: CurveOptions,
    curve_names: HashMap<DataRef, String>,
    mapping_columns: HashMap<u64, MappingColumns>,
}

fn source_options(project: &Project) -> SourceOptions {
    let column_options: HashMap<u64, Vec<(String, String)>> = project
        .books
        .iter()
        .map(|b| {
            (
                b.id,
                b.columns
                    .iter()
                    .map(|c| {
                        let label = if c.long_name.trim().is_empty() {
                            c.key.clone()
                        } else {
                            format!("{} · {}", c.key, c.long_name.trim())
                        };
                        (c.key.clone(), label)
                    })
                    .collect(),
            )
        })
        .collect();
    let mapping_columns: HashMap<u64, MappingColumns> = project
        .books
        .iter()
        .map(|book| {
            let mut options = MappingColumns::default();
            for column in &book.columns {
                let item = (column.key.clone(), column.display_name().to_owned());
                match column.data.kind() {
                    scicanvas_core::DataKind::Num => {
                        options.color.push(item.clone());
                        options.size.push(item);
                    }
                    scicanvas_core::DataKind::DateTime => options.color.push(item),
                    scicanvas_core::DataKind::Category => {
                        options.color.push(item.clone());
                        options.symbol.push(item);
                    }
                    scicanvas_core::DataKind::Text => {}
                }
            }
            (book.id, options)
        })
        .collect();
    // 每个工作簿的默认列映射（与“选中工作簿后作图”相同），切换数据来源时套用
    let book_specs: Vec<(u64, String, Option<scicanvas_core::plotspec::PlotSpec>)> = project
        .books
        .iter()
        .map(|b| {
            let spec = scicanvas_core::plotspec::PlotSpec::from_selection(b, &[], PlotType::LineSymbol).ok();
            (b.id, b.name.clone(), spec)
        })
        .collect();
    // 可加入图层的其他工作簿曲线：(列标识, 显示名, 默认 X 列)；以及带工作簿名的曲线显示名
    let mut curve_options: CurveOptions = HashMap::new();
    let mut curve_names: HashMap<DataRef, String> = HashMap::new();
    for b in &project.books {
        for c in &b.columns {
            curve_names.insert(DataRef::new(b.id, &c.key), format!("{}：{}", b.name, c.display_name()));
            if matches!(c.role, Role::Y | Role::Z) {
                curve_options.entry(b.id).or_default().push((
                    c.key.clone(),
                    c.display_name().to_string(),
                    default_x(b, &c.key),
                ));
            }
        }
    }
    SourceOptions {
        column_options,
        book_specs,
        curve_options,
        curve_names,
        mapping_columns,
    }
}

fn page(ui: &mut dialogs::Form<'_>, graph: &mut scicanvas_core::Graph, group: &mut Option<egui::Id>) {
    ui.label("页面尺寸");
    ui.horizontal_wrapped(|ui| {
        for value in [&mut graph.page.width_mm, &mut graph.page.height_mm] {
            edit_group(
                &ui.add(egui::DragValue::new(value).range(1.0..=1000.0).speed(0.5).suffix(" mm")),
                group,
            );
        }
    });
    ui.end_row();
    ui.label("页边距");
    ui.horizontal_wrapped(|ui| {
        let page = &mut graph.page;
        for (i, side) in ["左", "上", "右", "下"].into_iter().enumerate() {
            let span = if i % 2 == 0 { page.width_mm } else { page.height_mm };
            let max = (span - page.margin_mm[(i + 2) % 4] - 1.).max(0.);
            edit_group(
                &ui.add(
                    egui::DragValue::new(&mut page.margin_mm[i])
                        .range(0.0..=max)
                        .speed(0.5)
                        .prefix(format!("{side} "))
                        .suffix(" mm"),
                ),
                group,
            );
        }
    });
    ui.end_row();
    ui.label("页面背景");
    ui.horizontal(|ui| {
        let mut rgb = graph.page.background.unwrap_or([255, 255, 255]);
        let response = ui.color_edit_button_srgb(&mut rgb);
        if response.changed() {
            graph.page.background = (rgb != [255, 255, 255]).then_some(rgb);
        }
        edit_group(&response, group);
        if graph.page.background.is_some() && ui.small_button("白色").clicked() {
            graph.page.background = None;
        }
    });
    ui.end_row();
}
fn page_layout(
    ui: &mut dialogs::Form<'_>,
    graph: &mut scicanvas_core::Graph,
    mut selected: usize,
    group: &mut Option<egui::Id>,
) -> usize {
    ui.label("排版列数");
    let count = graph.page.layers().len();
    edit_group(
        &ui.add(egui::DragValue::new(&mut graph.page.columns).range(1..=count)),
        group,
    );
    ui.end_row();
    ui.label("当前图层");
    egui::ComboBox::from_id_salt("props-layer")
        .selected_text(format!("图层 {}", selected + 1))
        .show_ui(ui, |ui| {
            for i in 0..count {
                ui.selectable_value(&mut selected, i, format!("图层 {}", i + 1));
            }
        });
    ui.end_row();
    ui.label("层间距");
    ui.horizontal(|ui| {
        for gap in &mut graph.page.gap_mm {
            edit_group(
                &ui.add(egui::DragValue::new(gap).range(0.0..=100.0).speed(0.5).suffix(" mm")),
                group,
            );
        }
    });
    ui.end_row();
    selected
}
fn layer(
    ui: &mut dialogs::Form<'_>,
    graph: &mut scicanvas_core::Graph,
    _gid: u64,
    index: usize,
    group: &mut Option<egui::Id>,
) {
    let count = graph.page.layers().len();
    let g = &mut graph.page.layers_mut()[index];
    for (label, link) in [("联动 X 轴", &mut g.link_x), ("联动 Y 轴", &mut g.link_y)] {
        ui.label(label);
        ui.add_enabled_ui(count > 1, |ui| {
            egui::ComboBox::from_id_salt(label)
                .selected_text(link.map_or("无".into(), |j| format!("图层 {}", j + 1)))
                .show_ui(ui, |ui| {
                    ui.selectable_value(link, None, "无");
                    for j in (0..count).filter(|j| *j != index) {
                        ui.selectable_value(link, Some(j), format!("图层 {}", j + 1));
                    }
                });
        });
        ui.end_row();
    }
    ui.label("图层位置");
    let mut custom = g.placement.is_some();
    if ui.checkbox(&mut custom, "自定义图层位置").changed() {
        g.placement = custom.then(scicanvas_core::page::LayerRect::default);
    }
    ui.end_row();
    if let Some(rect) = &mut g.placement {
        let (x, y, width, height) = (rect.x, rect.y, rect.width, rect.height);
        for (label, value, max) in [
            ("X", &mut rect.x, 1. - width),
            ("Y", &mut rect.y, 1. - height),
            ("宽", &mut rect.width, 1. - x),
            ("高", &mut rect.height, 1. - y),
        ] {
            ui.label(label);
            edit_group(&ui.add(egui::DragValue::new(value).range(0.0..=max).speed(0.01)), group);
            ui.end_row();
        }
    }
    ui.label("透明背景");
    ui.checkbox(&mut g.transparent, "透明图层背景");
    ui.end_row();
}

fn data_source(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    book_specs: &[(u64, String, Option<scicanvas_core::plotspec::PlotSpec>)],
) {
    ui.label("数据工作簿");
    let current = book_specs
        .iter()
        .find(|(id, _, _)| Some(*id) == g.book_id)
        .map_or("（未选择）", |(_, name, _)| name.as_str());
    egui::ComboBox::from_id_salt("props-book")
        .selected_text(current)
        .show_ui(ui, |ui| {
            for (id, name, spec) in book_specs {
                if ui.selectable_label(g.book_id == Some(*id), name).clicked() && g.book_id != Some(*id) {
                    // 换用该工作簿的默认 X/Y 列，保留图类型、统计变换和配色
                    g.spec = g.spec.rebound(*id, spec.as_ref());
                }
            }
        })
        .response
        .on_hover_text("图层使用的数据表；切换后按该表的 X 列和全部 Y 列作图，可再在下方调整");
    ui.end_row();

    ui.label("图类型");
    egui::ComboBox::from_id_salt("props-type")
        .selected_text(g.plot_type.label())
        .show_ui(ui, |ui| {
            for t in PlotType::ALL {
                let mut next = g.spec.clone();
                let valid = next.set_plot_type(t);
                if ui
                    .add_enabled(valid.is_ok(), egui::SelectableLabel::new(g.plot_type == t, t.label()))
                    .on_hover_text(valid.as_ref().err().map_or(t.label(), String::as_str))
                    .clicked()
                {
                    let _ = g.set_plot_type(t);
                }
            }
        });
    ui.end_row();

    if matches!(g.plot_type, PlotType::Line | PlotType::LineSymbol) {
        ui.label("连接方式");
        ui.horizontal_wrapped(|ui| {
            for c in scicanvas_core::page::Connect::ALL {
                ui.radio_value(&mut g.connect, c, c.label());
            }
        });
        ui.end_row();
    }

    if g.plot_type == PlotType::HorizontalBar {
        ui.label("条形方向");
        ui.label("X 列为纵向位置，Y 列为横向数值");
        ui.end_row();
    }
    ui.label("统计变换");
    egui::ComboBox::from_id_salt("props-transform")
        .selected_text(if g.transform == scicanvas_core::plotspec::Transform::Mean {
            "按 X 求均值"
        } else {
            "原始数据"
        })
        .show_ui(ui, |ui| {
            ui.selectable_value(
                &mut g.transform,
                scicanvas_core::plotspec::Transform::Identity,
                "原始数据",
            );
            ui.selectable_value(
                &mut g.transform,
                scicanvas_core::plotspec::Transform::Mean,
                "按 X 求均值",
            );
        });
    ui.end_row();
}

fn columns(ui: &mut dialogs::Form<'_>, g: &mut scicanvas_core::page::Layer, cols: &[(String, String)]) {
    ui.label("X 列");
    let x_text = g
        .x_key
        .as_ref()
        .and_then(|k| cols.iter().find(|(kk, _)| kk == k))
        .map(|(_, l)| l.clone())
        .unwrap_or_else(|| "行号".into());
    egui::ComboBox::from_id_salt("props-x")
        .selected_text(x_text)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut g.x_key, None, "行号");
            for (k, l) in cols {
                ui.selectable_value(&mut g.x_key, Some(k.clone()), l.as_str());
            }
        });
    ui.end_row();

    ui.label("Y 列");
    let keys = g.plot_sources(true);
    ui.vertical(|ui| {
        for (k, l) in cols {
            let source = DataRef::new(g.book_id.unwrap_or(0), k);
            let mut on = keys.contains(&source);
            if ui.checkbox(&mut on, l.as_str()).changed() {
                g.set_plot_selected(&source, on);
            }
        }
    });
    ui.end_row();
}

fn foreign_curves(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    book_specs: &[(u64, String, Option<scicanvas_core::plotspec::PlotSpec>)],
    curve_options: &CurveOptions,
    curve_names: &HashMap<DataRef, String>,
    books: BookLookup<'_, '_>,
) {
    // 其他工作簿的曲线：同一图层可以放不同工作簿的数据
    let foreign: Vec<_> = g
        .plots(books)
        .into_iter()
        .filter(|plot| Some(plot.mapping.y.book) != g.book_id)
        .collect();
    if book_specs.len() > 1 || !foreign.is_empty() {
        ui.label("其他工作簿");
        ui.vertical(|ui| {
            for plot in &foreign {
                let k = &plot.key;
                ui.horizontal_wrapped(|ui| {
                    ui.label(curve_names.get(&plot.mapping.y).map_or(k.as_str(), String::as_str));
                    if ui.small_button("✕").on_hover_text("移除").clicked() {
                        g.remove_plot(&plot.mapping.y);
                    }
                });
            }
            ui.menu_button("＋ 添加曲线", |ui| {
                for (bid, name, _) in book_specs {
                    if Some(*bid) == g.book_id {
                        continue;
                    }
                    let Some(options) = curve_options.get(bid) else {
                        continue;
                    };
                    ui.menu_button(name, |ui| {
                        for (key, label, x) in options {
                            let source = DataRef::new(*bid, key);
                            let on = g.plot_sources(true).contains(&source);
                            if ui.add_enabled(!on, egui::Button::new(label)).clicked() {
                                let x = x.as_ref().map(|x| DataRef::new(*bid, x));
                                g.select_plot(&source, x.as_ref());
                                ui.close_menu();
                            }
                        }
                    });
                }
            });
        });
        ui.end_row();
    }
}

fn titles(ui: &mut dialogs::Form<'_>, g: &mut scicanvas_core::page::Layer, history_group: &mut Option<egui::Id>) {
    ui.label("文字格式");
    ui.checkbox(&mut g.rich_text, "启用科学文字格式")
        .on_hover_text("支持上下标、局部粗体斜体和希腊字母。关闭时按原文显示。");
    ui.end_row();
    ui.label("图标题");
    edit_group(
        &dialogs::scientific_text(ui, &mut g.title, &mut g.rich_text, "（无）"),
        history_group,
    );
    ui.end_row();
    ui.label("X 轴标题");
    edit_group(
        &dialogs::scientific_text(ui, &mut g.x_title, &mut g.rich_text, "自动：长名称 (单位)"),
        history_group,
    );
    ui.end_row();
    ui.label("Y 轴标题");
    edit_group(
        &dialogs::scientific_text(ui, &mut g.y_title, &mut g.rich_text, "自动：长名称 (单位)"),
        history_group,
    );
    ui.end_row();
}

fn number_format(
    ui: &mut dialogs::Form<'_>,
    label: &str,
    id: &str,
    value: &mut scicanvas_core::format::NumberFormat,
    group: &mut Option<egui::Id>,
) {
    use scicanvas_core::format::NumberFormat;
    ui.label(label);
    ui.horizontal_wrapped(|ui| {
        let mut kind = value.index();
        let mut places = value.places();
        let response = egui::ComboBox::from_id_salt(id)
            .selected_text(NumberFormat::KINDS[kind])
            .show_ui(ui, |ui| {
                for (i, name) in NumberFormat::KINDS.iter().enumerate() {
                    ui.selectable_value(&mut kind, i, *name);
                }
            })
            .response;
        edit_group(&response, group);
        if kind != 0 {
            ui.label("小数位");
            edit_group(&ui.add(egui::DragValue::new(&mut places).range(0..=10)), group);
        }
        *value = NumberFormat::from_index(kind, places);
    });
    ui.end_row();
}
fn range_controls(
    ui: &mut dialogs::Form<'_>,
    auto: &mut bool,
    min: &mut f64,
    max: &mut f64,
    current: [f64; 2],
    group: &mut Option<egui::Id>,
) {
    ui.horizontal_wrapped(|ui| {
        if ui.checkbox(auto, "自动").changed() && !*auto {
            [*min, *max] = current;
        }
        let step = ((if *auto { current[1] - current[0] } else { *max - *min }).abs() / 200.).max(f64::MIN_POSITIVE);
        if *auto {
            let mut values = current;
            for value in &mut values {
                ui.add_enabled(false, egui::DragValue::new(value).speed(step));
            }
        } else {
            edit_group(&ui.add(egui::DragValue::new(min).speed(step)), group);
            ui.label("到");
            edit_group(&ui.add(egui::DragValue::new(max).speed(step)), group);
        }
    });
    ui.end_row();
}
fn axes(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    group: &mut Option<egui::Id>,
    actual: &scicanvas_core::coord::AxisSet,
    fixed_x: bool,
    inherit: [bool; 2],
) {
    use scicanvas_core::format::NumberFormat;
    let history_group = &mut *group;
    for x in [true, false] {
        axis_controls(ui, g, x, history_group, actual, fixed_x, inherit[usize::from(!x)]);
        if x {
            number_format(ui, "X 刻度格式", "props-x-format", &mut g.x_format, history_group);
        } else {
            number_format(ui, "左 Y 刻度格式", "props-y-format", &mut g.y_format, history_group);
        }
    }
    if g.has_right_axis_style() {
        let axis = actual.right_y.as_ref().unwrap_or(&actual.left_y);
        let reason = (!g.effective_y_scale().is_log()
            && g.effective_y_scale() != scicanvas_core::ticks::AxisScale::Linear)
            .then_some("该刻度类型使用固定刻度");
        spacing_controls(ui, "右 Y", &mut g.y2_ticks, axis, reason, None, history_group);
        ui.label("右 Y 范围");
        range_controls(
            ui,
            &mut g.y2_auto,
            &mut g.y2_min,
            &mut g.y2_max,
            [axis.lo, axis.hi],
            history_group,
        );
    }
    if g.has_right_axis_style() {
        let y2_format = g.y2_format;
        let linked_places = y2_format.unwrap_or(g.y_format).places();
        ui.label("右 Y 刻度格式");
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("props-y2-format")
                .selected_text(y2_format.map_or("跟随左 Y", |format| NumberFormat::KINDS[format.index()]))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut g.y2_format, None, "跟随左 Y");
                    for (i, name) in NumberFormat::KINDS.iter().enumerate() {
                        ui.selectable_value(
                            &mut g.y2_format,
                            Some(NumberFormat::from_index(i, linked_places)),
                            *name,
                        );
                    }
                });
            if let Some(format) = g.y2_format {
                if format.index() != 0 {
                    let mut places = format.places();
                    ui.label("小数位");
                    let response = ui.add(egui::DragValue::new(&mut places).range(0..=10));
                    edit_group(&response, history_group);
                    g.y2_format = Some(NumberFormat::from_index(format.index(), places));
                }
            }
        });
        ui.end_row();
    }

    if g.has_right_axis_style() {
        ui.label("右轴标题");
        edit_group(
            &dialogs::scientific_text(ui, &mut g.y2_title, &mut g.rich_text, "自动：长名称 (单位)"),
            history_group,
        );
        ui.end_row();
    }
}

fn axis_controls(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    x: bool,
    group: &mut Option<egui::Id>,
    actual: &scicanvas_core::coord::AxisSet,
    fixed_x: bool,
    inherit: bool,
) {
    ui.label(if x { "X 刻度类型" } else { "Y 刻度类型" });
    scale_selector(ui, g, x, group);
    ui.end_row();
    let scale = if x {
        g.effective_x_scale()
    } else {
        g.effective_y_scale()
    };
    let reason = if !g.projection.is_cartesian()
        || g.plot_type == PlotType::Pie
        || (x && fixed_x)
        || (!scale.is_log() && scale != scicanvas_core::ticks::AxisScale::Linear)
    {
        Some("该刻度类型使用固定刻度")
    } else if inherit {
        Some("刻度跟随联动的目标图层")
    } else {
        None
    };
    let linked = if x { g.link_x.is_some() } else { g.link_y.is_some() };
    let hint = (linked && !inherit && reason.is_none()).then_some("刻度类型与联动目标不同，只同步范围");
    let spacing = if x { &mut g.x_ticks } else { &mut g.y_ticks };
    spacing_controls(
        ui,
        if x { "X" } else { "左 Y" },
        spacing,
        if x { &actual.x } else { &actual.left_y },
        reason,
        hint,
        group,
    );
    ui.label(if x { "X 范围" } else { "左 Y 范围" });
    if x {
        range_controls(
            ui,
            &mut g.x_auto,
            &mut g.x_min,
            &mut g.x_max,
            [actual.x.lo, actual.x.hi],
            group,
        );
    } else {
        range_controls(
            ui,
            &mut g.y_auto,
            &mut g.y_min,
            &mut g.y_max,
            [actual.left_y.lo, actual.left_y.hi],
            group,
        );
    }
}

fn axis_style_controls(
    ui: &mut dialogs::Form<'_>,
    style: &mut scicanvas_core::page::AxisStyle,
    scale: f64,
    group: &mut Option<egui::Id>,
) {
    use scicanvas_core::scene::{pt_to_units, ResolvedAxisStyle};
    let defaults = ResolvedAxisStyle::new(&Default::default(), scale);
    let actual = ResolvedAxisStyle::new(style, scale);
    let pt = |v: f64| (v * scale / pt_to_units(1.)) as f32;
    ui.strong("线条与刻度");
    ui.end_row();
    for (key, label, value, automatic, min, max) in [
        (
            "axis-width",
            "轴线粗细",
            &mut style.axis_width_pt,
            pt(defaults.axis_width),
            0.1,
            8.,
        ),
        (
            "tick-width",
            "刻度线粗细",
            &mut style.tick_width_pt,
            pt(actual.axis_width),
            0.1,
            8.,
        ),
        (
            "major-length",
            "主刻度长度",
            &mut style.major_len_pt,
            pt(defaults.major_len),
            0.,
            20.,
        ),
        (
            "minor-length",
            "次刻度长度",
            &mut style.minor_len_pt,
            pt(defaults.minor_len),
            0.,
            20.,
        ),
    ] {
        auto_pt(ui, (key, label), value, automatic, min..=max, group);
    }
    ui.strong("文字大小");
    ui.end_row();
    for (key, label, value, automatic) in [
        (
            "tick-font",
            "刻度标签字号",
            &mut style.tick_font_pt,
            pt(defaults.tick_font),
        ),
        (
            "label-font",
            "轴标题字号",
            &mut style.label_font_pt,
            pt(defaults.label_font),
        ),
        (
            "title-font",
            "图标题字号",
            &mut style.title_font_pt,
            pt(defaults.title_font),
        ),
        (
            "legend-font",
            "图例字号",
            &mut style.legend_font_pt,
            pt(defaults.legend_font),
        ),
    ] {
        auto_pt(ui, (key, label), value, automatic, 1. ..=72., group);
    }
}

fn auto_pt(
    ui: &mut dialogs::Form<'_>,
    (key, label): (&str, &str),
    value: &mut Option<f32>,
    automatic: f32,
    range: std::ops::RangeInclusive<f32>,
    group: &mut Option<egui::Id>,
) {
    ui.label(label);
    ui.push_id(key, |ui| {
        ui.horizontal_wrapped(|ui| {
            let mut auto = value.is_none();
            let response = ui.checkbox(&mut auto, "自动");
            edit_group(&response, group);
            #[cfg(test)]
            ui.data_mut(|d| d.insert_temp(egui::Id::new(("axis-style-auto", key)), response.rect));
            if response.changed() {
                *value = (!auto).then_some(automatic);
            }
            let mut shown = value.unwrap_or(automatic);
            let response = ui.add_enabled(
                !auto,
                egui::DragValue::new(&mut shown)
                    .range(range)
                    .speed(0.1)
                    .max_decimals(3)
                    .suffix(" pt"),
            );
            edit_group(&response, group);
            #[cfg(test)]
            ui.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new(("axis-style-value", key)),
                    (response.rect, response.enabled(), shown),
                )
            });
            if response.changed() && !auto {
                *value = Some(shown);
            }
        });
    });
    ui.end_row();
}

fn spacing_controls(
    ui: &mut dialogs::Form<'_>,
    label: &str,
    spacing: &mut scicanvas_core::page::TickSpacing,
    axis: &scicanvas_core::ticks::Axis,
    reason: Option<&str>,
    hint: Option<&str>,
    group: &mut Option<egui::Id>,
) {
    let enabled = reason.is_none();
    let before = *spacing;
    ui.label(format!("{label} 主刻度间隔"));
    ui.push_id(("tick-spacing", label), |ui| {
        let response = ui.add_enabled_ui(enabled, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut auto = spacing.major_step.is_none();
                let toggle = ui.checkbox(&mut auto, "自动");
                edit_group(&toggle, group);
                let default = axis.ticks.windows(2).next().map_or(1., |p| {
                    if axis.scale.is_log() {
                        (axis.scale.forward(p[1]) - axis.scale.forward(p[0])).round().max(1.)
                    } else {
                        p[1] - p[0]
                    }
                });
                if toggle.changed() {
                    spacing.major_step = (!auto).then_some(default);
                }
                let mut value = spacing.major_step.unwrap_or(default);
                let input = ui.add_enabled(
                    !auto,
                    egui::DragValue::new(&mut value)
                        .speed(if axis.scale.is_log() { 1. } else { default / 20. })
                        .range(f64::MIN_POSITIVE..=f64::MAX),
                );
                edit_group(&input, group);
                #[cfg(test)]
                ui.data_mut(|d| {
                    d.insert_temp(
                        egui::Id::new(("axis-spacing-value", label)),
                        (input.rect, input.enabled()),
                    )
                });
                if input.changed() && !auto {
                    if axis.scale.is_log() && value.fract() != 0. {
                        ui.data_mut(|d| {
                            d.insert_temp(
                                egui::Id::new("axis-spacing-notice"),
                                "对数轴主刻度间隔应为整数".to_owned(),
                            )
                        });
                    } else {
                        spacing.major_step = Some(value);
                    }
                }
            });
        });
        if let Some(hint) = hint {
            response.response.clone().on_hover_text(hint);
        }
        if let Some(reason) = reason {
            response.response.on_disabled_hover_text(reason);
        }
    });
    ui.end_row();
    ui.label(format!("{label} 次刻度"));
    ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt(("axis-minor-count", label))
            .selected_text(spacing.minor_count.map_or("自动".into(), |n| {
                if n == 0 {
                    "无".into()
                } else {
                    n.to_string()
                }
            }))
            .show_ui(ui, |ui| {
                let response = ui.selectable_value(&mut spacing.minor_count, None, "自动");
                edit_group(&response, group);
                for count in 0..=if axis.scale.is_log() { 0 } else { 9 } {
                    let response = ui.selectable_value(
                        &mut spacing.minor_count,
                        Some(count),
                        if count == 0 { "无".into() } else { count.to_string() },
                    );
                    edit_group(&response, group);
                }
            });
    })
    .response
    .on_disabled_hover_text(reason.unwrap_or_default())
    .on_hover_text(hint.unwrap_or_default());
    ui.end_row();
    if *spacing != before && scicanvas_core::ticks::spacing_too_dense(axis.lo, axis.hi, axis.scale, spacing) {
        spacing.major_step = None;
        ui.data_mut(|d| {
            d.insert_temp(
                egui::Id::new("axis-spacing-notice"),
                "刻度间隔过小，已改用自动间隔".to_owned(),
            )
        });
    }
}

fn curve_offset_options(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    history_group: &mut Option<egui::Id>,
) {
    if g.offset.is_none() && !matches!(g.plot_type, PlotType::OffsetLine | PlotType::Waterfall) {
        return;
    }
    let mut offset = g.offset.unwrap_or_default();
    let before = offset;
    ui.label("曲线偏移");
    ui.checkbox(&mut offset.auto, "自动偏移");
    ui.end_row();
    for (label, value) in [("手动 dx", &mut offset.dx), ("手动 dy", &mut offset.dy)] {
        ui.label(label);
        let response = ui.add_enabled(!offset.auto, egui::DragValue::new(value).speed(0.1));
        edit_group(&response, history_group);
        ui.end_row();
    }
    if offset != before && offset.dx.is_finite() && offset.dy.is_finite() {
        g.offset = Some(offset);
    }
}

fn histogram_options(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    history_group: &mut Option<egui::Id>,
) {
    use scicanvas_core::page::{HistogramBins, HistogramOptions};
    if g.plot_type != PlotType::Histogram {
        return;
    }
    let mut options = g.histogram;
    ui.label("区间方式");
    let mut mode = match options.bins {
        HistogramBins::Auto => 0,
        HistogramBins::Count(_) => 1,
        HistogramBins::Width(_) => 2,
    };
    let before = mode;
    let labels = ["自动（Sturges）", "指定区间数", "指定宽度"];
    egui::ComboBox::from_id_salt("histogram-bins")
        .selected_text(labels[mode])
        .show_ui(ui, |ui| {
            for (index, label) in labels.iter().enumerate() {
                edit_group(&ui.selectable_value(&mut mode, index, *label), history_group);
            }
        });
    if mode != before {
        options.bins = match mode {
            1 => HistogramBins::Count(10),
            2 => HistogramBins::Width(1.0),
            _ => HistogramBins::Auto,
        };
    }
    ui.end_row();
    match &mut options.bins {
        HistogramBins::Auto => {}
        HistogramBins::Count(n) => {
            ui.label("区间数");
            edit_group(
                &ui.add(
                    egui::DragValue::new(n)
                        .range(1..=HistogramOptions::MAX_BINS)
                        .suffix(" 个区间"),
                ),
                history_group,
            );
            ui.end_row();
        }
        HistogramBins::Width(width) => {
            ui.label("区间宽度");
            edit_group(
                &ui.add(egui::DragValue::new(width).speed(0.1))
                    .on_hover_text("区间数超过 10000 时采用自动区间数"),
                history_group,
            );
            ui.end_row();
        }
    }
    ui.label("范围");
    let mut manual = options.range.is_some();
    let response = ui.checkbox(&mut manual, "手动范围");
    edit_group(&response, history_group);
    if response.changed() {
        options.range = manual.then_some([g.x_min, g.x_max]);
    }
    ui.end_row();
    if let Some([lo, hi]) = &mut options.range {
        ui.label("起止值");
        ui.horizontal(|ui| {
            edit_group(
                &ui.add(egui::DragValue::new(lo).prefix("起点 ").speed(0.1)),
                history_group,
            );
            edit_group(
                &ui.add(egui::DragValue::new(hi).prefix("终点 ").speed(0.1)),
                history_group,
            );
        });
        ui.end_row();
    }
    ui.label("分布");
    ui.vertical(|ui| {
        edit_group(&ui.checkbox(&mut options.cumulative, "累积计数"), history_group);
        edit_group(&ui.checkbox(&mut options.normal_curve, "正态分布曲线"), history_group);
    });
    ui.end_row();
    if options.is_valid() {
        g.histogram = options;
    } else {
        ui.label("设置提示");
        let error_color = crate::theme::palette_for(ui.ctx()).error;
        ui.colored_label(error_color, "区间数需为 1–10000，宽度为正数，起点小于终点。");
        ui.end_row();
    }
}

fn layer_style(ui: &mut dialogs::Form<'_>, g: &mut scicanvas_core::page::Layer, history_group: &mut Option<egui::Id>) {
    ui.label("线宽");
    edit_group(
        &ui.add(
            egui::DragValue::new(&mut g.line_width)
                .range(0.5..=6.0)
                .speed(0.1)
                .suffix(" pt"),
        ),
        history_group,
    );
    ui.end_row();
    ui.label("符号大小");
    edit_group(
        &ui.add(
            egui::DragValue::new(&mut g.symbol_size)
                .range(2.0..=20.0)
                .speed(0.1)
                .suffix(" pt"),
        ),
        history_group,
    );
    ui.end_row();
    if g.plot_type == PlotType::Area {
        ui.label("填充透明度");
        edit_group(
            &ui.add(egui::Slider::new(&mut g.area_opacity, 0.0..=1.0)),
            history_group,
        );
        ui.end_row();
    }
    ui.label("显示");
    ui.checkbox(&mut g.legend, "图例");
    ui.end_row();
}

fn labels(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    cols: &[(String, String)],
    history_group: &mut Option<egui::Id>,
) {
    ui.label("显示");
    ui.checkbox(&mut g.labels.visible, "数据标签");
    ui.end_row();
    if g.labels.visible {
        ui.label("标签来源");
        use scicanvas_core::page::LabelSource;
        egui::ComboBox::from_id_salt("label-source")
            .selected_text(match g.labels.source {
                LabelSource::Value => "Y 数值",
                LabelSource::XY => "X / Y",
                LabelSource::Row => "原始行号",
                LabelSource::Column => "指定列文本",
            })
            .show_ui(ui, |ui| {
                for (value, label) in [
                    (LabelSource::Value, "Y 数值"),
                    (LabelSource::XY, "X / Y"),
                    (LabelSource::Row, "原始行号"),
                    (LabelSource::Column, "指定列文本"),
                ] {
                    ui.selectable_value(&mut g.labels.source, value, label);
                }
            });
        ui.end_row();
        if g.labels.source == LabelSource::Column {
            ui.label("标签列");
            egui::ComboBox::from_id_salt("label-column")
                .selected_text(g.labels.column.as_deref().unwrap_or("请选择"))
                .show_ui(ui, |ui| {
                    for (k, name) in cols {
                        ui.selectable_value(&mut g.labels.column, Some(k.clone()), name);
                    }
                });
            ui.end_row();
        }
        if g.transform == scicanvas_core::plotspec::Transform::Mean {
            ui.label("均值视图");
            ui.label("使用数值或 X/Y 标签");
            ui.end_row();
        }
        ui.label("标签字号");
        edit_group(
            &ui.add(
                egui::DragValue::new(&mut g.labels.size)
                    .range(6.0..=32.0)
                    .speed(0.1)
                    .suffix(" pt"),
            ),
            history_group,
        );
        ui.end_row();
        ui.label("标签偏移");
        edit_group(
            &ui.add(
                egui::DragValue::new(&mut g.labels.offset)
                    .range(0.0..=40.0)
                    .speed(0.1)
                    .suffix(" pt"),
            ),
            history_group,
        );
        ui.end_row();
    }
}

fn error_bars(ui: &mut dialogs::Form<'_>, g: &mut scicanvas_core::page::Layer, history_group: &mut Option<egui::Id>) {
    ui.label("误差棒");
    ui.checkbox(&mut g.error_bars.visible, "显示 X / Y 误差");
    ui.end_row();
    ui.label("误差端帽");
    edit_group(
        &ui.add(
            egui::DragValue::new(&mut g.error_bars.cap)
                .range(0.0..=20.0)
                .speed(0.1)
                .suffix(" pt"),
        ),
        history_group,
    );
    ui.end_row();
    ui.label("误差线宽");
    edit_group(
        &ui.add(
            egui::DragValue::new(&mut g.error_bars.width)
                .range(0.5..=6.0)
                .speed(0.1)
                .suffix(" pt"),
        ),
        history_group,
    );
    ui.end_row();
}

fn reference_lines(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    gid: u64,
    history_group: &mut Option<egui::Id>,
) {
    use scicanvas_core::page::{ReferenceAxis, ReferenceLine};
    ui.label("参考线");
    ui.vertical(|ui| {
        ui.horizontal_wrapped(|ui| {
            let vertical = ui.button("＋垂直");
            edit_group(&vertical, history_group);
            if vertical.clicked() {
                g.reference_lines.push(ReferenceLine {
                    axis: ReferenceAxis::X,
                    value: g.effective_x_scale().default_value(),
                    ..Default::default()
                });
            }
            let horizontal = ui.button("＋水平");
            edit_group(&horizontal, history_group);
            if horizontal.clicked() {
                g.reference_lines.push(ReferenceLine {
                    axis: ReferenceAxis::YLeft,
                    value: g.effective_y_scale().default_value(),
                    ..Default::default()
                });
            }
        });
        let mut remove = None;
        let has_right_axis = g.has_right_axis_style();
        for (index, line) in g.reference_lines.iter_mut().enumerate() {
            ui.horizontal_wrapped(|ui| {
                let axis = egui::ComboBox::from_id_salt(("reference-axis", gid, index))
                    .selected_text(line.axis.label())
                    .show_ui(ui, |ui| {
                        for axis in ReferenceAxis::ALL {
                            ui.add_enabled_ui(axis != ReferenceAxis::YRight || has_right_axis, |ui| {
                                ui.selectable_value(&mut line.axis, axis, axis.label());
                            });
                        }
                    })
                    .response;
                edit_group(&axis, history_group);
                let value = ui.add(egui::DragValue::new(&mut line.value).speed(0.1).max_decimals(6));
                edit_group(&value, history_group);
                let color = ui.color_edit_button_srgb(&mut line.color);
                edit_group(&color, history_group);
                let width = ui.add(
                    egui::DragValue::new(&mut line.width)
                        .range(0.2..=8.0)
                        .speed(0.1)
                        .prefix("线宽 ")
                        .suffix(" pt"),
                );
                edit_group(&width, history_group);
                let dashed = ui.checkbox(&mut line.dashed, "虚线");
                edit_group(&dashed, history_group);
                let delete = ui.small_button("删除");
                edit_group(&delete, history_group);
                if delete.clicked() {
                    remove = Some(index);
                }
            });
        }
        if let Some(index) = remove {
            g.reference_lines.remove(index);
        }
    });
    ui.end_row();
}

fn curve_style(
    ui: &mut egui::Ui,
    g: &mut scicanvas_core::page::Layer,
    gid: u64,
    props_layer: usize,
    cols: &[(String, String)],
    options: &SourceOptions,
    history_group: &mut Option<egui::Id>,
) {
    // 逐曲线样式：选一条数据曲线，单独设图型、颜色、符号、线宽、符号大小和右侧 Y 轴
    let curve_keys = g.plot_sources(false);
    if !curve_keys.is_empty() {
        props_section(ui, "curves", "曲线样式", false, |ui| {
            use scicanvas_core::page::CurveStyle;
            let pick_id = egui::Id::new(("props-curve-pick", gid, props_layer));
            let mut key = ui
                .data(|d| d.get_temp::<DataRef>(pick_id))
                .filter(|k| curve_keys.contains(k))
                .unwrap_or_else(|| curve_keys[0].clone());
            let name_of = |source: &DataRef| {
                cols.iter()
                    .find(|(c, _)| Some(source.book) == g.book_id && c == &source.col)
                    .map(|(_, n)| n.clone())
                    .or_else(|| options.curve_names.get(source).cloned())
                    .unwrap_or_else(|| {
                        if source.book == 0 {
                            source.col.clone()
                        } else {
                            source.key(g.book_id)
                        }
                    })
            };
            ui.label("曲线");
            egui::ComboBox::from_id_salt(("props-curve", gid))
                .selected_text(name_of(&key))
                .show_ui(ui, |ui| {
                    for k in &curve_keys {
                        ui.selectable_value(&mut key, k.clone(), name_of(k));
                    }
                });
            ui.data_mut(|d| d.insert_temp(pick_id, key.clone()));
            ui.end_row();
            let mut style = g.source_style(&key).cloned().unwrap_or_default();
            let mapping = options.mapping_columns.get(&key.book).cloned().unwrap_or_default();

            ui.label("图例文字");
            edit_group(
                &dialogs::scientific_text(ui, &mut style.legend_label, &mut g.rich_text, "自动：曲线名称"),
                history_group,
            );
            ui.end_row();
            ui.label("图型");
            let text = style.kind.map_or("跟随图层", |k| k.label());
            ui.add_enabled_ui(
                !g.plot_type.is_stacked() && g.plot_type != PlotType::HorizontalBar,
                |ui| {
                    egui::ComboBox::from_id_salt(("props-curve-kind", gid))
                        .selected_text(text)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut style.kind, None, "跟随图层");
                            for k in CurveStyle::KINDS {
                                ui.selectable_value(&mut style.kind, Some(k), k.label());
                            }
                        });
                },
            );
            ui.end_row();
            ui.label("颜色");
            ui.horizontal_wrapped(|ui| {
                let mut own = style.color.is_some();
                ui.checkbox(&mut own, "自定义");
                let mut rgb = style.color.unwrap_or([15, 77, 146]);
                let r = ui.add_enabled_ui(own, |ui| ui.color_edit_button_srgb(&mut rgb)).inner;
                edit_group(&r, history_group);
                style.color = own.then_some(rgb);
            });
            ui.end_row();
            ui.label("符号");
            const NAMES: [&str; 8] = ["圆", "方块", "上三角", "下三角", "菱形", "左三角", "右三角", "六边形"];
            let label = |sym: scicanvas_core::Symbol| {
                scicanvas_core::SYMBOLS
                    .iter()
                    .position(|s| *s == sym)
                    .map_or("", |i| NAMES[i])
            };
            egui::ComboBox::from_id_salt(("props-curve-symbol", gid))
                .selected_text(style.symbol.map_or("跟随图层", label))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut style.symbol, None, "跟随图层");
                    for sym in scicanvas_core::SYMBOLS {
                        ui.selectable_value(&mut style.symbol, Some(sym), label(sym));
                    }
                });
            ui.end_row();
            for (name, value, default, range) in [
                ("线宽", &mut style.line_width, g.line_width, 0.2..=8.0),
                ("符号大小", &mut style.symbol_size, g.symbol_size, 1.0..=20.0),
            ] {
                ui.label(name);
                ui.horizontal_wrapped(|ui| {
                    let mut own = value.is_some();
                    ui.checkbox(&mut own, "自定义");
                    let mut v = value.unwrap_or(default);
                    let r = ui.add_enabled(own, egui::DragValue::new(&mut v).range(range).speed(0.1).suffix(" pt"));
                    edit_group(&r, history_group);
                    *value = own.then_some(v);
                });
                ui.end_row();
            }
            pattern_properties(ui, &mut style, history_group);
            ui.label("坐标轴");
            ui.checkbox(&mut style.right_axis, "右侧 Y 轴");
            ui.end_row();

            point_style_properties(ui, gid, &key, &mut style, &mapping, history_group);
            g.set_source_style(&key, (!style.is_default()).then_some(style));
        });
    }
}

fn pattern_properties(
    ui: &mut dialogs::Form<'_>,
    style: &mut scicanvas_core::page::CurveStyle,
    group: &mut Option<egui::Id>,
) {
    use scicanvas_core::page::PatternKind;
    let mut kind = style.pattern.map(|p| p.kind);
    ui.label("填充图案");
    egui::ComboBox::from_id_salt("curve-fill-pattern")
        .width(110.)
        .selected_text(kind.map_or("无", |p| p.label()))
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut kind, None, "无");
            for pattern in PatternKind::ALL {
                ui.selectable_value(&mut kind, Some(pattern), pattern.label());
            }
        });
    ui.end_row();
    let mut candidate = kind.map(|kind| {
        let mut pattern = style.pattern.unwrap_or_default();
        pattern.kind = kind;
        pattern
    });
    if let Some(pattern) = &mut candidate {
        ui.label("图案间距");
        edit_group(
            &ui.add(
                egui::DragValue::new(&mut pattern.spacing_pt)
                    .range(0.5..=96.)
                    .speed(0.5)
                    .suffix(" pt"),
            ),
            group,
        );
        ui.end_row();
        ui.label("图案线宽/点径");
        edit_group(
            &ui.add(
                egui::DragValue::new(&mut pattern.width_pt)
                    .range(0.1..=8.)
                    .speed(0.1)
                    .suffix(" pt"),
            ),
            group,
        );
        ui.end_row();
        ui.label("图案颜色");
        ui.horizontal_wrapped(|ui| {
            let mut own = pattern.color.is_some();
            ui.checkbox(&mut own, "自定义");
            let mut color = pattern.color.unwrap_or([0, 0, 0]);
            if own {
                edit_group(&ui.color_edit_button_srgb(&mut color), group);
            }
            pattern.color = own.then_some(color);
        });
        ui.end_row();
    }
    if let Some(error) = candidate.as_ref().and_then(|p| p.validate().err()) {
        dialogs::field_error(ui, &error);
        ui.end_row();
    } else {
        style.pattern = candidate;
    }
}

fn point_style_properties(
    ui: &mut dialogs::Form<'_>,
    gid: u64,
    key: &DataRef,
    style: &mut scicanvas_core::page::CurveStyle,
    mapping: &MappingColumns,
    history_group: &mut Option<egui::Id>,
) {
    use scicanvas_core::page::SymbolFill;
    ui.label(RichText::new("符号边框、填充与逐点映射").strong());
    ui.label("");
    ui.end_row();

    ui.label("符号填充");
    let mut fill = style.symbol_fill.unwrap_or_default();
    let fill_label = match fill {
        SymbolFill::MatchCurve => "跟随曲线颜色",
        SymbolFill::Hollow => "空心",
        SymbolFill::Color(_) => "自定义颜色",
    };
    let response = egui::ComboBox::from_id_salt(("props-symbol-fill", gid, key.clone()))
        .selected_text(fill_label)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut fill, SymbolFill::MatchCurve, "跟随曲线颜色");
            ui.selectable_value(&mut fill, SymbolFill::Hollow, "空心");
            ui.selectable_value(&mut fill, SymbolFill::Color([15, 77, 146]), "自定义颜色");
        })
        .response;
    edit_group(&response, history_group);
    if let SymbolFill::Color(mut color) = fill {
        let response = ui.color_edit_button_srgb(&mut color);
        edit_group(&response, history_group);
        fill = SymbolFill::Color(color);
    }
    style.symbol_fill = (fill != SymbolFill::MatchCurve).then_some(fill);
    ui.end_row();

    ui.label("边框");
    ui.horizontal_wrapped(|ui| {
        let mut enabled = style.symbol_border_color.is_some() || style.symbol_border_width.is_some();
        let response = ui.checkbox(&mut enabled, "启用");
        edit_group(&response, history_group);
        if enabled {
            let mut color = style.symbol_border_color.unwrap_or([0, 0, 0]);
            let response = ui.color_edit_button_srgb(&mut color);
            edit_group(&response, history_group);
            style.symbol_border_color = Some(color);
            let mut width = style.symbol_border_width.unwrap_or(0.6);
            let response = ui.add(
                egui::DragValue::new(&mut width)
                    .range(0.0..=8.0)
                    .speed(0.1)
                    .suffix(" pt"),
            );
            edit_group(&response, history_group);
            style.symbol_border_width = Some(width);
        } else {
            style.symbol_border_color = None;
            style.symbol_border_width = None;
        }
    });
    ui.end_row();

    ui.label("颜色映射列");
    mapped_column_combo(
        ui,
        ("props-color-map", gid, key.clone()),
        &mut style.color_column,
        &mapping.color,
        history_group,
    );
    ui.end_row();
    ui.label("大小映射列");
    mapped_column_combo(
        ui,
        ("props-size-map", gid, key.clone()),
        &mut style.size_column,
        &mapping.size,
        history_group,
    );
    ui.end_row();
    if style.size_column.is_some() {
        ui.label("大小映射");
        ui.checkbox(&mut style.size_by_area, "面积正比数值");
        ui.end_row();
        ui.label("映射尺寸范围");
        let mut range = style.size_range.unwrap_or([2.0, 12.0]);
        ui.horizontal_wrapped(|ui| {
            ui.label("最小");
            let response = ui.add_enabled(
                !style.size_by_area,
                egui::DragValue::new(&mut range[0])
                    .range(1.0..=20.0)
                    .speed(0.1)
                    .suffix(" pt"),
            );
            edit_group(&response, history_group);
            ui.label("最大");
            let response = ui.add(
                egui::DragValue::new(&mut range[1])
                    .range(1.0..=20.0)
                    .speed(0.1)
                    .suffix(" pt"),
            );
            edit_group(&response, history_group);
        });
        style.size_range = Some(range);
        ui.end_row();
    } else {
        style.size_range = None;
    }
    ui.label("形状映射列");
    mapped_column_combo(
        ui,
        ("props-symbol-map", gid, key.clone()),
        &mut style.symbol_column,
        &mapping.symbol,
        history_group,
    );
    ui.end_row();
}

fn mapped_column_combo(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash,
    value: &mut Option<String>,
    columns: &[(String, String)],
    history_group: &mut Option<egui::Id>,
) {
    let response = egui::ComboBox::from_id_salt(id)
        .selected_text(
            value
                .as_ref()
                .and_then(|key| columns.iter().find(|(k, _)| k == key))
                .map_or("无", |(_, name)| name.as_str()),
        )
        .show_ui(ui, |ui| {
            ui.selectable_value(value, None, "无");
            for (key, label) in columns {
                ui.selectable_value(value, Some(key.clone()), label);
            }
        })
        .response;
    edit_group(&response, history_group);
}

fn source_rows(
    ui: &mut egui::Ui,
    g: &mut scicanvas_core::page::Layer,
    key: &DataRef,
    history_group: &mut Option<egui::Id>,
) {
    let draft = g.draft();
    let raw = key.key(g.book_id);
    let before = draft
        .row_by_y
        .get(&raw)
        .copied()
        .unwrap_or(if Some(key.book) == g.book_id { g.rows } else { None });
    let mut all = before.is_none();
    let (mut start, mut end) = before.map(|(a, b)| (a + 1, b + 1)).unwrap_or((1, 100));
    ui.horizontal(|ui| {
        ui.checkbox(&mut all, "全部");
        ui.add_enabled_ui(!all, |ui| {
            ui.label("从");
            edit_group(
                &ui.add(egui::DragValue::new(&mut start).range(1..=1_000_000_000)),
                history_group,
            );
            ui.label("到");
            edit_group(
                &ui.add(egui::DragValue::new(&mut end).range(1..=1_000_000_000)),
                history_group,
            );
        });
    });
    let after = if all { None } else { Some((start - 1, end - 1)) };
    if before != after {
        if let Err(error) = g.set_source_rows(key, after) {
            dialogs::field_error(ui, &error);
        }
    }
}
fn function_properties(
    ui: &mut dialogs::Form<'_>,
    g: &mut scicanvas_core::page::Layer,
    group: &mut Option<egui::Id>,
) -> Option<usize> {
    let (mut edit, mut remove) = (None, None);
    let default = g.line_width;
    for (i, function) in g.functions.iter_mut().enumerate() {
        ui.label(format!("y = {}", function.expr));
        ui.horizontal(|ui| {
            ui.label("线宽");
            let mut width = function.style.line_width.unwrap_or(default);
            let response = ui.add(
                egui::DragValue::new(&mut width)
                    .range(0.1..=20.)
                    .speed(0.1)
                    .suffix(" pt"),
            );
            if response.changed() {
                function.style.line_width = Some(width);
            }
            edit_group(&response, group);
            if ui.button("编辑…").clicked() {
                edit = Some(i);
            }
            if ui.button("删除").clicked() {
                remove = Some(i);
            }
        });
        ui.end_row();
    }
    if let Some(i) = remove {
        g.functions.remove(i);
    }
    edit
}

fn scale_selector(
    ui: &mut egui::Ui,
    g: &mut scicanvas_core::page::Layer,
    x: bool,
    history_group: &mut Option<egui::Id>,
) {
    use scicanvas_core::ticks::AxisScale;
    let before = if x {
        g.effective_x_scale()
    } else {
        g.effective_y_scale()
    };
    let mut scale = before;
    let id = ui.id().with(("axis-scale", x));
    if x && !g.projection.is_cartesian() {
        ui.label("角度轴");
        return;
    }
    let response = egui::ComboBox::from_id_salt(id)
        .width(90.0)
        .selected_text(scale.label())
        .show_ui(ui, |ui| {
            dialogs::axis_scale_options(ui, &mut scale);
        })
        .response;
    edit_group(&response, history_group);
    if scale != before {
        match g.set_axis_scale(x, scale) {
            Ok(()) => ui.data_mut(|d| {
                d.remove::<String>(id);
            }),
            Err(error) => ui.data_mut(|d| d.insert_temp(id, error)),
        }
    }
    if let Some(error) = ui.data(|d| d.get_temp::<String>(id)) {
        dialogs::field_error(ui, &error);
    }
    let (auto, min, max) = if x {
        (g.x_auto, g.x_min, g.x_max)
    } else {
        (g.y_auto, g.y_min, g.y_max)
    };
    if scale == AxisScale::Reciprocal && !auto && min <= 0.0 && max >= 0.0 {
        dialogs::hint(ui, "倒数轴范围需使用同号上下限。");
    }
}

#[cfg(test)]
mod histogram_tests {
    #[test]
    fn b7_pattern_dropdown_real_controls() {
        use scicanvas_core::page::{CurveStyle, PatternKind};
        let ctx = egui::Context::default();
        crate::fonts::setup(&ctx);
        ctx.style_mut(|s| s.animation_time = 0.);
        let mut state = (CurveStyle::default(), None);
        let mut harness = crate::test_ui::Harness::new(
            ctx,
            Some(egui::vec2(700., 500.)),
            |state: &mut (CurveStyle, Option<egui::Id>), ctx: &egui::Context| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    dialogs::form(ui, "pattern-controls", |ui| {
                        super::pattern_properties(ui, &mut state.0, &mut state.1)
                    });
                });
            },
        );
        for _ in 0..3 {
            harness.frame(&mut state, vec![]);
        }
        let out = harness.frame(&mut state, vec![]);
        harness.click_text(&mut state, &out, "无");
        let out = harness.frame(&mut state, vec![]);
        harness.click_text(&mut state, &out, "交叉线");
        assert_eq!(state.0.pattern.unwrap().kind, PatternKind::Cross);
    }

    use super::*;
    use scicanvas_core::{page::HistogramBins, project_file, scene};

    #[test]
    fn histogram_property_controls_update_plot_undo_and_save() {
        let ctx = egui::Context::default();
        crate::fonts::setup(&ctx);
        let mut app = SciApp::initial(crate::theme::palette(egui::Theme::Light));
        app.project.graph_mut(2).unwrap().first_layer_mut().plot_type = PlotType::Histogram;
        app.props_for = Some(2);
        let mut harness = crate::test_ui::Harness::new(
            ctx,
            Some(egui::vec2(1400.0, 2200.0)),
            |app: &mut SciApp, ctx: &egui::Context| {
                app.props_window(ctx);
                app.finish_edit();
            },
        );
        for _ in 0..3 {
            harness.frame(&mut app, vec![]);
        }
        let output = harness.frame(&mut app, vec![]);
        harness.click_text(&mut app, &output, "自动（Sturges）");
        let output = harness.frame(&mut app, vec![]);
        harness.click_text(&mut app, &output, "指定区间数");
        let output = harness.frame(&mut app, vec![]);
        assert_eq!(
            app.project.graph(2).unwrap().first_layer().histogram.bins,
            HistogramBins::Count(10)
        );
        let (_, plots) = app
            .project
            .graph(2)
            .unwrap()
            .first_layer()
            .prepared_plots_in(app.project.book(1).unwrap(), &|_| None);
        assert_eq!(plots[0].series.points.len(), 10);
        let before = app.project.clone();
        let output = harness.click_text(&mut app, &output, "正态分布曲线");
        assert!(app.project.graph(2).unwrap().first_layer().histogram.normal_curve);
        let after = app.project.clone();
        let sc = scene::layout_page(app.project.graph(2).unwrap(), &app.project, &[]);
        assert!(sc
            .items
            .iter()
            .any(|item| item.clip.is_some()
                && matches!(&item.prim, scene::Prim::Polyline { pts, .. } if pts.len() == 100)));
        assert_eq!(app.history.undo_label(), Some("绘图属性"));
        app.undo();
        assert_eq!(app.project, before);
        app.redo();
        assert_eq!(app.project, after);
        let output = harness.click_text(&mut app, &output, "累积计数");
        assert!(crate::test_ui::find_text(&output, "累积计数").is_some());
        let layer = app.project.graph(2).unwrap().first_layer();
        assert!(layer.histogram.cumulative);
        assert_eq!(layer.y_axis_title(app.project.book(1)), "累积计数");
        let (_, plots) = layer.prepared_plots_in(app.project.book(1).unwrap(), &|_| None);
        assert!(plots[0].series.points.windows(2).all(|p| p[0][1] <= p[1][1]));
        let loaded = project_file::from_scv(&project_file::to_scv(&app.project).unwrap()).unwrap();
        assert_eq!(loaded, app.project);
        assert_eq!(loaded.version, scicanvas_core::PROJECT_VERSION);
        harness.click_text(&mut app, &output, "指定区间数");
        let output = harness.frame(&mut app, vec![]);
        harness.click_text(&mut app, &output, "指定宽度");
        let output = harness.frame(&mut app, vec![]);
        assert_eq!(
            app.project.graph(2).unwrap().first_layer().histogram.bins,
            HistogramBins::Width(1.0)
        );
        let before_invalid = app.project.clone();
        let at = crate::test_ui::text_rect(&output, "1.0").unwrap().center();
        harness.click(&mut app, at);
        harness.click(&mut app, at);
        harness.frame(
            &mut app,
            vec![egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers {
                    ctrl: true,
                    ..Default::default()
                },
            }],
        );
        let output = harness.frame(&mut app, vec![egui::Event::Text("0".into())]);
        assert!(crate::test_ui::find_text(&output, "区间数需为 1–10000，宽度为正数，起点小于终点。").is_some());
        assert_eq!(app.project, before_invalid);
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;
    #[test]
    fn r16_color_mapping_is_available_with_histogram_and_polar_settings() {
        for kind in [PlotType::Histogram, PlotType::PolarScatter] {
            let ctx = egui::Context::default();
            crate::fonts::setup(&ctx);
            ctx.style_mut(|s| s.animation_time = 0.0);
            let mut app = SciApp::initial(crate::theme::palette(egui::Theme::Light));
            let layer = app.project.graph_mut(2).unwrap().first_layer_mut();
            layer.set_plot_type(kind).unwrap();
            layer.edit_styles(|styles| styles.entry("B".into()).or_default().color_column = Some("C".into()));
            app.props_for = Some(2);
            let mut h = crate::test_ui::Harness::new(
                ctx,
                Some(egui::vec2(1600., 2600.)),
                |a: &mut SciApp, c: &egui::Context| a.props_window(c),
            );
            for _ in 0..5 {
                h.frame(&mut app, vec![]);
            }
            let out = h.frame(&mut app, vec![]);
            assert!(crate::test_ui::find_text(
                &out,
                if kind == PlotType::Histogram {
                    "直方图"
                } else {
                    "极坐标"
                }
            )
            .is_some());
            assert!(crate::test_ui::find_text(&out, "颜色映射").is_some());
            assert!(crate::test_ui::find_text(&out, "刻度数字格式").is_none());
            h.click_text(&mut app, &out, "手动");
            let out = h.frame(&mut app, vec![]);
            let at = crate::test_ui::text_rect(&out, "80.0%")
                .or_else(|| crate::test_ui::text_rect(&out, "80%"))
                .unwrap()
                .center();
            h.click(&mut app, at);
            h.frame(
                &mut app,
                vec![egui::Event::Key {
                    key: egui::Key::A,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::CTRL,
                }],
            );
            h.frame(&mut app, vec![egui::Event::Text("200".into())]);
            h.key(egui::Key::Enter, |c| app.props_window(c));
            let pos = app
                .project
                .graph(2)
                .unwrap()
                .first_layer()
                .color_scale
                .as_ref()
                .unwrap()
                .position
                .unwrap();
            assert!(pos.into_iter().all(|p| (0.0..=1.0).contains(&p)));
        }
    }
}

#[cfg(test)]
mod detail_tests {
    use super::*;
    #[test]
    fn h2_page_rows_are_vertically_ordered() {
        let ctx = egui::Context::default();
        crate::fonts::setup(&ctx);
        ctx.style_mut(|s| s.animation_time = 0.);
        let mut app = SciApp::initial(crate::theme::palette(egui::Theme::Light));
        app.props_for = Some(2);
        let mut h = crate::test_ui::Harness::new(
            ctx,
            Some(egui::vec2(1500., 2000.)),
            |a: &mut SciApp, c: &egui::Context| a.props_window(c),
        );
        for _ in 0..4 {
            h.frame(&mut app, vec![]);
        }
        let out = h.frame(&mut app, vec![]);
        h.click_text(&mut app, &out, "页面与图层");
        let out = h.frame(&mut app, vec![]);
        let ys: Vec<_> = ["页面尺寸", "页边距", "页面背景", "排版列数"]
            .into_iter()
            .map(|label| crate::test_ui::text_rect(&out, label).unwrap().center().y)
            .collect();
        assert!(ys.windows(2).all(|v| v[0] < v[1]));
    }
}

#[cfg(test)]
mod range_review_tests {
    use super::*;

    #[test]
    fn p10_manual_range_starts_at_the_current_auto_range() {
        let ctx = egui::Context::default();
        crate::fonts::setup(&ctx);
        let mut values = (true, -100., 100.);
        let mut h = crate::test_ui::Harness::new(
            ctx,
            Some(egui::vec2(600., 200.)),
            |values: &mut (bool, f64, f64), ctx: &egui::Context| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    dialogs::form(ui, "range-review", |ui| {
                        ui.label("范围");
                        range_controls(ui, &mut values.0, &mut values.1, &mut values.2, [2., 8.], &mut None)
                    });
                });
            },
        );
        for _ in 0..3 {
            h.frame(&mut values, vec![]);
        }
        let out = h.frame(&mut values, vec![]);
        h.click_text(&mut values, &out, "自动");
        assert_eq!(values, (false, 2., 8.));
    }
}
