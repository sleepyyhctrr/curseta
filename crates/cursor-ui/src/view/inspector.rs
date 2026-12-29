//! On the right: the chosen pack or, inside of it, the chosen pointer.

use cursor_core::library::Installed;
use cursor_core::{Credit, Role};
use iced::widget::{
    Column, column, container, image, row, rule, scrollable, text, text_input, tooltip,
};
use iced::{Center, Fill, color};

use super::animation::{Fit, preview};
use super::focus::button;
use super::{INSPECTOR, Piece, action, font, hint, labelled, sign, title, txt};
use crate::{App, Message, Page};

fn quiet<'a>(app: &App, words: impl text::IntoFragment<'a>) -> text::Text<'a> {
    txt(app, words).size(12).color(app.look.quiet)
}
fn stage(app: &App, role: Role) -> Piece<'_> {
    let look = app.look;
    let picture: Piece = match app.shown.get(&role).filter(|p| p.snug(0).is_some()) {
        Some(picture) => preview(
            picture,
            role,
            app.role == Some(role) && app.animating() == Some(role),
            84.0,
            Fit::Snug,
        ),
        None => txt(app, app.lang.t("El del sistema", "From the system"))
            .size(12)
            .color(color!(0x14181A))
            .into(),
    };
    container(picture)
        .center_x(Fill)
        .center_y(150)
        .style(look.stage(12.0))
        .into()
}

pub fn panel(app: &App) -> Option<Piece<'_>> {
    let pack = app.chosen()?;
    let body = match app.role.filter(|_| app.page == Page::Pack && !app.trying) {
        Some(role) => one(app, pack, role),
        None => about(app, pack),
    };
    let body = column![
        container(
            // The bar runs along the margin, and not over what there is to see.
            scrollable(container(body).padding(iced::padding::right(18)))
                .id("inspector")
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new()
                        .width(5)
                        .scroller_width(5)
                        .margin(4)
                ))
                .height(Fill)
                .style(app.look.scroll())
        )
        .padding(iced::padding::all(18).right(0))
        .height(Fill),
        rule::horizontal(1).style(app.look.rule()),
        foot(app, pack)
    ];
    Some(
        container(body)
            .width(INSPECTOR)
            .height(Fill)
            .style(app.look.island(app.look.panel))
            .into(),
    )
}

