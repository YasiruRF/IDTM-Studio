use iced::alignment::{Horizontal, Vertical};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Event, Frame, Geometry, Path, Stroke};
use iced::widget::text::Shaping;
use iced::{
    Color, Element, Font, Length, Pixels, Point, Rectangle, Renderer, Size, Theme, keyboard,
};
use idtm_core::{DiagnosticSeverity, InstructionCategory};
use idtm_editor::{EditorDocument, SearchMatch, VisualCellKind};
use idtm_vm::{RuntimeInstruction, VirtualMachine};

use crate::theme::{
    ACCENT_BRONZE, ACCENT_GOLD, BG_ACTIVE_LINE, BG_CARD, BG_EDITOR, BG_GUTTER, BG_HOVER,
    BG_IP_HIGHLIGHT, BG_PANEL, BG_SELECTION, BORDER_BRONZE, BORDER_SUBTLE, MUTATION_EMBER,
    RULE_CRIMSON, STATUS_ERR, STATUS_OK, STATUS_WARN, TENGWAR_FONT, TEXT_DIM, TEXT_PRIMARY,
    TEXT_SECONDARY, syntax_color,
};

pub const GUTTER_WIDTH: f32 = 54.0;
pub const CELL_WIDTH: f32 = 34.0;
pub const LINE_HEIGHT: f32 = 44.0;
pub const TOP_PAD: f32 = 10.0;
pub const LEFT_CODE_PAD: f32 = 14.0;

const POPUP_WIDTH: f32 = 470.0;
const POPUP_ROW_HEIGHT: f32 = 36.0;
const POPUP_HEADER_HEIGHT: f32 = 24.0;
const POPUP_MAX_VISIBLE: usize = 7;

/// Actions emitted by the custom pure-Rust Tengwar Editor Canvas.
#[derive(Debug, Clone)]
pub enum EditorCanvasAction {
    Focus,
    Unfocus,
    SetCursor {
        byte_offset: usize,
        extend_selection: bool,
    },
    ScrollDelta {
        lines_y: f32,
        cols_x: f32,
    },
    InsertText(String),
    InsertNewline,
    Backspace {
        peel_tehta_only: bool,
    },
    DeleteForward,
    MoveLeft(bool),
    MoveRight(bool),
    MoveUp(bool),
    MoveDown(bool),
    MoveHome(bool),
    MoveEnd(bool),
    SelectAll,
    Copy,
    Cut,
    Paste,
    Undo,
    Redo,
    TriggerAutocomplete,
    DismissAutocomplete,
    AutocompletePrev,
    AutocompleteNext,
    AutocompleteAccept(Option<usize>),
}

#[derive(Debug, Default)]
pub struct EditorCanvasInteraction {
    is_dragging: bool,
}

/// Custom fixed-cell OpenType-shaped Tengwar Code Editor widget with floating Autocomplete popup.
pub struct TengwarEditorCanvas<'a> {
    pub doc: &'a EditorDocument,
    pub vm: Option<&'a VirtualMachine>,
    pub search_highlights: &'a [SearchMatch],
    pub scroll_line: usize,
    pub scroll_col: usize,
    pub focused: bool,
    pub cursor_visible: bool,
    /// Ember transition for the autocomplete popup while it opens or closes.
    pub popup_fx: Option<PopupFx>,
}

/// Where the popup was anchored (line, col, visible rows) and how far its burn has run.
#[derive(Debug, Clone, Copy)]
pub struct PopupFx {
    pub reveal: f32,
    pub appearing: bool,
    pub anchor: PopupAnchor,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PopupAnchor {
    pub line: usize,
    pub col: usize,
    pub rows: usize,
}

impl PopupAnchor {
    /// The anchor of the currently visible popup, if any.
    pub fn of(doc: &EditorDocument) -> Option<Self> {
        if !doc.is_completion_visible() || doc.completions().items.is_empty() {
            return None;
        }
        let (line, col) = doc.cursor_line_col_0based();
        Some(Self {
            line,
            col,
            rows: doc.completions().items.len().min(POPUP_MAX_VISIBLE),
        })
    }
}

impl<'a> TengwarEditorCanvas<'a> {
    pub fn view<Message: 'a>(
        self,
        map_msg: impl Fn(EditorCanvasAction) -> Message + 'a,
    ) -> Element<'a, Message> {
        Canvas::new(MappedEditorProgram {
            inner: self,
            map_msg: Box::new(map_msg),
        })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn popup_rect(&self, bounds: Rectangle) -> Option<Rectangle> {
        PopupAnchor::of(self.doc).map(|a| self.anchored_popup_rect(bounds, a))
    }

