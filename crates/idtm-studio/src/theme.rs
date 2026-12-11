use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Font, Shadow, Theme, Vector};
use idtm_core::InstructionCategory;

/// Bundled SIL OFL 1.1 *Alcarin Tengwar* CSUR font bytes.
pub const ALCARIN_REGULAR_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/AlcarinTengwar-Regular.ttf");
pub const ALCARIN_BOLD_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/AlcarinTengwar-Bold.ttf");

/// Font descriptor pinned strictly to bundled *Alcarin Tengwar* for all Tengwar glyphs.
pub const TENGWAR_FONT: Font = Font::with_name("Alcarin Tengwar");

// --- Aged parchment, iron-gall ink, rubric crimson ---

/// Manuscript display face (Windows ships Palatino Linotype; others fall back).
pub const DISPLAY_FONT: Font = Font {
    family: iced::font::Family::Name("Palatino Linotype"),
    weight: iced::font::Weight::Bold,
    stretch: iced::font::Stretch::Normal,
    style: iced::font::Style::Normal,
};
pub const BODY_FONT: Font = Font::with_name("Palatino Linotype");
pub const ITALIC_FONT: Font = Font {
    style: iced::font::Style::Italic,
    ..BODY_FONT
};

/// The sheet itself.
pub const PARCH: Color = Color::from_rgb(0.914, 0.843, 0.682); // #E9D7AE
/// Scorched edge brown used for ageing.
pub const PARCH_DEEP: Color = Color::from_rgb(0.420, 0.255, 0.110); // #6B411C

/// Surfaces are mostly transparent so the stained sheet shows through.
pub const BG_EDITOR: Color = PARCH;
pub const BG_GUTTER: Color = Color::from_rgba(0.42, 0.26, 0.11, 0.06);
pub const BG_PANEL: Color = Color::from_rgb(0.890, 0.812, 0.640);
pub const BG_CARD: Color = Color::from_rgb(0.937, 0.882, 0.745);
pub const BG_HOVER: Color = Color::from_rgba(0.42, 0.26, 0.11, 0.10);

pub const BG_SELECTION: Color = Color::from_rgba(0.604, 0.439, 0.157, 0.26);
pub const BG_ACTIVE_LINE: Color = Color::from_rgba(0.420, 0.260, 0.110, 0.06);
pub const BG_IP_HIGHLIGHT: Color = Color::from_rgba(0.600, 0.160, 0.110, 0.18);

pub const BORDER_SUBTLE: Color = Color::from_rgb(0.722, 0.612, 0.435); // #B89C6F
pub const BORDER_BRONZE: Color = Color::from_rgb(0.545, 0.396, 0.204); // #8B6534
pub const RULE_CRIMSON: Color = Color::from_rgb(0.545, 0.141, 0.110); // #8B241C

pub const ACCENT_BRONZE: Color = Color::from_rgb(0.478, 0.317, 0.129); // #7A5121
pub const ACCENT_GOLD: Color = Color::from_rgb(0.420, 0.278, 0.082); // #6B4715
pub const ACCENT_WAX: Color = Color::from_rgb(0.545, 0.141, 0.110); // #8B241C
pub const ACCENT_WAX_HOVER: Color = Color::from_rgb(0.659, 0.192, 0.141); // #A83124

pub const TEXT_PRIMARY: Color = Color::from_rgb(0.157, 0.102, 0.059); // #281A0F
pub const TEXT_SECONDARY: Color = Color::from_rgb(0.317, 0.231, 0.153); // #513B27
pub const TEXT_DIM: Color = Color::from_rgb(0.420, 0.333, 0.235); // #6B553C

pub const STATUS_OK: Color = Color::from_rgb(0.173, 0.396, 0.231); // #2C653B
pub const STATUS_WARN: Color = Color::from_rgb(0.560, 0.317, 0.055); // #8F510E
pub const STATUS_ERR: Color = Color::from_rgb(0.596, 0.157, 0.125); // #982820
pub const MUTATION_EMBER: Color = Color::from_rgb(0.682, 0.235, 0.141); // #AE3C24

/// Theme whose palette tints scrollbars and defaults to parchment and ink.
pub fn parchment_theme() -> Theme {
    Theme::custom(
        "Parchment".to_string(),
        iced::theme::Palette {
            background: PARCH,
            text: TEXT_PRIMARY,
            primary: ACCENT_BRONZE,
            success: STATUS_OK,
            danger: STATUS_ERR,
        },
    )
}

/// The OS window is fully transparent: only the scroll is painted.
pub fn window_appearance<S>(_state: &S, _theme: &Theme) -> iced::application::Appearance {
    iced::application::Appearance {
        background_color: Color::TRANSPARENT,
        text_color: TEXT_PRIMARY,
    }
}

/// Gilt knob on the roller (minimise / close).
pub fn knob_button(danger: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let hover = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let bg = match (hover, danger) {
            (true, true) => ACCENT_WAX_HOVER,
            (true, false) => Color::from_rgb(0.52, 0.36, 0.17),
            _ => Color::from_rgb(0.20, 0.11, 0.05),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: Color::from_rgb(0.93, 0.79, 0.48),
            border: Border {
                color: Color::from_rgb(0.78, 0.60, 0.28),
                width: 1.2,
                radius: 99.0.into(),
            },
            ..Default::default()
        }
    }
}

