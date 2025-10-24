// src/models/font.rs
//! Frontend font models, parsed from manifest data

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fmt::Display;
use std::str::FromStr;

/// A font family loaded in the frontend
#[derive(Debug, Clone, PartialEq)]
pub struct LoadedFontFamily {
    pub slug: FontSlug,
    pub name: String,
    pub form: FontForm,
    pub summary: String,
    pub description: Option<String>,
    pub publication_date: String,
    pub license: String,
    pub website: Option<String>,
    pub foundry: Foundry,
    pub designers: Vec<Person>,
    pub contributors: Vec<Person>,
    pub members: Vec<FontMember>,
    pub filters: FontFilters,
}

/// URL-safe font identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FontSlug(String);

impl FontSlug {
    pub fn new(name: &str) -> Self {
        Self(slugify(name))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for FontSlug {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.to_string()))
    }
}

impl Display for FontSlug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

fn slugify(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Font form classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FontForm {
    Serif,
    SansSerif,
    Script,
    Display,
    Monospace,
}

impl FontForm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Serif => "serif",
            Self::SansSerif => "sans-serif",
            Self::Script => "script",
            Self::Display => "display",
            Self::Monospace => "monospace",
        }
    }

    pub const fn all() -> &'static [FontForm] {
        &[
            Self::Serif,
            Self::SansSerif,
            Self::Script,
            Self::Display,
            Self::Monospace,
        ]
    }
}

impl FromStr for FontForm {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "serif" => Ok(Self::Serif),
            "sans-serif" | "sans_serif" | "sansserif" => Ok(Self::SansSerif),
            "script" => Ok(Self::Script),
            "display" => Ok(Self::Display),
            "monospace" => Ok(Self::Monospace),
            _ => Err(format!("Unknown font form: {}", s)),
        }
    }
}

impl Display for FontForm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Foundry {
    pub name: String,
    pub website: Option<String>,
    pub email: Option<String>,
}

impl Display for Foundry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub email: Option<String>,
    pub website: Option<String>,
    pub role: Option<String>,
}

impl Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Individual font weight/style
#[derive(Debug, Clone, PartialEq)]
pub struct FontMember {
    pub style_name: String,
    pub postscript_name: String,
    pub full_name: String,
    pub version: String,
    pub weight: WeightValue,
    pub slope: SlopeValue,
    pub width: WidthValue,
    pub font_files: HashMap<String, String>,
    pub unicode_ranges: Vec<UnicodeRange>,
    pub available_glyphs: Vec<char>,
    pub opentype_features: HashSet<OpenTypeFeature>,
}

/// Parsed weight value
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WeightValue(u16);

impl WeightValue {
    pub fn new(value: u16) -> Result<Self, String> {
        if (100..=900).contains(&value) && value.is_multiple_of(100) {
            Ok(Self(value))
        } else {
            Err(format!("Invalid weight value: {}", value))
        }
    }

    pub fn value(&self) -> u16 {
        self.0
    }

    pub fn css_name(&self) -> &'static str {
        match self.0 {
            100 => "thin",
            200 => "extra-light",
            300 => "light",
            400 => "normal",
            500 => "medium",
            600 => "semi-bold",
            700 => "bold",
            800 => "extra-bold",
            900 => "black",
            _ => "normal",
        }
    }

    pub fn dot_size(&self) -> f32 {
        (self.0 as f32 / 100.0) * 2.0 + 2.0
    }
}

impl Display for WeightValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlopeValue(f32);

impl SlopeValue {
    pub fn new(value: f32) -> Self {
        Self(value)
    }

    pub fn value(&self) -> f32 {
        self.0
    }

    pub fn css_name(&self) -> &'static str {
        if self.0.abs() < 0.1 {
            "normal"
        } else {
            "italic"
        }
    }
}

impl Display for SlopeValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WidthValue(u16);

impl WidthValue {
    pub fn new(value: u16) -> Result<Self, String> {
        if (50..=200).contains(&value) {
            Ok(Self(value))
        } else {
            Err(format!("Invalid width value: {}", value))
        }
    }

    pub fn value(&self) -> u16 {
        self.0
    }

    pub fn percentage(&self) -> f32 {
        self.0 as f32
    }
}

impl Display for WidthValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UnicodeRange {
    pub start: u32,
    pub end: u32,
}

impl UnicodeRange {
    pub fn new(start: u32, end: u32) -> Self {
        Self { start, end }
    }

    pub fn contains(&self, codepoint: u32) -> bool {
        self.start <= codepoint && codepoint <= self.end
    }
}

impl Display for UnicodeRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "U+{:04X}-U+{:04X}", self.start, self.end)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct OpenTypeFeature(String);

impl OpenTypeFeature {
    pub fn new(tag: String) -> Result<Self, String> {
        if tag.len() == 4 {
            Ok(Self(tag))
        } else {
            Err(format!("Invalid OpenType feature tag: {}", tag))
        }
    }

    pub fn tag(&self) -> &str {
        &self.0
    }
}