/// What is known of a pack, and nothing about what is not.
fn about<'a>(app: &'a App, pack: &'a Installed) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let info = &pack.info;
    let mixture = !info.mixed.is_empty();
    let known: Vec<_> = (mixture && pack.made_here())
        .then_some(l.t("Mezcla tuya", "A mixture of yours"))
        .into_iter()
        .chain(info.author.as_deref())
        .chain(info.license.as_deref())
        .collect();
    let below = (!known.is_empty()).then(|| known.join(" · "));
    let head = column![title(app, &info.name, 16)]
        .push(below.map(|b| quiet(app, b)))
        .spacing(3);
    let mut body = column![head].spacing(14);
    if let Some((_, fields)) = app
        .details
        .as_ref()
        .filter(|(editing, _)| editing.folder == pack.folder)
    {
        return body.push(details(app, fields)).into();
    }
    body = body.push(stage(app, Role::Arrow));
    if pack.made_here() {
        body = body.push(
            action(app, '\u{E70F}', l.t("Editar datos", "Edit details"))
                .on_press(Message::EditDetails),
        );
    }
    if app.page == Page::Library {
        body = body.push(
            button(
                container(labelled(
                    app,
                    '\u{E7B3}',
                    l.t("Ver y probar", "See and try them"),
                ))
                .center_x(Fill),
            )
            .width(Fill)
            .padding(9)
            .style(look.plain())
            .on_press(Message::Go(Page::Pack)),
        );
    }

    let count = pack.files.len() as u64;
    let pointers = l.plural_n(
        count,
        ("{n} cursor", "{n} pointer"),
        ("{n} cursores", "{n} pointers"),
        "{n} pointers [few]",
        "{n} pointers",
    );
    let animated = app.shown.values().filter(|p| p.moves()).count() as u64;
    let mut words = if animated == 0 {
        l.t("{pointers}.", "{pointers}.")
            .replace("{pointers}", &pointers)
    } else {
        let moving = l.plural_n(
            animated,
            ("{n} animado", "{n} animated"),
            ("{n} animados", "{n} animated"),
            "{n} animated [few]",
            "{n} animated [many]",
        );
        l.t("{pointers}, {animated}.", "{pointers}, {animated}.")
            .replace("{pointers}", &pointers)
            .replace("{animated}", &moving)
    };
    let missing = Role::ALL.len().saturating_sub(pack.files.len()) as u64;
    if missing > 0 {
        words.push(' ');
        words.push_str(&l.plural_n(
            missing,
            (
                "El otro {n} será el del sistema.",
                "The other {n} will be the system one.",
            ),
            (
                "Los otros {n} serán los del sistema.",
                "The other {n} will be the system ones.",
            ),
            "The other {n} will be the system ones. [few]",
            "The other {n} will be the system ones.",
        ));
    }
    body = body.push(quiet(app, words));

    if mixture {
        // Every author keeps the credit, once each.
        let mut sources: Vec<_> = info.mixed.values().collect();
        sources.sort_by(|a, b| a.pack.cmp(&b.pack));
        sources.dedup();
        let mut list = column![quiet(app, l.t("Con cursores de", "With pointers from"))].spacing(8);
        for credit in sources {
            list = list.push(
                column![
                    txt(app, &credit.pack).size(13),
                    txt(app, credited(app, credit)).size(12).color(look.muted)
                ]
                .spacing(1),
            );
        }
        body = body.push(list);
    }
    let link = |words: &'static str, page: String| {
        button(txt(app, words).size(12))
            .padding(0)
            .style(look.link())
            .on_press(Message::Open(page))
    };
    if let Some(page) = info.source.as_ref().filter(|s| s.starts_with("https://")) {
        body = body.push(link(
            l.t("Página del autor", "Page of the author"),
            page.clone(),
        ));
    }
    if !pack.made_here()
        && !mixture
        && info.license.is_none()
        && let Some(known) = app.resembles(&info.name)
    {
        let licence = known
            .license
            .as_deref()
            .unwrap_or_else(|| l.t("licencia sin comprobar", "licence not checked"));
        let words = l
            .t(
                "Por el nombre, parece {pack} ({author}, {licence}).",
                "By its name, it seems to be {pack} ({author}, {licence}).",
            )
            .replace("{pack}", &known.name)
            .replace("{author}", &known.author)
            .replace("{licence}", licence);
        body = body.push(
            column![
                quiet(app, words),
                link(
                    l.t("Comprobar en su página", "Check it on its page"),
                    known.page.clone()
                ),
            ]
            .spacing(4),
        );
    }
    body.into()
}

fn details<'a>(app: &App, fields: &[String; 3]) -> Piece<'a> {
    let l = app.lang;
    let valid = !fields[0].trim().is_empty();
    let input = |i: usize, label: &'static str| {
        let field = text_input(label, &fields[i])
            .font(font(app))
            .padding(8)
            .size(13)
            .style(app.look.input())
            .on_input(move |value| Message::DetailsInput(i, value))
            .on_submit_maybe(valid.then_some(Message::SaveDetails));
        let field = if i == 0 {
            field.id(crate::PACK_NAME)
        } else {
            field
        };
        column![quiet(app, label), field].spacing(4)
    };
    column![
        input(0, l.t("Nombre", "Name")),
        input(1, l.t("Autor", "Author")),
        input(2, l.t("Licencia", "Licence")),
        row![
            action(app, '\u{E74E}', l.t("Guardar", "Save"))
                .on_press_maybe(valid.then_some(Message::SaveDetails)),
            action(app, '\u{E711}', l.t("Cancelar", "Cancel")).on_press(Message::CancelDetails),
        ]
        .spacing(8)
    ]
    .spacing(12)
    .into()
}

fn credited(app: &App, credit: &Credit) -> String {
    let known = |v: &Option<String>, or: &'static str| v.clone().unwrap_or_else(|| or.to_owned());
    format!(
        "{} · {}",
        known(
            &credit.author,
            app.lang.t("autor sin indicar", "author not given")
        ),
        known(
            &credit.license,
            app.lang.t("licencia sin indicar", "licence not given")
        )
    )
}

