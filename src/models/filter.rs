// src/models/filter.rs
//! Filter state models

use super::font::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ActiveFilters {
    pub writing_systems: HashSet<WritingSystem>,
    pub languages: HashSet<Language>,
    pub feelings: HashSet<Feeling>,
    pub appearances: HashSet<Appearance>,
    pub calligraphies: HashSet<Calligraphy>,
    pub font_forms: HashSet<FontForm>,
    pub technologies: HashSet<Technology>,
}

impl ActiveFilters {
    pub fn is_empty(&self) -> bool {
        self.writing_systems.is_empty()
            && self.languages.is_empty()
            && self.feelings.is_empty()
            && self.appearances.is_empty()
            && self.calligraphies.is_empty()
            && self.font_forms.is_empty()
            && self.technologies.is_empty()
    }

    pub fn matches(&self, font: &LoadedFontFamily) -> bool {
        if self.is_empty() {
            return true;
        }

        let form_matches = self.font_forms.is_empty() || self.font_forms.contains(&font.form);

        let writing_system_matches = self.writing_systems.is_empty()
            || self
                .writing_systems
                .iter()
                .any(|ws| font.filters.writing_systems.contains(ws));

        let language_matches = self.languages.is_empty()
            || self
                .languages
                .iter()
                .any(|lang| font.filters.languages.contains(lang));

        let feeling_matches = self.feelings.is_empty()
            || self
                .feelings
                .iter()
                .any(|f| font.filters.feelings.contains(f));

        let appearance_matches = self.appearances.is_empty()
            || self
                .appearances
                .iter()
                .any(|a| font.filters.appearances.contains(a));

        let calligraphy_matches = self.calligraphies.is_empty()
            || self
                .calligraphies
                .iter()
                .any(|c| font.filters.calligraphies.contains(c));

        let technology_matches = self.technologies.is_empty()
            || self
                .technologies
                .iter()
                .any(|t| font.filters.technologies.contains(t));

        form_matches
            && writing_system_matches
            && language_matches
            && feeling_matches
            && appearance_matches
            && calligraphy_matches
            && technology_matches
    }

    pub fn count(&self) -> usize {
        self.writing_systems.len()
            + self.languages.len()
            + self.feelings.len()
            + self.appearances.len()
            + self.calligraphies.len()
            + self.font_forms.len()
            + self.technologies.len()
    }
}
