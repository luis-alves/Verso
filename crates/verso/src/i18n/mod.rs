//! Interface localization layer.
//!
//! Verso's screens keep their English source strings so upstream tests and
//! future rebases stay conflict-free. When `UiLanguage` is not English,
//! `TextRenderer` translates strings right before shaping/measuring so every
//! widget, screen, button, toast and settings page renders and lays out in the
//! chosen language.

mod pt;

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

/// Language of the user interface (`"ui_language"` in `settings.json`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UiLanguage {
    #[default]
    En,
    Pt,
}

impl UiLanguage {
    pub const ALL: [Self; 2] = [Self::En, Self::Pt];

    pub fn label(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::Pt => "Português",
        }
    }
}

/// Translates `text` into `lang`, returning `text` unchanged for English or
/// when no UI translation matches (such as book titles or author names).
pub fn translate(lang: UiLanguage, text: &str) -> Cow<'_, str> {
    match lang {
        UiLanguage::En => Cow::Borrowed(text),
        UiLanguage::Pt => pt::translate(text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_passes_through_unchanged() {
        assert_eq!(translate(UiLanguage::En, "Settings"), "Settings");
        assert_eq!(translate(UiLanguage::En, "3 books"), "3 books");
    }

    #[test]
    fn portuguese_translates_static_and_dynamic_ui_strings() {
        assert_eq!(translate(UiLanguage::Pt, "Settings"), "Definições");
        assert_eq!(translate(UiLanguage::Pt, "Dark mode"), "Modo escuro");
        assert_eq!(translate(UiLanguage::Pt, "Page 4 of 12"), "Página 4 de 12");
        assert_eq!(translate(UiLanguage::Pt, "3 books"), "3 livros");
        assert_eq!(translate(UiLanguage::Pt, "1 book"), "1 livro");
        assert_eq!(translate(UiLanguage::Pt, "2 pages left"), "Faltam 2 páginas");
        assert_eq!(translate(UiLanguage::Pt, "1 page left"), "Falta 1 página");
        assert_eq!(translate(UiLanguage::Pt, "12 min left in chapter"), "12 min restantes no capítulo");
        assert_eq!(translate(UiLanguage::Pt, "85% · Charging"), "85% · A carregar");
        assert_eq!(translate(UiLanguage::Pt, "Downloading 42%"), "A transferir 42%");
        assert_eq!(translate(UiLanguage::Pt, "2 of 5"), "2 de 5");
        assert_eq!(translate(UiLanguage::Pt, "Display › Interface"), "Ecrã › Interface");
        assert_eq!(translate(UiLanguage::Pt, "Auto-rotate in portrait"), "Rotação automática na vertical");
        assert_eq!(
            translate(UiLanguage::Pt, "It’s inside Books, which is chosen"),
            "Está dentro de Books, que está selecionada"
        );
        // v0.3.0 progress sync, page numbers, covers & margins
        assert_eq!(translate(UiLanguage::Pt, "Progress sync"), "Sincronização");
        assert_eq!(translate(UiLanguage::Pt, "Book margins"), "Margens do livro");
        assert_eq!(translate(UiLanguage::Pt, "Synced 5 min ago."), "Sincronizado há 5 min.");
        assert_eq!(
            translate(UiLanguage::Pt, "Couldn't reach the server. Tried yesterday."),
            "Não foi possível contactar o servidor. Tentativa: ontem."
        );
        assert_eq!(
            translate(UiLanguage::Pt, "Another device: p. 214 · Go there"),
            "Outro dispositivo: p. 214 · Ir para lá"
        );
        assert_eq!(translate(UiLanguage::Pt, "Chapter 1 · p. 8 (book 12)"), "Chapter 1 · p. 8 (livro 12)");
        assert_eq!(translate(UiLanguage::Pt, "Today: 10m / 1h · 50m left"), "Hoje: 10m / 1h · faltam 50m");
        // OTA update UI strings
        assert_eq!(translate(UiLanguage::Pt, "Up to date. Checked 2 hours ago."), "Atualizado. Verificado há 2 horas.");
        assert_eq!(
            translate(UiLanguage::Pt, "6.1 MB download · released 7 December 2026"),
            "transferência de 6.1 MB · lançado em 7 dezembro 2026"
        );
        assert_eq!(translate(UiLanguage::Pt, "Downloading… 2.1 of 6.1 MB"), "A transferir… 2.1 de 6.1 MB");
        assert_eq!(translate(UiLanguage::Pt, "Updated to Verso 0.3.101"), "Atualizado para Verso 0.3.101");
        // Book titles / unknown strings pass through untouched.
        assert_eq!(translate(UiLanguage::Pt, "A Wizard of Earthsea"), "A Wizard of Earthsea");
    }

    #[test]
    fn settings_language_round_trips_in_json() {
        let json = serde_json::to_string(&UiLanguage::Pt).unwrap();
        assert_eq!(json, "\"pt\"");
        let parsed: UiLanguage = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed, UiLanguage::Pt);
    }
}
