/// Biểu tượng Unicode nhẹ không phụ thuộc bộ font icon bên ngoài.
#[derive(Debug, Clone, Copy)]
pub enum UiIcon {
    Sparkles,
    Sun,
    Moon,
    Plus,
    Trash,
    Check,
    Circle,
    Filter,
}

impl UiIcon {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sparkles => "✦",
            Self::Sun => "☀",
            Self::Moon => "☾",
            Self::Plus => "+",
            Self::Trash => "×",
            Self::Check => "✓",
            Self::Circle => "○",
            Self::Filter => "⌕",
        }
    }
}
