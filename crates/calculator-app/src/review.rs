use super::*;
use buttons::PressButton;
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
    pub(super) fn decimal_hours(&self, seconds: f64) -> String {
        if !seconds.is_finite() {
            return "—".into();
        }
        let digits = usize::from(self.hour_decimals.min(6));
        let hours = seconds / 3600.;
        let mut text = format!("{hours:.digits$}");
        if text.starts_with('-') && text.bytes().all(|b| matches!(b, b'-' | b'.' | b'0')) {
            text.remove(0);
        }
        self.localized(format!("{text} h"))
    }
    pub(super) fn duration_text(&self) -> Option<String> {
        if self.review.format == 0 {
            return None;
        }
        let value = self.calculator.duration()?;
        match self.review.format {
            1 => Some(self.decimal_hours(value)),
            2 => Some(format!("{} min", self.minutes(value))),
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
    // Validate the entire clipboard value before recording a single undo step.
    pub(super) fn paste_value(&mut self, text: &str) -> bool {
        let Some(entry) = clipboard_entry(text, self.calculator.mode) else {
            return false;
        };
        let mut next = self.calculator.clone();
        next.apply(Action::ClearEntry);
        for c in entry.chars() {
            let action = match c {
                '-' => Action::Sign,
                ':' | '.' => Action::Separator,
                digit => Action::Digit(digit),
            };
            if !next.apply(action) {
                return false;
            }
        }
        let t = &mut self.review.modes[self.calculator.mode as usize];
        t.record((self.calculator.state().clone(), t.checked.clone()));
        t.checked.retain(|&i| i < next.state().steps.len());
        self.calculator = next;
        self.dirty = true;
        true
    }
    pub(super) fn redo(&mut self) {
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
    pub(super) fn history_button(&mut self, ui: &mut egui::Ui, rect: egui::Rect, tip: Text) {
        let redo = matches!(tip, Text::Redo);
        let icon = if redo {
            icons::Icon::Redo
        } else {
            icons::Icon::Expand
        };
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
            egui::WidgetInfo::labeled(egui::Role::Button, active, self.language.text(tip))
        });
        if response.on_hover_text(self.language.text(tip)).clicked() && active {
            if redo {
                self.redo();
            } else {
                self.review.open = true;
                self.touch.cancel();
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

        let bar = egui::Rect::from_min_size(rect.min, Vec2::new(rect.width(), 48.));
        ui.painter().rect_filled(bar, 16., self.theme.panel());
        let inset = bar.shrink(5.);
        let back = egui::Rect::from_min_size(inset.min, Vec2::new(92., inset.height()));
        let csv = egui::Rect::from_min_max(egui::pos2(inset.right() - 74., inset.top()), inset.max);
        if ui
            .put(
                back,
                PressButton::new(
                    self.language.text(Text::Collapse),
                    back.size(),
                    self.theme.surface(),
                    ui.visuals().text_color(),
                )
                .icon(icons::Icon::Back),
            )
            .clicked()
        {
            self.review.open = false;
        }
        let progress = egui::Rect::from_min_max(
            back.right_top() + Vec2::new(4., 0.),
            csv.left_bottom() - Vec2::new(4., 0.),
        );
        paint_text(
            ui,
            progress,
            &format!("{checked}/{count} {}", self.language.text(Text::Checked)),
            15.,
            self.theme.accent(),
            true,
            egui::Align::Center,
        );
        if ui
            .put(
                csv,
                PressButton::new(
                    "CSV",
                    csv.size(),
                    self.theme.surface(),
                    ui.visuals().text_color(),
                )
                .icon(icons::Icon::Download),
            )
            .clicked()
        {
            let msg = match export(&self.csv()) {
                Ok(path) => format!("{} {path}", self.language.text(Text::Exported)),
                Err(_) => self.language.text(Text::Failed).into(),
            };
            self.message(ui.ctx(), msg);
        }
        let hint = egui::Rect::from_min_size(bar.left_bottom(), Vec2::new(bar.width(), 28.));
        paint_text(
            ui,
            hint,
            self.language.text(Text::ReviewHint),
            13.,
            ui.visuals().weak_text_color(),
            false,
            egui::Align::Center,
        );
        rect.min.y = hint.bottom();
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
            egui::Area::new(egui::Id::unique("notice"))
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

        let width = (ctx.content_rect().width() - 56.).clamp(240., 350.);
        let theme = self.theme;
        let (danger, danger_fill) = theme.danger_colors();
        let (confirm, success) = theme.confirm_colors();
        egui::Modal::new(egui::Id::unique("edit"))
            .frame(
                egui::Frame::new()
                    .fill(theme.panel())
                    .inner_margin(18.)
                    .corner_radius(20.),
            )
            .show(ctx, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = Vec2::splat(10.);
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {}",
                        self.language.text(Text::Edit),
                        edit.number
                    ))
                    .font(bold_font(21.)),
                );
                let input = egui::Frame::new()
                    .fill(theme.surface())
                    .corner_radius(12.)
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::singleline(&mut edit.raw)
                                .frame(egui::Frame::NONE)
                                .desired_width(width - 24.)
                                .font(bold_font(25.))
                                .text_color(theme.accent())
                                .align(egui::Align2::RIGHT_CENTER),
                        )
                    });
                if input.inner.changed() {
                    edit.invalid = false;
                }
                if input.inner.has_focus() || edit.invalid {
                    ui.painter().rect_stroke(
                        input.response.rect,
                        12.,
                        egui::Stroke::new(
                            1.5_f32,
                            if edit.invalid { danger } else { theme.accent() },
                        ),
                        egui::StrokeKind::Inside,
                    );
                }
                if edit.invalid {
                    ui.colored_label(danger, self.language.text(Text::Invalid));
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.;
                    let available = width - 12.;
                    let font = bold_font(if width < 300. { 13. } else { 14. });
                    let action = |ui: &mut egui::Ui, label, share, fill, color| {
                        ui.add(
                            PressButton::new(
                                self.language.text(label),
                                Vec2::new(available * share, 42.),
                                fill,
                                color,
                            )
                            .font(font.clone()),
                        )
                        .clicked()
                    };
                    remove = action(ui, Text::Remove, 0.28, danger_fill, danger);
                    cancel = action(
                        ui,
                        Text::Cancel,
                        0.34,
                        theme.surface(),
                        ui.visuals().text_color(),
                    );
                    save = action(ui, Text::Save, 0.38, success, confirm)
                        || (input.inner.lost_focus()
                            && ctx.input(|i| i.key_pressed(egui::Key::Enter)));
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
            let value = self.localized(value);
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

fn clipboard_entry(text: &str, mode: Mode) -> Option<String> {
    let text = text.trim();
    if text.len() > calculator_core::ENTRY_LIMIT * 2 {
        return None;
    }
    let (value, unit) = if let Some(hours) = text.strip_suffix(" h") {
        (hours, Some(3600.0))
    } else if let Some(minutes) = text.strip_suffix(" min") {
        (minutes, Some(60.0))
    } else {
        (text, None)
    };
    let value = value.replace('−', "-").replace(',', ".");
    let unsigned = value.strip_prefix(['-', '+']).unwrap_or(&value);
    if !unsigned.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    for (i, part) in unsigned.split(['.', ':']).enumerate() {
        if i > 0 && part.is_empty() {
            return None;
        }
        let mut groups = part.split(' ');
        let first = groups.next()?;
        if part.contains(' ') && !(1..=3).contains(&first.len()) {
            return None;
        }
        if groups.any(|group| group.len() != 3) {
            return None;
        }
        if !part.bytes().all(|b| b.is_ascii_digit() || b == b' ') {
            return None;
        }
    }
    let entry = value.trim_start_matches('+').replace(' ', "");
    if entry.len() > calculator_core::ENTRY_LIMIT {
        return None;
    }
    if let Some(scale) = unit {
        let seconds = entry.parse::<f64>().ok()? * scale;
        if mode != Mode::Time || seconds.abs() >= 3.6e12 {
            return None;
        }
        return Some(
            calculator_core::format_time(seconds)
                .replace('−', "-")
                .replace(' ', ""),
        );
    }
    if mode == Mode::Number && entry.contains(':') || entry.contains('.') && entry.contains(':') {
        return None;
    }
    Some(entry)
}
