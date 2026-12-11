use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Font, Theme};
use idtm_core::InstructionCategory;

/// Bundled SIL OFL 1.1 *Alcarin Tengwar* CSUR font bytes.
pub const ALCARIN_REGULAR_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/AlcarinTengwar-Regular.ttf");
pub const ALCARIN_BOLD_BYTES: &[u8] =
    include_bytes!("../../../assets/fonts/AlcarinTengwar-Bold.ttf");

/// Font descriptor pinned strictly to bundled *Alcarin Tengwar* for all Tengwar glyphs.
pub const TENGWAR_FONT: Font = Font::with_name("Alcarin Tengwar");

// --- Deep Charcoal & Muted Bronze Workstation Palette ---

pub const BG_EDITOR: Color = Color::from_rgb(0.067, 0.071, 0.086); // #111216
pub const BG_GUTTER: Color = Color::from_rgb(0.082, 0.088, 0.106); // #15161B
pub const BG_PANEL: Color = Color::from_rgb(0.090, 0.098, 0.122); // #17191F
pub const BG_HEADER: Color = Color::from_rgb(0.075, 0.082, 0.102); // #13151A
pub const BG_CARD: Color = Color::from_rgb(0.118, 0.129, 0.161); // #1E2129
pub const BG_HOVER: Color = Color::from_rgb(0.153, 0.169, 0.208); // #272B35
pub const BG_SELECTION: Color = Color::from_rgba(0.776, 0.612, 0.369, 0.24);
pub const BG_ACTIVE_LINE: Color = Color::from_rgba(1.0, 1.0, 1.0, 0.035);
pub const BG_IP_HIGHLIGHT: Color = Color::from_rgba(0.776, 0.612, 0.369, 0.28);

pub const BORDER_SUBTLE: Color = Color::from_rgb(0.165, 0.180, 0.224); // #2A2E39
pub const BORDER_BRONZE: Color = Color::from_rgb(0.549, 0.420, 0.235); // #8C6B3C

pub const ACCENT_BRONZE: Color = Color::from_rgb(0.776, 0.612, 0.369); // #C69C5E
pub const ACCENT_GOLD: Color = Color::from_rgb(0.878, 0.714, 0.431); // #E0B66E

pub const TEXT_PRIMARY: Color = Color::from_rgb(0.902, 0.882, 0.839); // #E6E1D6
pub const TEXT_SECONDARY: Color = Color::from_rgb(0.620, 0.643, 0.694); // #9EA4B1
pub const TEXT_DIM: Color = Color::from_rgb(0.435, 0.459, 0.514); // #6F7583

pub const STATUS_OK: Color = Color::from_rgb(0.518, 0.737, 0.557); // #84BC8E
pub const STATUS_WARN: Color = Color::from_rgb(0.878, 0.678, 0.365); // #E0AD5D
pub const STATUS_ERR: Color = Color::from_rgb(0.875, 0.412, 0.388); // #DF6963
pub const MUTATION_EMBER: Color = Color::from_rgb(0.914, 0.455, 0.345); // #E97458

/// Syntax highlighting color per verified IDTM instruction category.
pub const fn syntax_color(category: InstructionCategory) -> Color {
    match category {
        InstructionCategory::ControlFlow => Color::from_rgb(0.886, 0.710, 0.420), // Aged Gold
        InstructionCategory::DimensionalShift => Color::from_rgb(0.486, 0.659, 0.863), // Cerulean Slate
        InstructionCategory::PointerMotion => Color::from_rgb(0.545, 0.737, 0.580), // Sage Emerald
        InstructionCategory::IntegerOp => Color::from_rgb(0.855, 0.557, 0.431),     // Warm Copper
        InstructionCategory::CharacterOp => Color::from_rgb(0.725, 0.588, 0.851),   // Amethyst
        InstructionCategory::InputOutput => Color::from_rgb(0.455, 0.769, 0.788), // Pale Turquoise
        InstructionCategory::Commentary => Color::from_rgb(0.490, 0.514, 0.569),  // Warm Stone
    }
}

pub fn header_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_HEADER)),
        border: Border {
            color: BORDER_SUBTLE,
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn panel_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_PANEL)),
        border: Border {
            color: BORDER_SUBTLE,
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn card_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CARD)),
        border: Border {
            color: BORDER_SUBTLE,
            width: 1.0,
            radius: 5.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn highlighted_card_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CARD)),
        border: Border {
            color: BORDER_BRONZE,
            width: 1.0,
            radius: 5.0.into(),
        },
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

pub fn status_bar_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_HEADER)),
        border: Border {
            color: BORDER_SUBTLE,
            width: 1.0,
            radius: 0.0.into(),
        },
        text_color: Some(TEXT_SECONDARY),
        ..Default::default()
    }
}

pub fn bronze_button(_theme: &Theme, status: button::Status) -> button::Style {
    let bg = match status {
        button::Status::Hovered => ACCENT_GOLD,
        button::Status::Pressed => BORDER_BRONZE,
        button::Status::Disabled => BG_CARD,
        button::Status::Active => ACCENT_BRONZE,
    };
    let fg = if matches!(status, button::Status::Disabled) {
        TEXT_DIM
    } else {
        Color::from_rgb(0.07, 0.07, 0.09)
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: fg,
        border: Border {
            color: BORDER_BRONZE,
            width: 1.0,
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}

pub fn subtle_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, border_col) = match status {
        button::Status::Hovered => (BG_HOVER, BORDER_BRONZE),
        button::Status::Pressed => (BG_EDITOR, ACCENT_BRONZE),
        button::Status::Disabled => (BG_PANEL, BORDER_SUBTLE),
        button::Status::Active => (BG_CARD, BORDER_SUBTLE),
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
            radius: 4.0.into(),
        },
        ..Default::default()
    }
}

pub fn tab_button(active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme: &Theme, status: button::Status| {
        let bg = if active {
            BG_CARD
        } else if matches!(status, button::Status::Hovered) {
            BG_HOVER
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { ACCENT_GOLD } else { TEXT_SECONDARY },
            border: Border {
                color: if active {
                    BORDER_BRONZE
                } else {
                    Color::TRANSPARENT
                },
                width: 1.0,
                radius: 4.0.into(),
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
        background: Background::Color(BG_EDITOR),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: 4.0.into(),
        },
        icon: TEXT_SECONDARY,
        placeholder: TEXT_DIM,
        value: TEXT_PRIMARY,
        selection: BG_SELECTION,
    }
}