    fn anchored_popup_rect(&self, bounds: Rectangle, anchor: PopupAnchor) -> Rectangle {
        let rel_line = anchor.line.saturating_sub(self.scroll_line) as f32;
        let rel_col = anchor.col.saturating_sub(self.scroll_col) as f32;

        let visible_rows = anchor.rows;
        let height = POPUP_HEADER_HEIGHT + (visible_rows as f32 * POPUP_ROW_HEIGHT) + 8.0;
        let width = POPUP_WIDTH.min((bounds.width - 16.0).max(220.0));

        let raw_x = GUTTER_WIDTH + LEFT_CODE_PAD + rel_col * CELL_WIDTH;
        let x = raw_x.min((bounds.width - width - 8.0).max(GUTTER_WIDTH));

        let below_y = TOP_PAD + (rel_line + 1.0) * LINE_HEIGHT + 4.0;
        let y = if below_y + height <= bounds.height - 6.0 {
            below_y
        } else {
            (TOP_PAD + rel_line * LINE_HEIGHT - height - 4.0).max(6.0)
        };

        Rectangle {
            x,
            y,
            width,
            height,
        }
    }

    fn hit_test_byte(&self, local_pos: Point) -> usize {
        let grid = self.doc.grid();
        if grid.lines.is_empty() {
            return 0;
        }
        let clicked_rel_line = ((local_pos.y - TOP_PAD).max(0.0) / LINE_HEIGHT).floor() as usize;
        let line_idx = (self.scroll_line + clicked_rel_line).min(grid.lines.len() - 1);

        let code_x = (local_pos.x - GUTTER_WIDTH - LEFT_CODE_PAD).max(0.0);
        let clicked_rel_col = ((code_x + CELL_WIDTH * 0.38) / CELL_WIDTH).floor() as usize;
        let col_idx = self.scroll_col + clicked_rel_col;

        grid.line_col_to_byte(line_idx, col_idx)
    }
}

struct MappedEditorProgram<'a, Message> {
    inner: TengwarEditorCanvas<'a>,
    map_msg: Box<dyn Fn(EditorCanvasAction) -> Message + 'a>,
}

impl<'a, Message> canvas::Program<Message> for MappedEditorProgram<'a, Message> {
    type State = EditorCanvasInteraction;

