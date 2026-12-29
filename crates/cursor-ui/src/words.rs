use cursor_core::{Error, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Lang {
    Es,
    En,
}

impl Lang {
    pub fn t<'a>(self, es: &'a str, en: &'a str) -> &'a str {
        match self {
            Self::Es => es,
            Self::En => en,
        }
    }

    pub fn role(self, role: Role) -> &'static str {
        let (es, en) = match role {
            Role::Arrow => ("Flecha", "Arrow"),
            Role::Help => ("Ayuda", "Help"),
            Role::AppStarting => ("En segundo plano", "Working"),
            Role::Wait => ("Espera", "Busy"),
            Role::Crosshair => ("Precisión", "Precision"),
            Role::IBeam => ("Texto", "Text"),
            Role::NWPen => ("Lápiz", "Pen"),
            Role::No => ("No disponible", "Unavailable"),
            Role::SizeNS => ("Vertical", "Vertical"),
            Role::SizeWE => ("Horizontal", "Horizontal"),
            Role::SizeNWSE => ("Diagonal 1", "Diagonal 1"),
            Role::SizeNESW => ("Diagonal 2", "Diagonal 2"),
            Role::SizeAll => ("Mover", "Move"),
            Role::UpArrow => ("Alternativa", "Alternate"),
            Role::Hand => ("Enlace", "Link"),
            Role::Pin => ("Ubicación", "Location"),
            Role::Person => ("Persona", "Person"),
        };
        self.t(es, en)
    }

    pub fn roles<'a>(self, names: impl IntoIterator<Item = &'a String>) -> String {
        names
            .into_iter()
            .map(|name| {
                if name.is_empty() {
                    self.t("Esquema", "Scheme").to_owned()
                } else {
                    Role::from_name(name)
                        .map_or_else(|| name.clone(), |role| self.role(role).to_owned())
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// What happened, for somebody who does not know what a RIFF is.
    pub fn error(self, error: &Error) -> String {
        match error {
            Error::Conflict => self.t(
                "Otro programa ha cambiado los cursores desde entonces. No se ha tocado nada.",
                "Another program changed the pointers since then. Nothing was touched."),
            Error::RestoreConflict(roles) => return format!(
                "{} {}",
                self.t("Revisa estos cambios externos en Historial:", "Review these external changes in History:"),
                self.roles(roles),
            ),
            Error::PartlyRestored(roles) => return format!(
                "{} {}",
                self.t("Restauración parcial. Se conservaron los cambios en:", "Partial restoration. Changes were kept in:"),
                self.roles(roles),
            ),
            Error::HistoryBlocked(_) => self.t(
                "No se puede leer un registro del Historial y quizá quedó un cambio a medias. Míralo en Historial.",
                "A record of the History cannot be read, and a change may be unfinished. Look at it in History."),
            Error::MissingResource(path) => return format!(
                "{} {}", self.t("Falta este recurso de cursor:", "This cursor resource is missing:"), path.display(),
            ),
            Error::PackInUse => self.t("Este pack está en uso.", "This pack is in use."),
            Error::Pack(_) => self.t(
                "No he encontrado cursores ahí. Prueba con el .zip o .tar que se descarga, o con su carpeta.",
                "There are no pointers in there. Try the .zip or .tar that you downloaded, or its folder."),
            Error::TooLarge(_) => self.t("Es demasiado grande para ser un pack de cursores.", "It is too large to be a pointer pack."),
            Error::System(_) => self.t(
                "El sistema no ha podido completar el cambio. Revisa el Historial.",
                "The system could not complete the change. Check History."),
            Error::Broken { .. } => self.t(
                "El cambio se interrumpió. Revisa la restauración en Historial.",
                "The change was interrupted. Review the restoration in History."),
            Error::Io { path, .. } => return format!("{} {}", self.t("No se ha podido leer o guardar:", "It could not be read or saved:"), path.display()),
            other => return other.to_string(),
        }.to_owned()
    }
}

impl Lang {
    /// Spanish if the system speaks it, and English for the rest.
    pub fn of_the_system() -> Self {
        let spanish = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .find_map(|v| std::env::var(v).ok().filter(|l| !l.is_empty()))
            .map(|l| l.to_lowercase().starts_with("es"));
        #[cfg(windows)]
        let spanish = spanish.or_else(cursor_windows::speaks_spanish);
        if spanish.unwrap_or(false) {
            Self::Es
        } else {
            Self::En
        }
    }
}
