use egui::{Color32, CornerRadius, Frame, Margin, Stroke, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(&mut self) {
        *self = match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        };
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub surface: Color32,
    pub surface_muted: Color32,
    pub border: Color32,
    pub accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub muted_text: Color32,
}

impl ThemePalette {
    pub fn from_visuals(visuals: &Visuals) -> Self {
        if visuals.dark_mode {
            Self {
                surface: Color32::from_rgb(24, 24, 27),
                surface_muted: Color32::from_rgb(39, 39, 42),
                border: Color32::from_rgb(63, 63, 70),
                accent: Color32::from_rgb(99, 102, 241),
                success: Color32::from_rgb(34, 197, 94),
                warning: Color32::from_rgb(245, 158, 11),
                danger: Color32::from_rgb(239, 68, 68),
                muted_text: Color32::from_rgb(161, 161, 170),
            }
        } else {
            Self {
                surface: Color32::from_rgb(255, 255, 255),
                surface_muted: Color32::from_rgb(244, 244, 245),
                border: Color32::from_rgb(212, 212, 216),
                accent: Color32::from_rgb(79, 70, 229),
                success: Color32::from_rgb(22, 163, 74),
                warning: Color32::from_rgb(217, 119, 6),
                danger: Color32::from_rgb(220, 38, 38),
                muted_text: Color32::from_rgb(113, 113, 122),
            }
        }
    }
}

/// Áp dụng theme cho toàn bộ `egui::Context`.
pub fn apply_theme(ctx: &egui::Context, mode: ThemeMode) {
    let mut visuals = match mode {
        ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };
    visuals.window_corner_radius = CornerRadius::same(12);
    ctx.set_visuals(visuals);
}

/// Helper gộp (merge) style cho `egui::Frame` tương tự pattern `cn()` ở frontend.
pub fn merge_frame(base: Frame, fill: Option<Color32>, stroke: Option<Stroke>, pad: i8) -> Frame {
    let mut frame = base.inner_margin(Margin::same(pad));
    if let Some(color) = fill {
        frame = frame.fill(color);
    }
    if let Some(border) = stroke {
        frame = frame.stroke(border);
    }
    frame
}