    fn update(
        &self,
        state: &mut Self::State,
        event: Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<Message>) {
        match event {
            Event::Mouse(mouse_ev) => match mouse_ev {
                mouse::Event::ButtonPressed(mouse::Button::Left) => {
                    let Some(pos) = cursor.position_in(bounds) else {
                        state.is_dragging = false;
                        if self.inner.focused {
                            return (
                                canvas::event::Status::Ignored,
                                Some((self.map_msg)(EditorCanvasAction::Unfocus)),
                            );
                        }
                        return (canvas::event::Status::Ignored, None);
                    };

                    // Check floating Autocomplete popup click first
                    if let Some(popup) = self.inner.popup_rect(bounds)
                        && popup.contains(pos)
                    {
                        let rel_y = pos.y - popup.y - POPUP_HEADER_HEIGHT;
                        if rel_y >= 0.0 {
                            let visible_rows = self
                                .inner
                                .doc
                                .completions()
                                .items
                                .len()
                                .min(POPUP_MAX_VISIBLE);
                            let selected = self.inner.doc.selected_completion_index();
                            let window_start = selected.saturating_sub(visible_rows - 1);
                            let clicked_row = (rel_y / POPUP_ROW_HEIGHT).floor() as usize;
                            let item_idx = window_start + clicked_row;
                            if item_idx < self.inner.doc.completions().items.len() {
                                return (
                                    canvas::event::Status::Captured,
                                    Some((self.map_msg)(EditorCanvasAction::AutocompleteAccept(
                                        Some(item_idx),
                                    ))),
                                );
                            }
                        }
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::Focus)),
                        );
                    }

                    state.is_dragging = true;
                    let byte_offset = self.inner.hit_test_byte(pos);
                    (
                        canvas::event::Status::Captured,
                        Some((self.map_msg)(EditorCanvasAction::SetCursor {
                            byte_offset,
                            extend_selection: false,
                        })),
                    )
                }
                mouse::Event::CursorMoved { .. } if state.is_dragging => {
                    if let Some(pos) = cursor.position_in(bounds) {
                        let byte_offset = self.inner.hit_test_byte(pos);
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::SetCursor {
                                byte_offset,
                                extend_selection: true,
                            })),
                        );
                    }
                    (canvas::event::Status::Ignored, None)
                }
                mouse::Event::ButtonReleased(mouse::Button::Left) => {
                    state.is_dragging = false;
                    (canvas::event::Status::Ignored, None)
                }
                mouse::Event::WheelScrolled { delta } => {
                    if cursor.position_in(bounds).is_none() {
                        return (canvas::event::Status::Ignored, None);
                    }
                    let (dx, dy) = match delta {
                        mouse::ScrollDelta::Lines { x, y } => (-x, -y * 3.0),
                        mouse::ScrollDelta::Pixels { x, y } => (-x / CELL_WIDTH, -y / LINE_HEIGHT),
                    };
                    (
                        canvas::event::Status::Captured,
                        Some((self.map_msg)(EditorCanvasAction::ScrollDelta {
                            lines_y: dy,
                            cols_x: dx,
                        })),
                    )
                }
                _ => (canvas::event::Status::Ignored, None),
            },
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modifiers,
                text,
                ..
            }) => {
                if !self.inner.focused {
                    return (canvas::event::Status::Ignored, None);
                }

                let ctrl = modifiers.command() || modifiers.control();
                let shift = modifiers.shift();
                let alt = modifiers.alt();
                let popup_open = self.inner.doc.is_completion_visible();

                // Ctrl+Space triggers dedicated IDTM Autocomplete explicitly
                if ctrl
                    && matches!(
                        key.as_ref(),
                        keyboard::Key::Named(keyboard::key::Named::Space)
                            | keyboard::Key::Character(" ")
                    )
                {
                    return (
                        canvas::event::Status::Captured,
                        Some((self.map_msg)(EditorCanvasAction::TriggerAutocomplete)),
                    );
                }

                // Autocomplete navigation intercepts
                if popup_open {
                    match key.as_ref() {
                        keyboard::Key::Named(keyboard::key::Named::ArrowDown) => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::AutocompleteNext)),
                            );
                        }
                        keyboard::Key::Named(keyboard::key::Named::ArrowUp) => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::AutocompletePrev)),
                            );
                        }
                        keyboard::Key::Named(keyboard::key::Named::Tab)
                        | keyboard::Key::Named(keyboard::key::Named::Enter) => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::AutocompleteAccept(None))),
                            );
                        }
                        keyboard::Key::Named(keyboard::key::Named::Escape) => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::DismissAutocomplete)),
                            );
                        }
                        _ => {}
                    }
                }

                // Ctrl shortcuts inside editor
                if ctrl {
                    match key.as_ref() {
                        keyboard::Key::Character("a") | keyboard::Key::Character("A") => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::SelectAll)),
                            );
                        }
                        keyboard::Key::Character("c") | keyboard::Key::Character("C") => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::Copy)),
                            );
                        }
                        keyboard::Key::Character("x") | keyboard::Key::Character("X") => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::Cut)),
                            );
                        }
                        keyboard::Key::Character("v") | keyboard::Key::Character("V") => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::Paste)),
                            );
                        }
                        keyboard::Key::Character("z") | keyboard::Key::Character("Z") => {
                            let act = if shift {
                                EditorCanvasAction::Redo
                            } else {
                                EditorCanvasAction::Undo
                            };
                            return (canvas::event::Status::Captured, Some((self.map_msg)(act)));
                        }
                        keyboard::Key::Character("y") | keyboard::Key::Character("Y") => {
                            return (
                                canvas::event::Status::Captured,
                                Some((self.map_msg)(EditorCanvasAction::Redo)),
                            );
                        }
                        _ => return (canvas::event::Status::Ignored, None),
                    }
                }

                // Navigation & editing keys
                match key.as_ref() {
                    keyboard::Key::Named(keyboard::key::Named::ArrowLeft) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::MoveLeft(shift))),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::ArrowRight) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::MoveRight(shift))),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::ArrowUp) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::MoveUp(shift))),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::ArrowDown) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::MoveDown(shift))),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::Home) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::MoveHome(shift))),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::End) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::MoveEnd(shift))),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::Backspace) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::Backspace {
                                peel_tehta_only: alt,
                            })),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::Delete) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::DeleteForward)),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::Enter) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::InsertNewline)),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::Tab) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::InsertText(
                                "  ".to_string(),
                            ))),
                        );
                    }
                    keyboard::Key::Named(keyboard::key::Named::Space) => {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::InsertText(
                                " ".to_string(),
                            ))),
                        );
                    }
                    _ => {}
                }

                // Printable text input (Unicode Tengwar direct IME OR ASCII autocomplete triggers)
                if let Some(txt) = text {
                    let filtered: String = txt.chars().filter(|c| !c.is_control()).collect();
                    if !filtered.is_empty() {
                        return (
                            canvas::event::Status::Captured,
                            Some((self.map_msg)(EditorCanvasAction::InsertText(filtered))),
                        );
                    }
                }

                (canvas::event::Status::Ignored, None)
            }
            _ => (canvas::event::Status::Ignored, None),
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());

        // Editor & line-number gutter backgrounds
        // Transparent: the stained parchment sheet beneath is the editor surface.
        frame.fill_rectangle(
            Point::ORIGIN,
            Size::new(GUTTER_WIDTH, bounds.height),
            BG_GUTTER,
        );
        // Manuscript double-ruled margin (faint rubrication + parchment rule)
        frame.stroke(
            &Path::line(
                Point::new(GUTTER_WIDTH - 3.0, 0.0),
                Point::new(GUTTER_WIDTH - 3.0, bounds.height),
            ),
            Stroke::default()
                .with_color(Color::from_rgba(
                    RULE_CRIMSON.r,
                    RULE_CRIMSON.g,
                    RULE_CRIMSON.b,
                    0.32,
                ))
                .with_width(1.0),
        );
        frame.stroke(
            &Path::line(
                Point::new(GUTTER_WIDTH, 0.0),
                Point::new(GUTTER_WIDTH, bounds.height),
            ),
            Stroke::default().with_color(BORDER_SUBTLE).with_width(1.0),
        );

        let grid = self.inner.doc.grid();
        let (cursor_line, cursor_col) = self.inner.doc.cursor_line_col_0based();
        let selection = self.inner.doc.selection_range();

        let active_vm_ip = self
            .inner
            .vm
            .and_then(|vm| vm.current_instruction().map(|ins| ins.index));
        let runtime_slots: Option<&[RuntimeInstruction]> =
            self.inner.vm.map(VirtualMachine::instructions);

        let max_visible_lines = ((bounds.height - TOP_PAD) / LINE_HEIGHT).ceil() as usize + 1;
        let max_visible_cols =
            ((bounds.width - GUTTER_WIDTH - LEFT_CODE_PAD) / CELL_WIDTH).ceil() as usize + 1;

        for (rel_row, line) in grid
            .lines
            .iter()
            .skip(self.inner.scroll_line)
            .take(max_visible_lines)
            .enumerate()
        {
            let y = TOP_PAD + rel_row as f32 * LINE_HEIGHT;

            // Faint ruled vellum baseline per row
            frame.stroke(
                &Path::line(
                    Point::new(GUTTER_WIDTH + 4.0, y + LINE_HEIGHT - 1.0),
                    Point::new(bounds.width - 8.0, y + LINE_HEIGHT - 1.0),
                ),
                Stroke::default()
                    .with_color(Color::from_rgba(0.62, 0.48, 0.28, 0.14))
                    .with_width(0.8),
            );

            // Highlight active cursor line
            if line.line_idx == cursor_line {
                frame.fill_rectangle(
                    Point::new(GUTTER_WIDTH + 1.0, y),
                    Size::new((bounds.width - GUTTER_WIDTH - 1.0).max(0.0), LINE_HEIGHT),
                    BG_ACTIVE_LINE,
                );
            }

            // Line number in gutter
            frame.fill_text(canvas::Text {
                content: format!("{}", line.line_idx + 1),
                position: Point::new(GUTTER_WIDTH - 10.0, y + LINE_HEIGHT * 0.5),
                color: if line.line_idx == cursor_line {
                    ACCENT_GOLD
                } else {
                    TEXT_DIM
                },
                size: Pixels(13.0),
                font: Font::MONOSPACE,
                horizontal_alignment: Horizontal::Right,
                vertical_alignment: Vertical::Center,
                ..canvas::Text::default()
            });

            // Cells on this line
            for cell in line
                .cells
                .iter()
                .skip(self.inner.scroll_col)
                .take(max_visible_cols)
            {
                let rel_col = cell.col_idx - self.inner.scroll_col;
                let cell_x = GUTTER_WIDTH + LEFT_CODE_PAD + rel_col as f32 * CELL_WIDTH;

                // Selection highlight
                if let Some((sel_s, sel_e)) = selection
                    && cell.byte_start < sel_e
                    && cell.byte_end > sel_s
                {
                    frame.fill_rectangle(
                        Point::new(cell_x, y + 2.0),
                        Size::new(CELL_WIDTH, LINE_HEIGHT - 4.0),
                        BG_SELECTION,
                    );
                }

                // Search match highlight
                if self
                    .inner
                    .search_highlights
                    .iter()
                    .any(|m| cell.byte_start >= m.byte_start && cell.byte_end <= m.byte_end)
                {
                    frame.fill_rectangle(
                        Point::new(cell_x + 1.0, y + 4.0),
                        Size::new(CELL_WIDTH - 2.0, LINE_HEIGHT - 8.0),
                        Color::from_rgba(0.110, 0.396, 0.412, 0.18),
                    );
                }

                // Active VM Instruction Pointer frame
                if let (Some(ip), Some(ins_idx)) = (active_vm_ip, cell.instruction_index)
                    && ip == ins_idx
                {
                    let rect = Path::rectangle(
                        Point::new(cell_x + 1.0, y + 2.0),
                        Size::new(CELL_WIDTH - 2.0, LINE_HEIGHT - 4.0),
                    );
                    frame.fill(&rect, BG_IP_HIGHLIGHT);
                    frame.stroke(
                        &rect,
                        Stroke::default().with_color(ACCENT_GOLD).with_width(1.5),
                    );
                }

                // Check if runtime Entropy mutated this slot inside the VM!
                let mutated_slot = cell
                    .instruction_index
                    .and_then(|idx| runtime_slots.and_then(|slots| slots.get(idx)))
                    .filter(|slot| slot.is_mutated());

                // Render cell glyph
                match &cell.kind {
                    VisualCellKind::Tengwa { instruction, .. } => {
                        let cat = instruction.category();
                        let glyph_color = syntax_color(cat);

                        frame.fill_text(canvas::Text {
                            content: cell.text.clone(),
                            position: Point::new(cell_x + CELL_WIDTH * 0.5, y + LINE_HEIGHT * 0.56),
                            color: glyph_color,
                            size: Pixels(27.0),
                            font: TENGWAR_FONT,
                            horizontal_alignment: Horizontal::Center,
                            vertical_alignment: Vertical::Center,
                            shaping: Shaping::Advanced,
                            ..canvas::Text::default()
                        });

                        // Subtle category bar beneath active (non-NOP) instructions
                        if cat != InstructionCategory::Commentary {
                            frame.fill_rectangle(
                                Point::new(cell_x + 5.0, y + LINE_HEIGHT - 4.0),
                                Size::new(CELL_WIDTH - 10.0, 2.0),
                                Color {
                                    a: 0.45,
                                    ..glyph_color
                                },
                            );
                        }

                        // Live Entropy Meltdown indicator dot + mutated mnemonic tag
                        if let Some(slot) = mutated_slot {
                            frame.fill_rectangle(
                                Point::new(cell_x + 2.0, y + 3.0),
                                Size::new(CELL_WIDTH - 4.0, 11.0),
                                Color::from_rgba(0.914, 0.455, 0.345, 0.22),
                            );
                            frame.fill_text(canvas::Text {
                                content: format!("⚡{}", slot.current_kind.mnemonic()),
                                position: Point::new(cell_x + CELL_WIDTH * 0.5, y + 8.5),
                                color: MUTATION_EMBER,
                                size: Pixels(8.5),
                                font: Font::MONOSPACE,
                                horizontal_alignment: Horizontal::Center,
                                vertical_alignment: Vertical::Center,
                                ..canvas::Text::default()
                            });
                        }
                    }
                    VisualCellKind::OrphanTehta => {
                        frame.fill_text(canvas::Text {
                            content: format!("\u{E02E}{}", cell.text),
                            position: Point::new(cell_x + CELL_WIDTH * 0.5, y + LINE_HEIGHT * 0.56),
                            color: STATUS_WARN,
                            size: Pixels(25.0),
                            font: TENGWAR_FONT,
                            horizontal_alignment: Horizontal::Center,
                            vertical_alignment: Vertical::Center,
                            shaping: Shaping::Advanced,
                            ..canvas::Text::default()
                        });
                    }
                    VisualCellKind::TengwarPunctuation(_) => {
                        frame.fill_text(canvas::Text {
                            content: cell.text.clone(),
                            position: Point::new(cell_x + CELL_WIDTH * 0.5, y + LINE_HEIGHT * 0.56),
                            color: TEXT_DIM,
                            size: Pixels(24.0),
                            font: TENGWAR_FONT,
                            horizontal_alignment: Horizontal::Center,
                            vertical_alignment: Vertical::Center,
                            shaping: Shaping::Advanced,
                            ..canvas::Text::default()
                        });
                    }
                    VisualCellKind::AsciiTrigger(ch) => {
                        // Active ASCII autocomplete chord (`/int+`, `tinco:out`, `@elen`)
                        frame.fill_rectangle(
                            Point::new(cell_x + 1.0, y + 7.0),
                            Size::new(CELL_WIDTH - 2.0, LINE_HEIGHT - 14.0),
                            BG_CARD,
                        );
                        frame.fill_text(canvas::Text {
                            content: ch.to_string(),
                            position: Point::new(cell_x + CELL_WIDTH * 0.5, y + LINE_HEIGHT * 0.5),
                            color: ACCENT_GOLD,
                            size: Pixels(16.0),
                            font: Font::MONOSPACE,
                            horizontal_alignment: Horizontal::Center,
                            vertical_alignment: Vertical::Center,
                            ..canvas::Text::default()
                        });
                    }
                    VisualCellKind::Whitespace(_) => {}
                }

                // Diagnostic underline if a warning/error covers this cell
                for diag in &grid.parsed.diagnostics {
                    if diag.severity != DiagnosticSeverity::Info
                        && cell.byte_start < diag.span.byte_end
                        && cell.byte_end > diag.span.byte_start
                    {
                        let col = if diag.severity == DiagnosticSeverity::Error {
                            STATUS_ERR
                        } else {
                            STATUS_WARN
                        };
                        frame.stroke(
                            &Path::line(
                                Point::new(cell_x + 2.0, y + LINE_HEIGHT - 2.0),
                                Point::new(cell_x + CELL_WIDTH - 2.0, y + LINE_HEIGHT - 2.0),
                            ),
                            Stroke::default().with_color(col).with_width(2.0),
                        );
                    }
                }
            }

            // Caret on cursor line
            if self.inner.focused
                && self.inner.cursor_visible
                && line.line_idx == cursor_line
                && cursor_col >= self.inner.scroll_col
            {
                let caret_rel_col = cursor_col - self.inner.scroll_col;
                let caret_x = GUTTER_WIDTH + LEFT_CODE_PAD + caret_rel_col as f32 * CELL_WIDTH;
                if caret_x < bounds.width - 2.0 {
                    frame.fill_rectangle(
                        Point::new(caret_x, y + 5.0),
                        Size::new(2.0, LINE_HEIGHT - 10.0),
                        ACCENT_GOLD,
                    );
                }
            }
        }

        // Empty-document onboarding watermark
        if self.inner.doc.text().is_empty() {
            frame.fill_text(canvas::Text {
                content: "Click a Tengwar symbol on the left, or type /cmd (e.g. /int+, /loop-pair), tinco:out, or @elen"
                    .to_string(),
                position: Point::new(GUTTER_WIDTH + LEFT_CODE_PAD + 6.0, TOP_PAD + LINE_HEIGHT * 0.5),
                color: TEXT_DIM,
                size: Pixels(13.5),
                font: Font::DEFAULT,
                horizontal_alignment: Horizontal::Left,
                vertical_alignment: Vertical::Center,
                ..canvas::Text::default()
            });
        }

        // Focus border accent
        if self.inner.focused {
            // Scribe's corner brackets instead of a box.
            let (w, h, k) = (bounds.width - 1.0, bounds.height - 1.0, 16.0);
            let corners = Path::new(|b| {
                for (x, y, dx, dy) in [
                    (1.0, 1.0, 1.0, 1.0),
                    (w, 1.0, -1.0, 1.0),
                    (1.0, h, 1.0, -1.0),
                    (w, h, -1.0, -1.0),
                ] {
                    b.move_to(Point::new(x + dx * k, y));
                    b.line_to(Point::new(x, y));
                    b.line_to(Point::new(x, y + dy * k));
                }
            });
            frame.stroke(
                &corners,
                Stroke::default()
                    .with_color(Color {
                        a: 0.55,
                        ..RULE_CRIMSON
                    })
                    .with_width(1.6),
            );
        }

        // Floating Dedicated Autocomplete Overlay
        if let Some(popup) = self.inner.popup_rect(bounds) {
            self.draw_autocomplete_popup(&mut frame, popup);
        }
        // Popup burns in from motes, or bursts into ash where it stood.
        if let Some(fx) = self.inner.popup_fx {
            let area = self.inner.anchored_popup_rect(bounds, fx.anchor);
            crate::scroll::draw_veil(&mut frame, area, fx.reveal, fx.appearing, 909, fx.appearing);
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if let Some(pos) = cursor.position_in(bounds) {
            if let Some(popup) = self.inner.popup_rect(bounds)
                && popup.contains(pos)
            {
                return mouse::Interaction::Pointer;
            }
            if pos.x > GUTTER_WIDTH {
                return mouse::Interaction::Text;
            }
        }
        mouse::Interaction::default()
    }
}

