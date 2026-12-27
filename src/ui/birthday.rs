//! Asks for a date of birth.

use chrono::{Datelike, Local, NaiveDate};
use eframe::egui::{Align2, ComboBox, Key, Margin, Role, RichText, TextEdit, Ui, WidgetInfo, vec2};

use super::theme::{ERROR, light, regular};
use super::widgets::{note, primary_button, quiet_button};

const MONTHS: [&str; 12] = [
    "January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November",
    "December",
];

/// Change the message in `parse` along with this.
const EARLIEST_YEAR: i32 = 1950;

/// The date being typed in.
#[derive(Default)]
pub struct Form {
    year: String,
    month: Option<usize>,
    day: String,
    error: Option<&'static str>,
}

impl Form {
    pub fn from_date(date: NaiveDate) -> Self {
        Self {
            year: date.year().to_string(),
            month: Some(date.month0() as usize),
            day: date.day().to_string(),
            error: None,
        }
    }

    fn parse(&self, today: NaiveDate) -> Result<NaiveDate, &'static str> {
        let month = self.month.ok_or("Pick a month.")?;
        let year = self.year.trim().parse().map_err(|_| "Enter the year as a number, like 1999.")?;
        let day = self.day.trim().parse().map_err(|_| "Enter the day as a number.")?;
        let date = NaiveDate::from_ymd_opt(year, month as u32 + 1, day).ok_or("That date doesn't exist.")?;
        if date > today {
            Err("That date is in the future.")
        } else if year < 100 {
            Err("Enter the full year, like 1999.")
        } else if year < EARLIEST_YEAR {
            Err("The earliest year is 1950.")
        } else {
            Ok(date)
        }
    }
}

pub enum Action {
    Save(NaiveDate),
    Cancel,
}

const FIELD_HEIGHT: f32 = 42.0;

pub fn show(ui: &mut Ui, form: &mut Form, can_cancel: bool) -> Option<Action> {
    let (day_w, month_w, year_w, gap) = (72.0, 170.0, 92.0, 10.0);
    let (mut submit, mut cancel) = (false, false);
    ui.add_space(ui.available_height() * 0.26);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("When were you born?").font(light(46.0)));
        note(ui, "Saved only on this computer, in Deadline.txt.");
    });
    ui.add_space(30.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        ui.add_space((ui.available_width() - day_w - month_w - year_w - 2.0 * gap) / 2.0);
        submit |= field(ui, &mut form.day, "Day", day_w, 2);
        month_picker(ui, &mut form.month, month_w);
        submit |= field(ui, &mut form.year, "Year", year_w, 4);
    });
    ui.add_space(26.0);
    ui.vertical_centered(|ui| {
        submit |= primary_button(ui, "Start the clock").clicked();
        if can_cancel {
            ui.add_space(8.0);
            cancel = quiet_button(ui, "Cancel").clicked();
        }
        if let Some(error) = form.error {
            ui.add_space(10.0);
            ui.colored_label(ERROR, error);
        }
    });

    if submit {
        match form.parse(Local::now().date_naive()) {
            Ok(date) => return Some(Action::Save(date)),
            Err(error) => form.error = Some(error),
        }
    }
    cancel.then_some(Action::Cancel)
}

/// True when Enter was pressed in it.
fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32, max: usize) -> bool {
    let edit = TextEdit::singleline(text)
        .hint_text(RichText::new(hint).font(regular(17.0)))
        .char_limit(max)
        .font(regular(17.0))
        .align(Align2::LEFT_CENTER)
        .margin(Margin::symmetric(12, 8));
    ui.add_sized([width, FIELD_HEIGHT], edit).lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

fn month_picker(ui: &mut Ui, month: &mut Option<usize>, width: f32) {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = FIELD_HEIGHT;
        ui.spacing_mut().button_padding = vec2(12.0, 8.0);
        let picker = ComboBox::from_id_salt("month")
            .width(width)
            .height(340.0)
            .selected_text(RichText::new(month.map_or("Month", |m| MONTHS[m])).font(regular(17.0)))
            .show_ui(ui, |ui| {
                ui.spacing_mut().interact_size.y = 24.0;
                ui.spacing_mut().button_padding = vec2(10.0, 3.0);
                for (i, name) in MONTHS.iter().enumerate() {
                    ui.selectable_value(month, Some(i), *name);
                }
            });
        picker.response.widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Month"));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_bad_dates() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 27).unwrap();
        let form = |y: &str, m: usize, d: &str| Form { year: y.into(), month: Some(m), day: d.into(), error: None };
        assert!(form("2001", 1, "28").parse(today).is_ok());
        assert!(form("2001", 1, "29").parse(today).is_err());
        assert!(form("2027", 0, "1").parse(today).is_err());
        assert!(form("1950", 0, "1").parse(today).is_ok());
        assert!(form("1949", 11, "31").parse(today).is_err());
        assert!(form("99", 0, "1").parse(today).is_err());
        assert!(form("abc", 0, "1").parse(today).is_err());
    }
}
