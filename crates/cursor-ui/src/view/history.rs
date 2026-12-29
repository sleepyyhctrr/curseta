//! What was changed, and the way back to before each change.

use std::time::{SystemTime, UNIX_EPOCH};

use cursor_core::Role;
use cursor_core::history::Phase;
use iced::widget::{Column, column, container, row, text};
use iced::{Center, Fill};

use super::{Piece, action, empty, heading, sheet, title};
use crate::{App, Lang, Message};

pub fn page(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    if app.changes.is_empty() {
        return empty(
            app,
            &[Role::Wait],
            l.t("Aquí no ha pasado nada", "Nothing happened here yet"),
            l.t(
                "Cuando uses un pack, desde aquí podrás volver a lo que tenías, exacto.",
                "When you use a pack, you can come back from here to exactly what you had.",
            ),
            None,
        );
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let list = app.changes.iter().map(|change| {
        let done = change.phase == Phase::Applied;
        let when = ago(l, now, change.time);
        let when = if done {
            when
        } else {
            format!("{when} · {}", l.t("deshecho", "undone"))
        };
        let back = done.then(|| {
            action(
                app,
                '\u{E7A7}',
                l.t("Volver a antes de esto", "Go back to before this"),
            )
            .on_press(Message::GoBefore(change.id))
        });
        let name = title(&change.title, 14).color(if done { look.text } else { look.muted });
        let words = column![name, text(when).size(12).color(look.quiet)]
            .spacing(2)
            .width(Fill);
        container(row![words].push(back).spacing(12).align_y(Center))
            .padding([10, 14])
            .width(Fill)
            .style(look.card())
            .into()
    });
    sheet(
        app,
        column![heading(app, l.t("Historial", "History"), None, None)],
        Column::with_children(list).spacing(8),
    )
}

/// How long ago, as it would be said. Only what is old needs a date.
fn ago(l: Lang, now: u64, then: u64) -> String {
    let past = now.saturating_sub(then);
    let some = |n: u64, es: [&str; 2], en: [&str; 2]| {
        let which = usize::from(n != 1);
        match l {
            Lang::Es => format!("hace {n} {}", es[which]),
            Lang::En => format!("{n} {} ago", en[which]),
        }
    };
    match past {
        0..60 => l.t("ahora mismo", "just now").to_owned(),
        60..3600 => some(past / 60, ["minuto", "minutos"], ["minute", "minutes"]),
        3600..86_400 => some(past / 3600, ["hora", "horas"], ["hour", "hours"]),
        86_400..2_592_000 => some(past / 86_400, ["día", "días"], ["day", "days"]),
        _ => day(l, then),
    }
}

/// The date, without a library for only this.
fn day(l: Lang, seconds: u64) -> String {
    let z = (seconds / 86_400) as i64 + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    // They begin in March, so that the odd day of February is the last one.
    let months = l.t(
        "mar abr may jun jul ago sep oct nov dic ene feb",
        "Mar Apr May Jun Jul Aug Sep Oct Nov Dec Jan Feb",
    );
    format!(
        "{} {} {}",
        doy - (153 * mp + 2) / 5 + 1,
        months.split(' ').nth(mp as usize).unwrap_or_default(),
        yoe + era * 400 + i64::from(mp >= 10),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_is_told_as_people_do() {
        let now = 1_800_000_000;
        assert_eq!(ago(Lang::Es, now, now + 5), "ahora mismo");
        assert_eq!(ago(Lang::Es, now, now - 60), "hace 1 minuto");
        assert_eq!(ago(Lang::En, now, now - 7300), "2 hours ago");
        assert_eq!(ago(Lang::Es, now, now - 86_400 * 3), "hace 3 días");
        assert_eq!(ago(Lang::Es, now, 951_782_400), "29 feb 2000");
        assert_eq!(ago(Lang::En, now, 1_735_689_600), "1 Jan 2025");
    }
}