impl<'a, Message> MappedEditorProgram<'a, Message> {
    fn draw_autocomplete_popup(&self, frame: &mut Frame, popup: Rectangle) {
        let bg_path = Path::rectangle(popup.position(), popup.size());
        frame.fill(&bg_path, BG_PANEL);
        frame.stroke(
            &bg_path,
            Stroke::default().with_color(ACCENT_BRONZE).with_width(1.2),
        );

        // Header bar
        frame.fill_rectangle(
            popup.position(),
            Size::new(popup.width, POPUP_HEADER_HEIGHT),
            BG_CARD,
        );
        let resp = self.inner.doc.completions();
        let header_title = if resp.trigger_prefix.is_empty() {
            format!(
                "IDTM Autocomplete · Loop Depth {} · Tab/Enter to insert",
                resp.context.open_loop_depth
            )
        } else {
            format!(
                "IDTM Autocomplete \"{}\" · Tab/Enter to insert · Esc dismiss",
                resp.trigger_prefix
            )
        };
        frame.fill_text(canvas::Text {
            content: header_title,
            position: Point::new(popup.x + 10.0, popup.y + POPUP_HEADER_HEIGHT * 0.5),
            color: ACCENT_GOLD,
            size: Pixels(11.5),
            font: Font::MONOSPACE,
            horizontal_alignment: Horizontal::Left,
            vertical_alignment: Vertical::Center,
            ..canvas::Text::default()
        });

        let visible_rows = resp.items.len().min(POPUP_MAX_VISIBLE);
        let selected = self.inner.doc.selected_completion_index();
        let window_start = selected.saturating_sub(visible_rows - 1);

        for (row_offset, item) in resp
            .items
            .iter()
            .enumerate()
            .skip(window_start)
            .take(visible_rows)
        {
            let vis_row = row_offset - window_start;
            let row_y = popup.y + POPUP_HEADER_HEIGHT + 2.0 + vis_row as f32 * POPUP_ROW_HEIGHT;
            let is_sel = row_offset == selected;

            if is_sel {
                frame.fill_rectangle(
                    Point::new(popup.x + 2.0, row_y),
                    Size::new(popup.width - 4.0, POPUP_ROW_HEIGHT),
                    BG_HOVER,
                );
                frame.fill_rectangle(
                    Point::new(popup.x + 2.0, row_y + 3.0),
                    Size::new(3.0, POPUP_ROW_HEIGHT - 6.0),
                    ACCENT_GOLD,
                );
            }

            // Prominent Tengwar glyph preview
            frame.fill_text(canvas::Text {
                content: item.glyph_preview.clone(),
                position: Point::new(popup.x + 28.0, row_y + POPUP_ROW_HEIGHT * 0.55),
                color: ACCENT_GOLD,
                size: Pixels(22.0),
                font: TENGWAR_FONT,
                horizontal_alignment: Horizontal::Center,
                vertical_alignment: Vertical::Center,
                shaping: Shaping::Advanced,
                ..canvas::Text::default()
            });

            // Kind badge
            frame.fill_text(canvas::Text {
                content: format!("[{}]", item.kind.badge()),
                position: Point::new(popup.x + 56.0, row_y + 11.0),
                color: STATUS_OK,
                size: Pixels(10.0),
                font: Font::MONOSPACE,
                horizontal_alignment: Horizontal::Left,
                vertical_alignment: Vertical::Center,
                ..canvas::Text::default()
            });

            // Primary label
            frame.fill_text(canvas::Text {
                content: truncate_chars(&item.label, 48),
                position: Point::new(popup.x + 106.0, row_y + 11.0),
                color: if is_sel { TEXT_PRIMARY } else { TEXT_SECONDARY },
                size: Pixels(12.5),
                font: Font::DEFAULT,
                horizontal_alignment: Horizontal::Left,
                vertical_alignment: Vertical::Center,
                ..canvas::Text::default()
            });

            // Secondary detail
            frame.fill_text(canvas::Text {
                content: truncate_chars(&item.detail, 64),
                position: Point::new(popup.x + 56.0, row_y + 26.0),
                color: TEXT_DIM,
                size: Pixels(10.5),
                font: Font::MONOSPACE,
                horizontal_alignment: Horizontal::Left,
                vertical_alignment: Vertical::Center,
                ..canvas::Text::default()
            });
        }
    }
}

