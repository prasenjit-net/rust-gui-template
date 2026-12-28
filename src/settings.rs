//! Preferences of the user. Missing or unknown entries never prevent a start:
//! every field has a default.
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ThemeChoice {
    /// Light or dark, like the system
    #[default]
    System,
    Dark,
    Light,
    HighContrast,
}

/// Of the text in the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum TextSize {
    Small,
    #[default]
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Appearance {
    pub(crate) theme: ThemeChoice,
    /// Higher rows in lists.
    pub(crate) roomy: bool,
    /// Nothing fades, slides or scrolls by itself.
    pub(crate) reduce_motion: bool,
    pub(crate) text_size: TextSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Settings {
    pub(crate) appearance: Appearance,
    /// Open the last files again at the next start.
    pub(crate) reopen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            appearance: Appearance::default(),
            reopen: true,
        }
    }
}
