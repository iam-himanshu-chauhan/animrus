mod colors;
mod spacing;
mod themeconfig;
mod typography;

pub use colors::ThemeColors;
pub use spacing::ThemeSpacing;
pub use themeconfig::AnimrusTheme;
pub use typography::ThemeTypography;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ThemeMode {
    Light,
    #[default]
    Dark,
}
