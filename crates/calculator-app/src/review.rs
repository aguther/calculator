use super::*;
use calculator_core::ModeState;
use std::collections::{BTreeSet, VecDeque};

type Snapshot = (ModeState, BTreeSet<usize>);
#[derive(Default)]
pub(super) struct Timeline {
    pub checked: BTreeSet<usize>,
    undo: VecDeque<Snapshot>,
    redo: Vec<Snapshot>,
    typing: bool,
}
impl Timeline {
    fn record(&mut self, old: Snapshot) {
        while self.undo.len() >= 100 {
            self.undo.pop_front();
        }
        self.undo.push_back(old);
        self.redo.clear();
        self.typing = false;
    }
}
#[derive(Default)]
pub(super) struct Review {
    pub open: bool,
    pub scroll: Option<(bool, f32, bool)>,
    pub edit: Option<Edit>,
    pub modes: [Timeline; 2],
    pub format: u8,
    message: Option<(String, f64)>,
}
pub(super) struct Edit {
    pub index: usize,
    pub number: usize,
    pub raw: String,
    pub invalid: bool,
}
impl CalculatorApp {
    pub(super) fn duration_text(&self) -> Option<String> {
        if self.review.format == 0 {
            return None;
        }
        let value = self.calculator.duration()?;
        match self.review.format {
            1 => Some(format!("{} h", format_number(value / 3600.))),
            2 => Some(format!("{} min", format_number(value / 60.))),
            _ => None,
        }
    }
    pub(super) fn record_action(&mut self, action: Action) -> bool {
        if matches!(action, Action::Mode(_)) {
            return self.calculator.apply(action);
        }
        if matches!(action, Action::CycleTime) {
            self.review.format = (self.review.format + 1) % 3;
            return true;
        }
        let t = &mut self.review.modes[self.calculator.mode as usize];
        let old = (self.calculator.state().clone(), t.checked.clone());
        if matches!(action, Action::Undo) {
            t.typing = false;
            if let Some((state, checks)) = t.undo.pop_back() {
                *self.calculator.state_mut() = state;
                t.checked = checks;
                self.calculator.notice.clear();
            } else if self.calculator.apply(action) {
                t.checked
                    .retain(|i| *i < self.calculator.state().steps.len());
            } else {
                return false;
            }
            if t.redo.len() == 100 {
                t.redo.remove(0);
            }
            t.redo.push(old);
            return true;
        }
        if !self.calculator.apply(action) {
            return false;
        }
        let typing = matches!(action, Action::Digit(_) | Action::Separator);
        if !typing || !t.typing {
            t.record(old);
        }
        t.typing = typing;
        let now = self.calculator.state();
        t.checked.retain(|&i| i < now.steps.len());
        true
    }
    fn redo(&mut self) {
        let t = &mut self.review.modes[self.calculator.mode as usize];
        if let Some((state, checks)) = t.redo.pop() {
            t.undo.push_back((
                self.calculator.state().clone(),
                std::mem::replace(&mut t.checked, checks),
            ));
            *self.calculator.state_mut() = state;
            self.calculator.notice.clear();
            self.dirty = true;
        }
    }
    pub(super) fn history_buttons(&mut self, ui: &mut egui::Ui, value: egui::Rect) {
        for (offset, icon, tip) in [
            (57., icons::Icon::Redo, Text::Redo),
            (
                23.,
                if self.review.open {
                    icons::Icon::Collapse
                } else {
                    icons::Icon::Expand
                },
                if self.review.open {
                    Text::Collapse
                } else {
                    Text::Expand
                },
            ),
        ] {
            let rect = egui::Rect::from_center_size(
                egui::pos2(value.left() - offset, value.center().y),
                Vec2::splat(32.),
            );
            let redo = matches!(tip, Text::Redo);
            let active = !redo
                || !self.review.modes[self.calculator.mode as usize]
                    .redo
                    .is_empty();
            let color = if active {
                self.theme.accent()
            } else {
                ui.visuals().weak_text_color().gamma_multiply(0.45)
            };
            let response = ui.put(
                rect,
                buttons::PressButton::new("", rect.size(), self.theme.surface(), color)
                    .font(bold_font(20.)),
            );
            icons::paint(
                ui,
                buttons::face_center(ui, &response),
                if redo { 22. } else { 18. },
                icon,
                color,
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, active, self.language.text(tip))
            });
            if response.on_hover_text(self.language.text(tip)).clicked() && active {
                if redo {
                    self.redo();
                } else {
                    self.review.open = !self.review.open;
                    self.touch.cancel();
                }
            }
        }
    }
    pub(super) fn review_panel(
        &mut self,
        ui: &mut egui::Ui,
        mut rect: egui::Rect,
        metrics: &Layout,
    ) {
        let count = self
            .calculator
            .state()
            .steps
            .iter()
            .filter(|s| matches!(s, Step::Value { .. }))
            .count();
        let checked = self.review.modes[self.calculator.mode as usize]
            .checked
            .len();
        let mut header = child_ui(
            ui,
            egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), 64.)),
            "review",
        );
        header.horizontal(|ui| {
            if ui
                .add_sized(
                    [74., 32.],
                    egui::Button::new(self.language.text(Text::Collapse)),
                )
                .clicked()
            {
                self.review.open = false;
            }
            ui.strong(format!(
                "{checked}/{count} {}",
                self.language.text(Text::Checked)
            ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add_sized([56., 32.], egui::Button::new("CSV")).clicked() {
                    let result = export(&self.csv());
                    let msg = match result {
                        Ok(path) => format!("{} {path}", self.language.text(Text::Exported)),
                        Err(_) => self.language.text(Text::Failed).into(),
                    };
                    self.message(ui.ctx(), msg);
                }
            });
        });
        header.weak(self.language.text(Text::ReviewHint));
        rect.min.y += 62.;
        if self.review.open {
            self.history_panel(ui, rect, metrics);
        }
    }
    pub(super) fn message(&mut self, ctx: &egui::Context, msg: String) {
        self.review.message = Some((msg, ctx.input(|i| i.time) + 3.));
        ctx.request_repaint_after(Duration::from_secs(3));
    }
    pub(super) fn review_overlay(&mut self, ctx: &egui::Context) {
        if let Some((text, until)) = &self.review.message
            && ctx.input(|i| i.time) < *until
        {
            egui::Area::new("notice".into())
                .anchor(egui::Align2::CENTER_TOP, [0., 12.])
                .order(egui::Order::Tooltip)
                .show(ctx, |ui| {
                    egui::Frame::popup(ui.style()).show(ui, |ui| {
                        ui.set_max_width(ctx.content_rect().width() - 40.);
                        ui.label(text);
                    });
                });
        }
        let Some(mut edit) = self.review.edit.take() else {
            return;
        };
        let mut save = false;
        let mut remove = false;
        let mut cancel = false;
        egui::Modal::new("edit".into()).show(ctx, |ui| {
            ui.set_width(255.);
            ui.heading(format!(
                "{} · {}",
                self.language.text(Text::Edit),
                edit.number
            ));
            ui.add_sized(
                [250., 38.],
                egui::TextEdit::singleline(&mut edit.raw).font(egui::TextStyle::Heading),
            );
            if edit.invalid {
                ui.colored_label(
                    ui.visuals().error_fg_color,
                    self.language.text(Text::Invalid),
                );
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().interact_size.y = 34.;
                remove = ui.button(self.language.text(Text::Remove)).clicked();
                cancel = ui.button(self.language.text(Text::Cancel)).clicked();
                save = ui.button(self.language.text(Text::Save)).clicked()
                    || ctx.input(|i| i.key_pressed(egui::Key::Enter));
            });
        });
        if cancel {
            return;
        }
        if save || remove {
            let t = &mut self.review.modes[self.calculator.mode as usize];
            let old = (self.calculator.state().clone(), t.checked.clone());
            if self
                .calculator
                .revise(edit.index, (!remove).then_some(&edit.raw))
            {
                let removed = old.0.steps.len() - self.calculator.state().steps.len();
                t.record(old);
                t.checked.remove(&edit.index);
                if remove {
                    t.checked = t
                        .checked
                        .iter()
                        .map(|&i| if i > edit.index { i - removed } else { i })
                        .collect();
                }
                self.dirty = true;
                return;
            }
            edit.invalid = true;
        }
        self.review.edit = Some(edit);
    }
    fn csv(&self) -> String {
        use std::fmt::Write;
        let mut csv = String::from("step;type;operator;value;unit;checked;duration\r\n");
        let checks = &self.review.modes[self.calculator.mode as usize].checked;
        for (i, step) in self.calculator.state().steps.iter().enumerate() {
            let (kind, op, value, scalar) = match *step {
                Step::Value { op, value, scalar } => ("value", op, value.to_string(), scalar),
                Step::Open(op) => ("open", op, String::new(), false),
                Step::Close => ("close", None, String::new(), false),
                Step::Sum(v) => ("subtotal", None, v.to_string(), false),
            };
            let unit = if value.is_empty() {
                ""
            } else if self.calculator.mode == Mode::Time && !scalar {
                "seconds"
            } else {
                "number"
            };
            let operator = match op {
                Some('+') => "add",
                Some('-') => "subtract",
                Some('*') => "multiply",
                Some('/') => "divide",
                _ => "",
            };
            let duration = if unit == "seconds" {
                match step {
                    Step::Value { value, .. } | Step::Sum(value) => {
                        calculator_core::format_time(*value).replace(' ', "")
                    }
                    _ => String::new(),
                }
            } else {
                String::new()
            };
            write!(
                csv,
                "{};{kind};{operator};{value};{unit};{};{duration}\r\n",
                i + 1,
                checks.contains(&i)
            )
            .unwrap();
        }
        csv
    }
}
#[cfg(target_arch = "wasm32")]
fn export(csv: &str) -> Result<String, ()> {
    #[wasm_bindgen::prelude::wasm_bindgen(module = "/src/export.js")]
    extern "C" {
        #[wasm_bindgen::prelude::wasm_bindgen(catch)]
        fn download(csv: &str) -> Result<(), wasm_bindgen::JsValue>;
    }
    download(csv).map_err(|_| ())?;
    Ok(String::new())
}
#[cfg(not(target_arch = "wasm32"))]
fn export(csv: &str) -> std::io::Result<String> {
    use std::io::Write;
    let home = std::env::home_dir().ok_or(std::io::ErrorKind::NotFound)?;
    let downloads = home.join("Downloads");
    let dir = if downloads.is_dir() { downloads } else { home };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let path = dir.join(format!("calculator-{stamp}.csv"));
    std::fs::File::create_new(&path)?.write_all(csv.as_bytes())?;
    Ok(path.display().to_string())
}