/// One pointer, and the same one in the other packs.
fn one<'a>(app: &'a App, pack: &'a Installed, role: Role) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let head = column![
        title(app, l.role(role), 16),
        txt(app, pack.info.credit(role).pack)
            .size(12)
            .color(look.quiet)
    ]
    .spacing(2);
    let mut body = column![head, stage(app, role)].spacing(14);
    if let Some(picture) = app.shown.get(&role) {
        let words = match picture.sizes().as_slice() {
            [only] => format!("{only} px"),
            [first, .., last] => l
                .t("De {min} a {max} px", "From {min} to {max} px")
                .replace("{min}", &first.to_string())
                .replace("{max}", &last.to_string()),
            [] => String::new(),
        };
        body = body.push(quiet(app, words));
    }
    if app.previewing().is_some() {
        return body
            .push(
                txt(
                    app,
                    l.t(
                        "Úsalo primero si quieres mezclarlo con otros packs.",
                        "Use it first if you want to mix it with other packs.",
                    ),
                )
                .size(12)
                .color(look.muted),
            )
            .into();
    }
    let others: Vec<Piece> = app
        .packs
        .iter()
        .enumerate()
        .filter(|(_, p)| p.folder != pack.folder && p.info.mixed.is_empty())
        .filter_map(|(i, other)| {
            let handle = app.alike.get(&(i, role))?.clone();
            let small = container(image(handle).width(26).height(26))
                .center(38)
                .style(look.stage(8.0));
            Some(
                button(
                    row![small, txt(app, &other.info.name).size(13)]
                        .spacing(10)
                        .align_y(Center),
                )
                .padding(5)
                .width(Fill)
                .style(look.choice(false))
                .on_press(Message::Swap(i))
                .into(),
            )
        })
        .collect();
    let words = if others.is_empty() {
        l.t(
            "Cuando tengas otro pack con este cursor, podrás ponerlo aquí.",
            "When you have another pack with this pointer, you will be able to put it here.",
        )
    } else {
        l.t(
            "Cambiarlo por el de otro pack. El original no se toca.",
            "Take the one of another pack. The original stays as it is.",
        )
    };
    body.push(txt(app, words).size(12).color(look.muted))
        .push(Column::with_children(others).spacing(2))
        .into()
}

/// The button that wears the pack. For the one in use, the way back takes its place.
fn foot<'a>(app: &'a App, pack: &'a Installed) -> Piece<'a> {
    let (l, look) = (app.lang, app.look);
    let wide = |code: char, words: &'static str| {
        button(
            container(
                row![sign(code, 15), title(app, words, 13)]
                    .spacing(9)
                    .align_y(Center),
            )
            .center_x(Fill),
        )
        .width(Fill)
        .padding(11)
    };
    let mut foot = Column::new().spacing(10);
    let previewing = app.previewing();
    let is_worn = match previewing {
        Some(preview) => app.is_included_worn(&preview.included),
        None => Some(&pack.folder) == app.worn.as_ref(),
    };
    if is_worn {
        let status = row![
            sign('\u{E73E}', 13),
            txt(app, l.t("Lo llevas puesto", "You are wearing it")).size(13)
        ]
        .spacing(8)
        .align_y(Center);
        foot = foot
            .push(container(status).style(move |_| container::Style {
                text_color: Some(look.accent),
                ..container::Style::default()
            }))
            .push(app.last().map(|change| {
                wide(
                    '\u{E7A7}',
                    l.t("Volver a los de antes", "Go back to the previous ones"),
                )
                .style(look.plain())
                .on_press(Message::Undo(change.id))
            }));
    } else {
        let putting = previewing.is_some_and(|p| app.putting() == Some(&p.included));
        let words = if putting {
            l.t("Poniendo…", "Applying…")
        } else {
            l.t("Usar este pack", "Use this pack")
        };
        let wear = wide('\u{E73E}', words)
            .style(look.main())
            .on_press_maybe(app.can_wear_now().then_some(Message::Wear));
        if previewing.is_some() {
            foot = foot.push(wear);
        } else {
            let remove = button(sign('\u{E74D}', 15))
                .padding(12)
                .style(look.plain())
                .on_press(Message::Remove);
            let words = l.t("Quitar de la biblioteca", "Take out of the library");
            let remove = hint(app, remove, words, tooltip::Position::Top);
            foot = foot.push(row![wear, remove].spacing(8));
        }
    }
    if let Some((reason, help)) = app.reach.refusal(l) {
        foot = foot.push(quiet(app, reason)).push(quiet(app, help));
    } else if is_worn {
        foot = foot.push(app.reach.delay(l).map(|words| quiet(app, words)));
    }
    container(foot).padding(18).into()
}