/// Manuscript-ink syntax highlighting tuned for high legibility on warm vellum.
pub const fn syntax_color(category: InstructionCategory) -> Color {
    match category {
        InstructionCategory::ControlFlow => Color::from_rgb(0.545, 0.165, 0.125), // Rubric Crimson
        InstructionCategory::DimensionalShift => Color::from_rgb(0.141, 0.314, 0.463), // Lapis Ink
        InstructionCategory::PointerMotion => Color::from_rgb(0.169, 0.384, 0.243), // Forest Verdigris
        InstructionCategory::IntegerOp => Color::from_rgb(0.541, 0.255, 0.102),     // Burnt Sienna
        InstructionCategory::CharacterOp => Color::from_rgb(0.376, 0.192, 0.451),   // Tyrian Purple
        InstructionCategory::InputOutput => Color::from_rgb(0.106, 0.380, 0.396),   // Sea-Teal
        InstructionCategory::Commentary => Color::from_rgb(0.275, 0.212, 0.157),    // Iron-Gall Ink
    }
}

/// Full-window continuous parchment surface (no outer border or boxed edges).
pub fn scroll_sheet_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: None,
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

/// Borderless band that shares the vellum surface.
pub fn header_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: None,
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn panel_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.42, 0.26, 0.11, 0.055))),

        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn card_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.98, 0.94, 0.84, 0.38))),
        border: Border {
            color: BORDER_SUBTLE,
            width: 1.0,
            radius: 2.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn highlighted_card_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.98, 0.94, 0.84, 0.50))),
        border: Border {
            color: BORDER_BRONZE,
            width: 1.0,
            radius: 2.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn status_bar_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: None,
        text_color: Some(TEXT_SECONDARY),
        ..Default::default()
    }
}

/// Primary crimson wax-seal button for "Run".
pub fn bronze_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => ACCENT_WAX_HOVER,
        button::Status::Pressed => Color::from_rgb(0.42, 0.12, 0.09),
        button::Status::Disabled => BORDER_SUBTLE,
        button::Status::Active => ACCENT_WAX,
    };
    let fg = if matches!(status, button::Status::Disabled) {
        TEXT_DIM
    } else {
        Color::from_rgb(0.988, 0.957, 0.894)
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: Color::from_rgb(0.33, 0.06, 0.04),
            width: 2.5,
            radius: 99.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.30, 0.06, 0.02, 0.45),
            offset: Vector::new(
                0.0,
                if matches!(status, button::Status::Pressed) {
                    1.0
                } else {
                    3.0
                },
            ),
            blur_radius: 8.0,
        },
    }
}

/// Quiet ink-on-parchment action button (no boxy border by default).
pub fn ink_link_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, text_col) = match status {
        button::Status::Hovered => (BG_HOVER, ACCENT_WAX),
        button::Status::Pressed => (Color::from_rgba(0.42, 0.30, 0.18, 0.16), ACCENT_WAX),
        button::Status::Disabled => (Color::TRANSPARENT, TEXT_DIM),
        button::Status::Active => (Color::TRANSPARENT, TEXT_PRIMARY),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: text_col,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 3.0.into(),
        },
        ..Default::default()
    }
}

pub fn subtle_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, border_col) = match status {
        button::Status::Hovered => (BG_HOVER, BORDER_BRONZE),
        button::Status::Pressed => (Color::from_rgba(0.42, 0.30, 0.18, 0.16), ACCENT_BRONZE),
        button::Status::Disabled => (Color::TRANSPARENT, BORDER_SUBTLE),
        button::Status::Active => (Color::from_rgba(0.98, 0.95, 0.88, 0.55), BORDER_SUBTLE),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: if matches!(status, button::Status::Disabled) {
            TEXT_DIM
        } else {
            TEXT_PRIMARY
        },
        border: Border {
            color: border_col,
            width: 1.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    }
}

pub fn tab_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            Color::from_rgba(0.545, 0.165, 0.125, 0.08)
        } else if matches!(status, button::Status::Hovered) {
            BG_HOVER
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { ACCENT_WAX } else { TEXT_SECONDARY },
            border: Border {
                color: if active {
                    Color::from_rgba(0.545, 0.141, 0.110, 0.45)
                } else {
                    Color::TRANSPARENT
                },
                width: if active { 1.0 } else { 0.0 },
                radius: 99.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn dark_text_input(_theme: &Theme, status: text_input::Status) -> text_input::Style {
    let border_color = match status {
        text_input::Status::Focused | text_input::Status::Hovered => ACCENT_BRONZE,
        _ => BORDER_SUBTLE,
    };
    text_input::Style {
        background: Background::Color(Color::from_rgba(0.98, 0.94, 0.84, 0.55)),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 2.0.into(),
        },
        icon: TEXT_SECONDARY,
        placeholder: TEXT_DIM,
        value: TEXT_PRIMARY,
        selection: BG_SELECTION,
    }
}
