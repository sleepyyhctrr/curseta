//! What was changed, and the way back to before each change.

use std::time::{SystemTime, UNIX_EPOCH};

use cursor_core::Role;
use cursor_core::history::Phase;
use iced::widget::{Column, column, container, row};
use iced::{Center, Fill};

use super::{Piece, action, empty, heading, sheet, title, txt};
use crate::{App, Lang, Message};

pub fn page(app: &App) -> Piece<'_> {
    let (l, look) = (app.lang, app.look);
    if app.changes.is_empty() && app.quarantined.is_empty() && !app.blocked {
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
        let when = ago(l, now, change.time);
        let detail = match change.phase {
            Phase::Applied => None,
            Phase::Undone => Some(l.t("deshecho", "undone").to_owned()),
            Phase::PartlyRestored => Some(
                l.t(
                    "Restaurado en parte. Cambios conservados: {roles}",
                    "Partly restored. Changes kept: {roles}",
                )
                .replace("{roles}", &l.roles(&change.conflicts)),
            ),
            Phase::Pending | Phase::Restoring if change.conflicts.is_empty() => {
                Some(l.t("interrumpido", "interrupted").to_owned())
            }
            _ => Some(
                l.t("Conflicto en {roles}", "Conflict in {roles}")
                    .replace("{roles}", &l.roles(&change.conflicts)),
            ),
        };
        let when = detail.map_or(when.clone(), |detail| format!("{when} · {detail}"));
        let (label, message) = match change.phase {
            Phase::Applied => (
                l.t("Volver a antes de esto", "Go back to before this"),
                Message::GoBefore(change.id),
            ),
            _ if !change.conflicts.is_empty() => (
                l.t("Conservar cambios externos", "Keep external changes"),
                Message::KeepConflicts(change.id, change.conflicts.clone()),
            ),
            _ => (
                l.t("Reanudar restauración", "Resume restoration"),
                Message::Undo(change.id),
            ),
        };
        let back = (change.phase == Phase::Applied || change.phase.unfinished())
            .then(|| action(app, '\u{E7A7}', label).on_press(message));
        let name = title(app, &change.title, 14).color(if change.phase != Phase::Undone {
            look.text
        } else {
            look.muted
        });
        let words = column![name, txt(app, when).size(12).color(look.quiet)]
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
        Column::with_children(list)
            .spacing(8)
            .push(app.blocked.then(|| {
                action(
                    app,
                    '\u{E72A}',
                    l.t("Seguir sin ese registro", "Go on without that record"),
                )
                .on_press(Message::LeaveBlocked)
            }))
            .extend(app.quarantined.iter().map(|path| {
                txt(
                    app,
                    l.t("Registro apartado: {file}", "Record set aside: {file}")
                        .replace(
                            "{file}",
                            &path.file_name().unwrap_or_default().to_string_lossy(),
                        ),
                )
                .size(12)
                .color(look.quiet)
                .into()
            })),
    )
}

/// How long ago, as it would be said. Only what is old needs a date.
fn ago(l: Lang, now: u64, then: u64) -> String {
    let past = now.saturating_sub(then);
    match past {
        0..60 => l.t("ahora mismo", "just now").to_owned(),
        60..3600 => l.plural_n(
            past / 60,
            ("hace {n} minuto", "{n} minute ago"),
            ("hace {n} minutos", "{n} minutes ago"),
            "{n} minutes ago [few]",
            "{n} minutes ago",
        ),
        3600..86_400 => l.plural_n(
            past / 3600,
            ("hace {n} hora", "{n} hour ago"),
            ("hace {n} horas", "{n} hours ago"),
            "{n} hours ago [few]",
            "{n} hours ago",
        ),
        86_400..2_592_000 => l.plural_n(
            past / 86_400,
            ("hace {n} día", "{n} day ago"),
            ("hace {n} días", "{n} days ago"),
            "{n} days ago [few]",
            "{n} days ago",
        ),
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
    let day = (doy - (153 * mp + 2) / 5 + 1).to_string();
    let month = months.split(' ').nth(mp as usize).unwrap_or_default();
    let year = (yoe + era * 400 + i64::from(mp >= 10)).to_string();
    l.t("{day} {month} {year}", "{day} {month} {year}")
        .replace("{day}", &day)
        .replace("{month}", month)
        .replace("{year}", &year)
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
        assert_eq!(ago(Lang::Ru, now, now - 60), "1 минуту назад");
        assert_eq!(ago(Lang::Ru, now, now - 120), "2 минуты назад");
        assert_eq!(ago(Lang::Ru, now, now - 300), "5 минут назад");
        assert_eq!(ago(Lang::Ru, now, now - 660), "11 минут назад");
        assert_eq!(ago(Lang::Ru, now, now - 1260), "21 минуту назад");
        assert_eq!(ago(Lang::Pl, now, now - 60), "1 minutę temu");
        assert_eq!(ago(Lang::Pl, now, now - 180), "3 minuty temu");
        assert_eq!(ago(Lang::Pl, now, now - 300), "5 minut temu");
        assert_eq!(ago(Lang::Pl, now, now - 1260), "21 minut temu");
        assert_eq!(ago(Lang::Tr, now, now - 120), "2 dakika önce");
        assert_eq!(ago(Lang::Ja, now, now - 120), "2 分前");
        assert_eq!(ago(Lang::Ko, now, now - 120), "2분 전");
        assert_eq!(ago(Lang::ZhHans, now, now - 120), "2 分钟前");
        assert_eq!(ago(Lang::ZhHant, now, now - 120), "2 分鐘前");
        assert_eq!(ago(Lang::Ja, now, 1_735_689_600), "2025年1月1日");
        assert_eq!(ago(Lang::Ko, now, 1_735_689_600), "2025년 1월 1일");
        assert_eq!(ago(Lang::ZhHans, now, 1_735_689_600), "2025年1月1日");
        assert_eq!(ago(Lang::ZhHant, now, 1_735_689_600), "2025年1月1日");
    }
}
