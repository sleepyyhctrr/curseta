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

    /// What happened, for somebody who does not know what a RIFF is.
    pub fn error(self, error: &Error) -> String {
        match error {
            Error::Conflict => self.t(
                "Otro programa ha cambiado los cursores desde entonces. No se ha tocado nada.",
                "Another program changed the pointers since then. Nothing was touched."),
            Error::Pack(_) => self.t(
                "No he encontrado cursores ahí. Prueba con el .zip o .tar que se descarga, o con su carpeta.",
                "There are no pointers in there. Try the .zip or .tar that you downloaded, or its folder."),
            Error::TooLarge(_) => self.t("Es demasiado grande para ser un pack de cursores.", "It is too large to be a pointer pack."),
            Error::System(_) => self.t(
                "Windows no ha aceptado el cambio. Todo sigue como estaba.",
                "Windows did not accept the change. Everything is as it was."),
            Error::Broken { .. } => self.t(
                "El cambio falló a medias. Elige un esquema en Configuración → Mouse para dejarlo bien.",
                "The change failed halfway. Choose a scheme in Settings → Mouse to put it right."),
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