/// 2D Plane Slice Visualiser for IDTM's Infinite-Dimensional Memory Tensor.
pub struct TensorSliceCanvas<'a> {
    pub vm: Option<&'a VirtualMachine>,
    pub dim_x: i128,
    pub dim_y: i128,
}

impl<'a> TensorSliceCanvas<'a> {
    pub fn view<Message: 'a>(self) -> Element<'a, Message> {
        Canvas::new(self)
            .width(Length::Fill)
            .height(Length::Fixed(186.0))
            .into()
    }
}

impl<'a, Message> canvas::Program<Message> for TensorSliceCanvas<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), BG_EDITOR);
        frame.stroke(
            &Path::rectangle(Point::ORIGIN, bounds.size()),
            Stroke::default().with_color(BORDER_SUBTLE).with_width(1.0),
        );

        let cols = 7i128;
        let rows = 4i128;
        let pad_x = 28.0;
        let pad_y = 22.0;
        let cell_w = ((bounds.width - pad_x - 8.0) / cols as f32).max(24.0);
        let cell_h = ((bounds.height - pad_y - 8.0) / rows as f32).max(24.0);

        let (ptr_x, ptr_y, active_dim) = match self.vm {
            Some(vm) => (
                vm.pointer().coord().get(self.dim_x),
                vm.pointer().coord().get(self.dim_y),
                vm.pointer().active_dimension(),
            ),
            None => (0, 0, 0),
        };

        let start_x = (ptr_x - cols / 2).max(0);
        let start_y = (ptr_y - rows / 2).max(0);

        // Axis labels
        frame.fill_text(canvas::Text {
            content: format!(
                "Plane (d{} × d{}) · Active Axis: d{}",
                self.dim_x, self.dim_y, active_dim
            ),
            position: Point::new(8.0, 10.0),
            color: ACCENT_GOLD,
            size: Pixels(10.5),
            font: Font::MONOSPACE,
            horizontal_alignment: Horizontal::Left,
            vertical_alignment: Vertical::Center,
            ..canvas::Text::default()
        });

        for r in 0..rows {
            let cy = start_y + r;
            let py = pad_y + r as f32 * cell_h;

            frame.fill_text(canvas::Text {
                content: format!("{cy}"),
                position: Point::new(pad_x - 6.0, py + cell_h * 0.5),
                color: TEXT_DIM,
                size: Pixels(10.0),
                font: Font::MONOSPACE,
                horizontal_alignment: Horizontal::Right,
                vertical_alignment: Vertical::Center,
                ..canvas::Text::default()
            });

            for c in 0..cols {
                let cx = start_x + c;
                let px = pad_x + c as f32 * cell_w;

                let is_ptr = cx == ptr_x && cy == ptr_y && self.dim_x != self.dim_y
                    || (self.dim_x == self.dim_y && cx == ptr_x && r == 0);

                let cell_val = self.vm.map(|vm| {
                    let mut probe = vm.pointer().coord().clone();
                    probe.set(self.dim_x, cx);
                    if self.dim_y != self.dim_x {
                        probe.set(self.dim_y, cy);
                    }
                    vm.memory().read(&probe)
                });

                let rect = Path::rectangle(
                    Point::new(px + 1.0, py + 1.0),
                    Size::new(cell_w - 2.0, cell_h - 2.0),
                );

                let fill_col = if is_ptr {
                    BG_IP_HIGHLIGHT
                } else if let Some(cv) = cell_val
                    && !cv.is_default_zero()
                {
                    if cv.char_value().is_empty() {
                        Color::from_rgba(0.855, 0.557, 0.431, 0.16)
                    } else {
                        Color::from_rgba(0.725, 0.588, 0.851, 0.18)
                    }
                } else {
                    BG_PANEL
                };

                frame.fill(&rect, fill_col);
                frame.stroke(
                    &rect,
                    Stroke::default()
                        .with_color(if is_ptr { ACCENT_GOLD } else { BORDER_SUBTLE })
                        .with_width(if is_ptr { 1.5 } else { 1.0 }),
                );

                // Coordinate header inside cell
                frame.fill_text(canvas::Text {
                    content: format!("{cx},{cy}"),
                    position: Point::new(px + 4.0, py + 8.0),
                    color: TEXT_DIM,
                    size: Pixels(8.5),
                    font: Font::MONOSPACE,
                    horizontal_alignment: Horizontal::Left,
                    vertical_alignment: Vertical::Center,
                    ..canvas::Text::default()
                });

                let label = match cell_val {
                    Some(cv) => match cv.char_value().as_char() {
                        Some(' ') => "'␣'".to_string(),
                        Some(ch) => format!("'{ch}'"),
                        None => format!("{}", cv.int_value()),
                    },
                    None => "0".to_string(),
                };

                let text_col = if is_ptr {
                    ACCENT_GOLD
                } else if cell_val.is_some_and(|cv| !cv.is_default_zero()) {
                    TEXT_PRIMARY
                } else {
                    TEXT_DIM
                };

                frame.fill_text(canvas::Text {
                    content: truncate_chars(&label, 6),
                    position: Point::new(px + cell_w * 0.5, py + cell_h * 0.60),
                    color: text_col,
                    size: Pixels(11.5),
                    font: Font::MONOSPACE,
                    horizontal_alignment: Horizontal::Center,
                    vertical_alignment: Vertical::Center,
                    ..canvas::Text::default()
                });
            }
        }

        vec![frame.into_geometry()]
    }
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Delicate horizontal manuscript divider: fine sepia rules with a centered rubric-crimson diamond.
pub struct ManuscriptRuleCanvas;