impl Display for OpenTypeFeature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Font-level filter attributes
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FontFilters {
    pub writing_systems: HashSet<WritingSystem>,
    pub languages: HashSet<Language>,
    pub feelings: HashSet<Feeling>,
    pub appearances: HashSet<Appearance>,
    pub calligraphies: HashSet<Calligraphy>,
    pub technologies: HashSet<Technology>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WritingSystem {
    Latin,
    Arabic,
    Cyrillic,
    Greek,
    Hebrew,
    Japanese,
    Korean,
    Chinese,
    Thai,
    Devanagari,
    Bengali,
    Tamil,
    Telugu,
    Other(String),
}

impl WritingSystem {
    pub fn display_name(&self) -> &str {
        match self {
            Self::Latin => "Latin",
            Self::Arabic => "Arabic",
            Self::Cyrillic => "Cyrillic",
            Self::Greek => "Greek",
            Self::Hebrew => "Hebrew",
            Self::Japanese => "Japanese",
            Self::Korean => "Korean",
            Self::Chinese => "Chinese",
            Self::Thai => "Thai",
            Self::Devanagari => "Devanagari",
            Self::Bengali => "Bengali",
            Self::Tamil => "Tamil",
            Self::Telugu => "Telugu",
            Self::Other(s) => s.as_str(),
        }
    }

    pub const fn all_common() -> &'static [WritingSystem] {
        &[
            Self::Latin,
            Self::Arabic,
            Self::Cyrillic,
            Self::Greek,
            Self::Hebrew,
            Self::Japanese,
            Self::Korean,
            Self::Chinese,
        ]
    }
}

impl Display for WritingSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Language(String);

impl Language {
    pub fn new(code: String) -> Self {
        Self(code)
    }

    pub fn code(&self) -> &str {
        &self.0
    }
}

impl Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Feeling {
    Elegant,
    Playful,
    Modern,
    Classic,
    Bold,
    Minimal,
    Decorative,
    Professional,
    Friendly,
    Serious,
}

impl Feeling {
    pub fn display_name(&self) -> &str {
        match self {
            Self::Elegant => "Elegant",
            Self::Playful => "Playful",
            Self::Modern => "Modern",
            Self::Classic => "Classic",
            Self::Bold => "Bold",
            Self::Minimal => "Minimal",
            Self::Decorative => "Decorative",
            Self::Professional => "Professional",
            Self::Friendly => "Friendly",
            Self::Serious => "Serious",
        }
    }

    pub const fn all() -> &'static [Feeling] {
        &[
            Self::Elegant,
            Self::Playful,
            Self::Modern,
            Self::Classic,
            Self::Bold,
            Self::Minimal,
            Self::Decorative,
            Self::Professional,
            Self::Friendly,
            Self::Serious,
        ]
    }
}

impl Display for Feeling {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Appearance {
    Rounded,
    Sharp,
    Geometric,
    Humanist,
    Condensed,
    Extended,
    Contrast,
    Uniform,
}

impl Appearance {
    pub fn display_name(&self) -> &str {
        match self {
            Self::Rounded => "Rounded",
            Self::Sharp => "Sharp",
            Self::Geometric => "Geometric",
            Self::Humanist => "Humanist",
            Self::Condensed => "Condensed",
            Self::Extended => "Extended",
            Self::Contrast => "High Contrast",
            Self::Uniform => "Uniform",
        }
    }

    pub const fn all() -> &'static [Appearance] {
        &[
            Self::Rounded,
            Self::Sharp,
            Self::Geometric,
            Self::Humanist,
            Self::Condensed,
            Self::Extended,
            Self::Contrast,
            Self::Uniform,
        ]
    }
}

impl Display for Appearance {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Calligraphy {
    Broad,
    Pointed,
    Brush,
    Pen,
    Marker,
    None,
}

impl Calligraphy {
    pub fn display_name(&self) -> &str {
        match self {
            Self::Broad => "Broad Nib",
            Self::Pointed => "Pointed Pen",
            Self::Brush => "Brush",
            Self::Pen => "Pen",
            Self::Marker => "Marker",
            Self::None => "None",
        }
    }

    pub const fn all() -> &'static [Calligraphy] {
        &[
            Self::Broad,
            Self::Pointed,
            Self::Brush,
            Self::Pen,
            Self::Marker,
            Self::None,
        ]
    }
}

impl Display for Calligraphy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Technology {
    VariableFont,
    ColorFont,
    SmallCaps,
    Kerning,
    Ordinals,
    Ligatures,
    AlternateGlyphs,
}

impl Technology {
    pub fn display_name(&self) -> &str {
        match self {
            Self::VariableFont => "Variable Font",
            Self::ColorFont => "Color Font",
            Self::SmallCaps => "Small Caps",
            Self::Kerning => "Kerning",
            Self::Ordinals => "Ordinals",
            Self::Ligatures => "Ligatures",
            Self::AlternateGlyphs => "Alternate Glyphs",
        }
    }

    pub const fn all() -> &'static [Technology] {
        &[
            Self::VariableFont,
            Self::ColorFont,
            Self::SmallCaps,
            Self::Kerning,
            Self::Ordinals,
            Self::Ligatures,
            Self::AlternateGlyphs,
        ]
    }
}

impl Display for Technology {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.display_name())
    }
}
