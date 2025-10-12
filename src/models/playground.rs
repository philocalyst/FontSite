// src/models/playground.rs
//! Font playground state models

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlaygroundState {
    pub text: String,
    pub font_size: FontSize,
    pub line_spacing: LineSpacing,
    pub letter_spacing: LetterSpacing,
    pub color: Color,
    pub case_mode: CaseMode,
}

impl Default for PlaygroundState {
    fn default() -> Self {
        Self {
            text: "The quick brown fox jumps over the lazy dog".to_string(),
            font_size: FontSize::default(),
            line_spacing: LineSpacing::default(),
            letter_spacing: LetterSpacing::default(),
            color: Color::default(),
            case_mode: CaseMode::Normal,
        }
    }
}

impl PlaygroundState {
    pub fn apply_text(&self, text: &str) -> String {
        self.case_mode.apply(text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FontSize(f32);

impl FontSize {
    const MIN: f32 = 12.0;
    const MAX: f32 = 120.0;
    const DEFAULT: f32 = 48.0;

    pub fn new(value: f32) -> Self {
        Self(value.clamp(Self::MIN, Self::MAX))
    }

    pub fn value(&self) -> f32 {
        self.0
    }

    pub fn min() -> f32 {
        Self::MIN
    }

    pub fn max() -> f32 {
        Self::MAX
    }

    pub fn as_px(&self) -> String {
        format!("{}px", self.0)
    }
}

impl Default for FontSize {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LineSpacing(f32);

impl LineSpacing {
    const MIN: f32 = 0.8;
    const MAX: f32 = 2.5;
    const DEFAULT: f32 = 1.4;

    pub fn new(value: f32) -> Self {
        Self(value.clamp(Self::MIN, Self::MAX))
    }

    pub fn value(&self) -> f32 {
        self.0
    }

    pub fn min() -> f32 {
        Self::MIN
    }

    pub fn max() -> f32 {
        Self::MAX
    }
}

impl Default for LineSpacing {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LetterSpacing(f32);

impl LetterSpacing {
    const MIN: f32 = -0.1;
    const MAX: f32 = 0.5;
    const DEFAULT: f32 = 0.0;

    pub fn new(value: f32) -> Self {
        Self(value.clamp(Self::MIN, Self::MAX))
    }

    pub fn value(&self) -> f32 {
        self.0
    }

    pub fn min() -> f32 {
        Self::MIN
    }

    pub fn max() -> f32 {
        Self::MAX
    }

    pub fn as_em(&self) -> String {
        format!("{}em", self.0)
    }
}

impl Default for LetterSpacing {
    fn default() -> Self {
        Self(Self::DEFAULT)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn from_hex(hex: &str) -> Result<Self, String> {
        let hex = hex.trim_start_matches('#');
        if hex.len() != 6 {
            return Err("Invalid hex color".to_string());
        }

        let r = u8::from_str_radix(&hex[0..2], 16).map_err(|e| e.to_string())?;
        let g = u8::from_str_radix(&hex[2..4], 16).map_err(|e| e.to_string())?;
        let b = u8::from_str_radix(&hex[4..6], 16).map_err(|e| e.to_string())?;

        Ok(Self { r, g, b })
    }

    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn to_rgb(&self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::new(0, 0, 0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaseMode {
    Normal,
    Lowercase,
    Uppercase,
    TitleCase,
    WonkyCase,
}

impl CaseMode {
    pub fn apply(&self, text: &str) -> String {
        match self {
            Self::Normal => text.to_string(),
            Self::Lowercase => text.to_lowercase(),
            Self::Uppercase => text.to_uppercase(),
            Self::TitleCase => {
                let mut result = String::new();
                let mut capitalize_next = true;
                for c in text.chars() {
                    if c.is_whitespace() {
                        capitalize_next = true;
                        result.push(c);
                    } else if capitalize_next {
                        result.push_str(&c.to_uppercase().to_string());
                        capitalize_next = false;
                    } else {
                        result.push_str(&c.to_lowercase().to_string());
                    }
                }
                result
            }
            Self::WonkyCase => text
                .chars()
                .enumerate()
                .map(|(i, c)| {
                    if i % 2 == 0 {
                        c.to_lowercase().to_string()
                    } else {
                        c.to_uppercase().to_string()
                    }
                })
                .collect(),
        }
    }

    pub fn next(&self) -> Self {
        match self {
            Self::Normal => Self::Lowercase,
            Self::Lowercase => Self::Uppercase,
            Self::Uppercase => Self::TitleCase,
            Self::TitleCase => Self::WonkyCase,
            Self::WonkyCase => Self::Normal,
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Lowercase => "lowercase",
            Self::Uppercase => "UPPERCASE",
            Self::TitleCase => "Title Case",
            Self::WonkyCase => "wOnKy CaSe",
        }
    }
}