impl ManuscriptRuleCanvas {
    pub fn view<'a, M: 'a>() -> Element<'a, M> {
        Canvas::new(Self)
            .width(Length::Fill)
            .height(Length::Fixed(14.0))
            .into()
    }
}

impl<M> canvas::Program<M> for ManuscriptRuleCanvas {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let w = bounds.width;
        let cy = bounds.height * 0.5;
        let pad = 20.0;
        let mid = w * 0.5;
        let gap = 14.0;

        // Tapered quill strokes: thick near the fleuron, hairline at the ends.
        let ink = Color::from_rgba(0.36, 0.22, 0.09, 0.70);
        let taper = |from: f32, to: f32| {
            Path::new(|b| {
                b.move_to(Point::new(from, cy));
                b.line_to(Point::new(to, cy - 1.1));
                b.line_to(Point::new(to, cy + 1.1));
                b.close();
            })
        };
        if w > pad * 2.0 + gap * 4.0 {
            frame.fill(&taper(pad, mid - gap - 8.0), ink);
            frame.fill(&taper(w - pad, mid + gap + 8.0), ink);
            // faint second rule, like a scribe's double line
            let faint = Color::from_rgba(0.36, 0.22, 0.09, 0.22);
            frame.with_save(|f| {
                f.translate(iced::Vector::new(0.0, 3.5));
                f.fill(&taper(pad + 60.0, mid - gap - 20.0), faint);
                f.fill(&taper(w - pad - 60.0, mid + gap + 20.0), faint);
            });
        }

        // Fleuron: crimson lozenge flanked by gilt pips.
        let r = 4.5;
        let diamond = Path::new(|b| {
            b.move_to(Point::new(mid, cy - r));
            b.line_to(Point::new(mid + r * 1.4, cy));
            b.line_to(Point::new(mid, cy + r));
            b.line_to(Point::new(mid - r * 1.4, cy));
            b.close();
        });
        frame.fill(&diamond, RULE_CRIMSON);
        for dx in [-gap, gap] {
            frame.fill(&Path::circle(Point::new(mid + dx, cy), 1.8), ACCENT_GOLD);
        }
        let _ = BORDER_BRONZE;

        vec![frame.into_geometry()]
    }
}
