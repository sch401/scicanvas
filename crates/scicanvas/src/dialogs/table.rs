use super::*;

impl Dialog {
    pub(super) fn show_table(&mut self, ctx: &egui::Context, pal: &Palette, open: &mut bool) -> Action {
        let Self::Table { title, rows, note } = self else {
            unreachable!()
        };
        let mut action = Action::None;
        window(ctx, title)
            .centered()
            .default_width(crate::theme::dialog::MEDIUM)
            .open(open)
            .show(ctx, |ui| {
                egui::ScrollArea::both().max_height(420.0).show(ui, |ui| {
                    table_grid(ui, "result-table", rows, pal);
                });
                ui.label(RichText::new(note.as_str()).small().color(pal.weak));

                let text = rows.iter().map(|r| r.join("\t")).collect::<Vec<_>>().join("\n");
                action = result_actions(
                    ui,
                    title,
                    rows,
                    format!("## {title}\n\n{}\n{note}", md_table(rows)),
                    text,
                );
            });
        action
    }
}
