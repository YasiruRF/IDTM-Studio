#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod editor_canvas;
mod examples;
mod project;
mod scroll;
mod theme;

use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::text::Shaping;
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Font, Length, Subscription, Task, Theme, keyboard, time, window};
use idtm_core::{
    DiagnosticSeverity, InstructionCategory, InstructionKind, SHORT_CARRIER, TENGWAR_LETTERS,
    TehtaKind, TengwaSeries, lookup_tengwa,
};
use idtm_editor::{
    EditorDocument, FindQuery, SearchMatch, replace_instruction_preserving_carriers,
};
use idtm_vm::{BoundsPolicy, EntropyMode, VirtualMachine, VmConfig, VmStatus};

use crate::editor_canvas::{
    EditorCanvasAction, ManuscriptRuleCanvas, TengwarEditorCanvas, TensorSliceCanvas,
};
use crate::editor_canvas::{PopupAnchor, PopupFx};
use crate::examples::{VerifiedExample, verified_examples};
use crate::project::{
    ProjectManifest, RecentProjectsStore, read_idtm_file, scan_workspace_idtm_files,
    write_idtm_file,
};
use crate::scroll::{Fade, ROLLER_BAND, ScrollFrame, Veil, ease_in_out, ease_out_cubic};
use crate::theme::{
    ACCENT_BRONZE, ACCENT_GOLD, ACCENT_WAX, ALCARIN_BOLD_BYTES, ALCARIN_REGULAR_BYTES, BODY_FONT,
    BORDER_SUBTLE, DISPLAY_FONT, ITALIC_FONT, MUTATION_EMBER, STATUS_ERR, STATUS_OK, STATUS_WARN,
    TENGWAR_FONT, TEXT_DIM, TEXT_PRIMARY, TEXT_SECONDARY, bronze_button, card_container,
    dark_text_input, header_container, highlighted_card_container, ink_link_button, knob_button,
    panel_container, parchment_theme, scroll_sheet_container, status_bar_container, subtle_button,
    syntax_color, tab_button, window_appearance,
};

fn main() -> iced::Result {
    iced::application(IdtmStudio::title, IdtmStudio::update, IdtmStudio::view)
        .theme(IdtmStudio::theme)
        .font(ALCARIN_REGULAR_BYTES)
        .font(ALCARIN_BOLD_BYTES)
        .subscription(IdtmStudio::subscription)
        .window_size((1360.0, 800.0))
        .position(window::Position::Centered)
        .decorations(false)
        .transparent(true)
        .exit_on_close_request(false)
        .antialiasing(true)
        .default_font(BODY_FONT)
        .style(window_appearance)
        .run_with(IdtmStudio::new)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LeftSidebarTab {
    Instructions,
    TengwarCarriers,
    ProjectExplorer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BottomConsoleTab {
    OutputAndInput,
    ExecutionHistory,
    Diagnostics,
}

#[derive(Debug, Clone)]
enum Message {
    // Editor canvas & autocomplete actions
    Editor(EditorCanvasAction),
    BlinkCursor,

    // File & project management
    NewFile,
    OpenFileDialog,
    OpenFolderDialog,
    OpenPath(PathBuf),
    SaveFile,
    SaveFileAs,
    LoadExample(usize),

    // Left sidebar & Symbol Palette
    SelectLeftTab(LeftSidebarTab),
    FilterInstructionCategory(Option<InstructionCategory>),
    FilterTengwaSeries(Option<TengwaSeries>),
    InsertInstructionFromPalette(InstructionKind),
    AttachOrInsertTehta(Option<TehtaKind>),
    InsertBaseTengwa(char),
    PinDefaultCarrier(char),

    // View toggles & Find / Replace
    ToggleGuide,
    ToggleAdvanced,
    ToggleLeftSidebar,
    ToggleRightInspector,
    ToggleBottomConsole,
    ToggleFindBar,
    FindInputChanged(String),
    ReplaceInputChanged(String),
    SelectInstructionSearchFilter(Option<InstructionKind>),
    FindNext,
    ReplaceNext,
    ReplaceAll,
    ReplaceCarrierPreserving(InstructionKind),

    // Virtual Machine & Execution Visualiser
    VmRun,
    VmPause,
    VmStop,
    VmStep,
    VmReset,
    VmTick,
    CycleBoundsPolicy,
    CycleEntropyMode,
    SeedInputChanged(String),
    ToggleSkipNops,
    ConsoleInputChanged(String),
    SubmitConsoleInput,
    AdjustSliceAxisX(i128),
    AdjustSliceAxisY(i128),

    // Bottom console & diagnostics
    SelectConsoleTab(BottomConsoleTab),
    JumpToByteOffset(usize),

    // Scroll window chrome & animation
    Frame(Instant),
    DragWindow,
    ToggleMaximize,
    MinimizeWindow,
    CloseScroll,
}

struct IdtmStudio {
    doc: EditorDocument,
    editor_focused: bool,
    cursor_blink_on: bool,
    scroll_line: usize,
    scroll_col: usize,

    // Scroll Guide & Simplified vs Advanced mode
    show_guide: bool,
    show_advanced: bool,

    // Left sidebar state
    show_left_sidebar: bool,
    left_tab: LeftSidebarTab,
    palette_category_filter: Option<InstructionCategory>,
    tengwa_series_filter: Option<TengwaSeries>,
    workspace_folder: Option<PathBuf>,
    workspace_files: Vec<PathBuf>,
    recent_store: RecentProjectsStore,
    bundled_examples: Vec<VerifiedExample>,

    // Find & replace bar
    show_find_bar: bool,
    find_text: String,
    replace_text: String,
    find_instruction_filter: Option<InstructionKind>,
    search_matches: Vec<SearchMatch>,

    // Right inspector & Visualiser state
    show_right_inspector: bool,
    vm_config: VmConfig,
    seed_text: String,
    vm: Option<VirtualMachine>,
    vm_auto_running: bool,
    slice_dim_x: i128,
    slice_dim_y: i128,

    // Bottom console state
    show_bottom_console: bool,
    console_tab: BottomConsoleTab,
    console_input_text: String,
    status_banner: String,

    // Scroll animation timeline
    now: Instant,
    /// Set on the first rendered frame, so slow startup never eats the unroll.
    opened_at: Option<Instant>,
    closing_at: Option<Instant>,
    close_sent: bool,
    /// Settled layout; with a morph running it is the layout being left.
    layout: SheetLayout,
    morph: Option<(SheetLayout, Instant)>,
    /// A document swap waiting for the old text to crumble, then its re-ink start.
    pending_swap: Option<(Message, Instant)>,
    swap_in: Option<Instant>,
    popup_fade: Fade,
    popup_anchor: PopupAnchor,
}

/// What is laid out on the sheet. Changes morph in two phases: whatever will
/// move crumbles where it stands, the layout switches, then it re-inks in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SheetLayout {
    guide: bool,
    drawer: bool,
    inspector: bool,
    console: bool,
    find: bool,
    advanced: bool,
}

#[derive(Debug, Clone, Copy)]
enum Region {
    Toolbar,
    Guide,
    Drawer,
    Editor,
    Inspector,
    Console,
    Find,
}

impl SheetLayout {
    /// Does `region` change or move between `self` and `to`?
    fn disturbs(&self, to: &Self, region: Region) -> bool {
        let adv = self.advanced != to.advanced;
        let shifted = self.guide != to.guide;
        match region {
            Region::Toolbar => adv,
            Region::Guide => self.guide != to.guide,
            Region::Drawer => self.drawer != to.drawer || (to.drawer && (adv || shifted)),
            Region::Inspector => self.inspector != to.inspector || (to.inspector && shifted),
            Region::Console => self.console != to.console || (to.console && adv),
            Region::Find => self.find != to.find,
            Region::Editor => {
                shifted
                    || self.drawer != to.drawer
                    || self.inspector != to.inspector
                    || self.console != to.console
                    || self.find != to.find
            }
        }
    }
}

// Morph phases (seconds).
const MORPH_OUT: f32 = 0.30;
const MORPH_IN: f32 = 0.50;

// Scroll timeline (seconds).
const UNROLL_DELAY: f32 = 0.25;
const UNROLL_DUR: f32 = 1.25;
const INK_DELAY: f32 = 1.2;
const INK_DUR: f32 = 1.3;
const VANISH_DUR: f32 = 0.8;
const ROLLUP_DUR: f32 = 0.9;

impl IdtmStudio {
    fn new() -> (Self, Task<Message>) {
        let bundled_examples = verified_examples();
        let initial_source = bundled_examples
            .first()
            .map(|ex| ex.source.clone())
            .unwrap_or_default();

        let mut doc = EditorDocument::new(initial_source, None);
        doc.mark_saved();

        let cwd = std::env::current_dir().ok();
        let workspace_files = cwd
            .as_deref()
            .map(scan_workspace_idtm_files)
            .unwrap_or_default();

        let vm_config = VmConfig::default();
        let vm = Some(VirtualMachine::from_parsed(
            doc.grid().parsed.clone(),
            vm_config,
        ));

        let app = Self {
            doc,
            editor_focused: true,
            cursor_blink_on: true,
            scroll_line: 0,
            scroll_col: 0,
            show_guide: true,
            show_advanced: false,
            show_left_sidebar: false,
            left_tab: LeftSidebarTab::Instructions,
            palette_category_filter: None,
            tengwa_series_filter: None,
            workspace_folder: cwd,
            workspace_files,
            recent_store: RecentProjectsStore::load(),
            bundled_examples,
            show_find_bar: false,
            find_text: String::new(),
            replace_text: String::new(),
            find_instruction_filter: None,
            search_matches: Vec::new(),
            show_right_inspector: false,
            vm_config,
            seed_text: "42".to_string(),
            vm,
            vm_auto_running: false,
            slice_dim_x: 0,
            slice_dim_y: 1,
            show_bottom_console: true,
            console_tab: BottomConsoleTab::OutputAndInput,
            console_input_text: String::new(),
            status_banner: "Example 1 loaded. Press Run to see it work.".to_string(),
            now: Instant::now(),
            opened_at: None,
            closing_at: None,
            close_sent: false,
            layout: SheetLayout {
                guide: true,
                drawer: false,
                inspector: false,
                console: true,
                find: false,
                advanced: false,
            },
            morph: None,
            pending_swap: None,
            swap_in: None,
            popup_fade: Fade::new(false, 380),
            popup_anchor: PopupAnchor::default(),
        };

        (app, Task::none())
    }

    fn title(&self) -> String {
        let file_label = self
            .doc
            .file_path()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("untitled.idtm");
        let dirty_mark = if self.doc.is_dirty() {
            " (unsaved)"
        } else {
            ""
        };
        format!("IDTM Studio  ·  {file_label}{dirty_mark}")
    }

    fn theme(&self) -> Theme {
        parchment_theme()
    }

    fn secs_since(&self, t: Instant) -> f32 {
        self.now.saturating_duration_since(t).as_secs_f32()
    }

    /// 0 = rolled shut, 1 = open.
    fn unroll(&self) -> f32 {
        match self.closing_at {
            Some(c) => {
                let t = (self.secs_since(c) - VANISH_DUR) / ROLLUP_DUR;
                1.0 - ease_in_out(t)
            }
            None => self.opened_at.map_or(0.0, |o| {
                ease_out_cubic((self.secs_since(o) - UNROLL_DELAY) / UNROLL_DUR)
            }),
        }
    }

    /// Reveal of the whole inked body, or None while it is not on the sheet.
    fn ink_reveal(&self) -> Option<f32> {
        match self.closing_at {
            Some(c) => {
                let t = self.secs_since(c) / VANISH_DUR;
                (t < 1.0).then_some(1.0 - t)
            }
            None => {
                let t = (self.secs_since(self.opened_at?) - INK_DELAY) / INK_DUR;
                (t >= 0.0).then(|| t.min(1.0))
            }
        }
    }

    fn animating(&self) -> bool {
        let now = self.now;
        self.closing_at.is_some()
            || self
                .opened_at
                .is_none_or(|o| self.secs_since(o) < INK_DELAY + INK_DUR + 0.1)
            || self.morph.is_some()
            || self.pending_swap.is_some()
            || self.swap_in.is_some()
            || self.popup_fade.animating(now)
    }

    fn target_layout(&self) -> SheetLayout {
        SheetLayout {
            guide: self.show_guide,
            drawer: self.show_left_sidebar,
            inspector: self.show_advanced && self.show_right_inspector,
            console: self.show_bottom_console,
            find: self.show_find_bar,
            advanced: self.show_advanced,
        }
    }

    /// The layout actually rendered right now.
    fn applied(&self) -> SheetLayout {
        match self.morph {
            Some((to, start)) if self.secs_since(start) >= MORPH_OUT => to,
            _ => self.layout,
        }
    }

    /// (reveal, appearing) of a region, combining layout morphs and document swaps.
    fn region_veil(&self, region: Region) -> (f32, bool) {
        let mut veil = (1.0, true);
        if let Some((to, start)) = self.morph
            && self.layout.disturbs(&to, region)
        {
            let t = self.secs_since(start);
            veil = if t < MORPH_OUT {
                (1.0 - t / MORPH_OUT, false)
            } else {
                (((t - MORPH_OUT) / MORPH_IN).min(1.0), true)
            };
        }
        if matches!(region, Region::Editor) {
            let swap = if let Some((_, start)) = self.pending_swap {
                Some((1.0 - (self.secs_since(start) / MORPH_OUT).min(1.0), false))
            } else {
                self.swap_in
                    .map(|start| ((self.secs_since(start) / MORPH_IN).min(1.0), true))
            };
            if let Some(sw) = swap
                && sw.0 < veil.0
            {
                veil = sw;
            }
        }
        veil
    }

    fn sync_layout(&mut self) {
        let now = self.now;
        let target = self.target_layout();
        match self.morph {
            None if target != self.layout => self.morph = Some((target, now)),
            Some((to, start)) => {
                let t = self.secs_since(start);
                if t >= MORPH_OUT + MORPH_IN {
                    self.layout = to;
                    self.morph = (target != to).then_some((target, now));
                } else if target != to {
                    if t < MORPH_OUT {
                        self.morph = Some((target, start));
                    } else {
                        // Re-crumble from the current re-ink, no jump.
                        let rev = (t - MORPH_OUT) / MORPH_IN;
                        let back = Duration::from_secs_f32(MORPH_OUT * (1.0 - rev));
                        self.layout = to;
                        self.morph = Some((target, now.checked_sub(back).unwrap_or(now)));
                    }
                }
            }
            None => {}
        }

        if self.swap_in.is_some_and(|s| self.secs_since(s) >= MORPH_IN) {
            self.swap_in = None;
        }

        let anchor = PopupAnchor::of(&self.doc);
        if let Some(a) = anchor {
            self.popup_anchor = a;
        }
        self.popup_fade.set(anchor.is_some(), now);
    }

    fn subscription(&self) -> Subscription<Message> {
        let blink = time::every(Duration::from_millis(530)).map(|_| Message::BlinkCursor);

        let global_keys = keyboard::on_key_press(|key, modifiers| {
            let ctrl = modifiers.command() || modifiers.control();
            if ctrl {
                match key.as_ref() {
                    keyboard::Key::Character("s") | keyboard::Key::Character("S") => {
                        if modifiers.shift() {
                            return Some(Message::SaveFileAs);
                        }
                        return Some(Message::SaveFile);
                    }
                    keyboard::Key::Character("o") | keyboard::Key::Character("O") => {
                        return Some(Message::OpenFileDialog);
                    }
                    keyboard::Key::Character("n") | keyboard::Key::Character("N") => {
                        return Some(Message::NewFile);
                    }
                    keyboard::Key::Character("f") | keyboard::Key::Character("F") => {
                        return Some(Message::ToggleFindBar);
                    }
                    _ => {}
                }
            }
            match key.as_ref() {
                keyboard::Key::Named(keyboard::key::Named::F5) => Some(Message::VmRun),
                keyboard::Key::Named(keyboard::key::Named::F10) => Some(Message::VmStep),
                _ => None,
            }
        });

        let mut subs = vec![
            blink,
            global_keys,
            window::close_requests().map(|_| Message::CloseScroll),
        ];
        if self.vm_auto_running {
            subs.push(time::every(Duration::from_millis(24)).map(|_| Message::VmTick));
        }
        if self.animating() {
            subs.push(window::frames().map(Message::Frame));
        }
        Subscription::batch(subs)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        self.now = match message {
            Message::Frame(t) => t,
            _ => Instant::now(),
        };
        // Document swaps wait for the old text to crumble away first.
        let task = match message {
            Message::NewFile | Message::LoadExample(_) | Message::OpenPath(_)
                if self.pending_swap.is_none() && self.ink_reveal() == Some(1.0) =>
            {
                self.pending_swap = Some((message, self.now));
                Task::none()
            }
            Message::Frame(_) => {
                let mut task = self.update_inner(message);
                if self
                    .pending_swap
                    .as_ref()
                    .is_some_and(|(_, s)| self.secs_since(*s) >= MORPH_OUT)
                {
                    let (msg, _) = self.pending_swap.take().expect("checked");
                    self.swap_in = Some(self.now);
                    task = Task::batch([task, self.update_inner(msg)]);
                }
                task
            }
            other => self.update_inner(other),
        };
        self.sync_layout();
        task
    }

    fn update_inner(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Frame(t) => {
                self.opened_at.get_or_insert(t);
                let done = self
                    .closing_at
                    .is_some_and(|c| self.secs_since(c) > VANISH_DUR + ROLLUP_DUR + 0.1);
                if done && !self.close_sent {
                    self.close_sent = true;
                    return window::get_latest().and_then(window::close);
                }
            }
            Message::DragWindow => return window::get_latest().and_then(window::drag),
            Message::ToggleMaximize => {
                return window::get_latest().and_then(window::toggle_maximize);
            }
            Message::MinimizeWindow => {
                return window::get_latest().and_then(|id| window::minimize(id, true));
            }
            Message::CloseScroll => {
                if self.closing_at.is_none() {
                    self.closing_at = Some(self.now);
                }
            }
            Message::BlinkCursor => {
                self.cursor_blink_on = !self.cursor_blink_on;
            }
            Message::Editor(action) => {
                self.handle_editor_action(action);
            }

            // --- File & Project Actions ---
            Message::NewFile => {
                self.vm_auto_running = false;
                self.doc.set_content(String::new(), None);
                self.doc.mark_saved();
                self.scroll_line = 0;
                self.scroll_col = 0;
                self.editor_focused = true;
                self.rebuild_vm_from_document();
                self.status_banner = "Created new empty .idtm buffer".to_string();
            }
            Message::OpenFileDialog => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("IDTM Tengwar Source", &["idtm", "txt"])
                    .pick_file()
                {
                    return Task::done(Message::OpenPath(path));
                }
            }
            Message::OpenFolderDialog => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.workspace_files = scan_workspace_idtm_files(&folder);
                    self.recent_store.record_folder(folder.clone());
                    if let Some(manifest) = ProjectManifest::load_from_dir(&folder) {
                        self.vm_config.max_steps = manifest.max_steps;
                        let entry_path = folder.join(&manifest.entry);
                        if entry_path.exists() {
                            self.open_file_path(entry_path);
                        }
                        self.status_banner = format!(
                            "Opened project '{}' ({} .idtm files, max_steps={})",
                            manifest.name,
                            self.workspace_files.len(),
                            manifest.max_steps
                        );
                    } else {
                        self.status_banner = format!(
                            "Opened workspace '{}' ({} .idtm files)",
                            folder.display(),
                            self.workspace_files.len()
                        );
                    }
                    self.workspace_folder = Some(folder);
                    self.left_tab = LeftSidebarTab::ProjectExplorer;
                }
            }
            Message::OpenPath(path) => {
                self.open_file_path(path);
            }
            Message::SaveFile => {
                if let Some(existing) = self.doc.file_path().cloned() {
                    self.save_to_path(existing);
                } else {
                    return self.update(Message::SaveFileAs);
                }
            }
            Message::SaveFileAs => {
                if let Some(mut path) = rfd::FileDialog::new()
                    .add_filter("IDTM Tengwar Source", &["idtm"])
                    .set_file_name("program.idtm")
                    .save_file()
                {
                    if path.extension().is_none() {
                        path.set_extension("idtm");
                    }
                    self.save_to_path(path);
                }
            }
            Message::LoadExample(idx) => {
                if let Some(example) = self.bundled_examples.get(idx).cloned() {
                    self.vm_auto_running = false;
                    self.doc.set_content(example.source, None);
                    self.doc.mark_saved();
                    self.scroll_line = 0;
                    self.scroll_col = 0;
                    self.editor_focused = true;
                    self.rebuild_vm_from_document();
                    self.status_banner = format!(
                        "Loaded {} ({}): {}",
                        example.title, example.slug, example.expected_behavior
                    );
                }
            }

            // --- Left Sidebar & Palette ---
            Message::SelectLeftTab(tab) => {
                self.left_tab = tab;
            }
            Message::FilterInstructionCategory(cat) => {
                self.palette_category_filter = cat;
            }
            Message::FilterTengwaSeries(series) => {
                self.tengwa_series_filter = series;
            }
            Message::InsertInstructionFromPalette(kind) => {
                self.doc.insert_instruction(kind);
                self.editor_focused = true;
                self.cursor_blink_on = true;
                self.ensure_cursor_visible();
                self.on_document_edited();
            }
            Message::AttachOrInsertTehta(tehta) => {
                self.doc.apply_or_insert_tehta(tehta);
                self.editor_focused = true;
                self.cursor_blink_on = true;
                self.ensure_cursor_visible();
                self.on_document_edited();
            }
            Message::InsertBaseTengwa(ch) => {
                self.doc.insert_base_tengwa(ch);
                self.editor_focused = true;
                self.cursor_blink_on = true;
                self.ensure_cursor_visible();
                self.on_document_edited();
            }
            Message::PinDefaultCarrier(ch) => {
                self.doc.set_default_carrier(ch);
                let name = lookup_tengwa(ch).map_or("Tengwa", |t| t.name);
                self.status_banner = format!(
                    "Pinned '{name}' (U+{:04X}) as default prose carrier",
                    ch as u32
                );
            }

            // --- View Toggles & Find / Replace ---
            Message::ToggleGuide => {
                self.show_guide = !self.show_guide;
            }
            Message::ToggleAdvanced => {
                self.show_advanced = !self.show_advanced;
                if self.show_advanced {
                    self.show_right_inspector = true;
                    self.show_bottom_console = true;
                } else {
                    self.show_right_inspector = false;
                    self.show_find_bar = false;
                }
            }
            Message::ToggleLeftSidebar => {
                self.show_left_sidebar = !self.show_left_sidebar;
            }
            Message::ToggleRightInspector => {
                self.show_right_inspector = !self.show_right_inspector;
            }
            Message::ToggleBottomConsole => {
                self.show_bottom_console = !self.show_bottom_console;
            }
            Message::ToggleFindBar => {
                self.show_find_bar = !self.show_find_bar;
                if self.show_find_bar {
                    self.editor_focused = false;
                    self.recompute_search_matches();
                } else {
                    self.search_matches.clear();
                    self.editor_focused = true;
                }
            }
            Message::FindInputChanged(val) => {
                self.editor_focused = false;
                self.find_text = val;
                self.find_instruction_filter = None;
                self.recompute_search_matches();
            }
            Message::ReplaceInputChanged(val) => {
                self.editor_focused = false;
                self.replace_text = val;
            }
            Message::SelectInstructionSearchFilter(filter) => {
                self.find_instruction_filter = filter;
                self.recompute_search_matches();
            }
            Message::FindNext => {
                if let Some(q) = self.active_find_query() {
                    if let Some(hit) = self.doc.jump_to_next_match(&q) {
                        self.ensure_cursor_visible();
                        self.status_banner = format!("Match at Ln {}, Col {}", hit.line, hit.col);
                    } else {
                        self.status_banner = "No matching Tengwar glyphs found".to_string();
                    }
                }
            }
            Message::ReplaceNext => {
                if let Some(q) = self.active_find_query() {
                    let count = self.doc.replace_current_or_next(&q, &self.replace_text);
                    self.on_document_edited();
                    self.status_banner = format!("Replaced {count} occurrence(s)");
                }
            }
            Message::ReplaceAll => {
                if let Some(q) = self.active_find_query() {
                    let count = self.doc.replace_all(&q, &self.replace_text);
                    self.on_document_edited();
                    self.status_banner = format!("Replaced {count} occurrence(s) across buffer");
                }
            }
            Message::ReplaceCarrierPreserving(target_kind) => {
                if let Some(from_kind) = self.find_instruction_filter {
                    let (updated, count) = replace_instruction_preserving_carriers(
                        self.doc.text(),
                        from_kind,
                        target_kind,
                    );
                    if count > 0 {
                        self.doc.select_all();
                        self.doc.insert_text(&updated);
                        self.doc.dismiss_completions();
                        self.on_document_edited();
                    }
                    self.status_banner = format!(
                        "Converted {count} '{}' instruction(s) → '{}' preserving original Tengwar carriers",
                        from_kind.mnemonic(),
                        target_kind.mnemonic()
                    );
                }
            }

            // --- VM & Execution Controls ---
            Message::VmRun => {
                if self.vm.is_none() || self.vm.as_ref().is_some_and(|vm| vm.status().is_terminal())
                {
                    self.rebuild_vm_from_document();
                }
                if let Some(vm) = &self.vm {
                    if matches!(vm.status(), VmStatus::AwaitingInput { .. }) {
                        self.show_bottom_console = true;
                        self.console_tab = BottomConsoleTab::OutputAndInput;
                        self.status_banner =
                            "VM awaiting input (ԑ). Enter an integer or character in console below"
                                .to_string();
                    } else if !vm.status().is_terminal() {
                        self.vm_auto_running = true;
                        self.show_bottom_console = true;
                        self.status_banner = "Executing IDTM program...".to_string();
                    }
                }
            }
            Message::VmPause => {
                self.vm_auto_running = false;
                if let Some(vm) = &mut self.vm {
                    vm.pause();
                    self.status_banner = format!("Paused at step #{}", vm.step_count());
                }
            }
            Message::VmStop => {
                self.vm_auto_running = false;
                if let Some(vm) = &mut self.vm {
                    vm.stop();
                    self.status_banner = "Execution stopped".to_string();
                }
            }
            Message::VmStep => {
                self.vm_auto_running = false;
                if self.vm.is_none() || self.vm.as_ref().is_some_and(|vm| vm.status().is_terminal())
                {
                    self.rebuild_vm_from_document();
                }
                if let Some(vm) = &mut self.vm {
                    match vm.step().cloned() {
                        Ok(status) => {
                            self.status_banner =
                                format!("Step #{} · {}", vm.step_count(), status.label());
                            if matches!(status, VmStatus::AwaitingInput { .. }) {
                                self.show_bottom_console = true;
                                self.console_tab = BottomConsoleTab::OutputAndInput;
                            }
                        }
                        Err(err) => {
                            self.status_banner = format!("Runtime Error: {err}");
                        }
                    }
                }
                self.scroll_to_active_vm_ip();
            }
            Message::VmReset => {
                self.vm_auto_running = false;
                self.rebuild_vm_from_document();
                self.status_banner =
                    "VM reset to origin (0, 0, …) with fresh unmutated instructions".to_string();
            }
            Message::VmTick => {
                if let Some(vm) = &mut self.vm {
                    match vm.run_slice(512).cloned() {
                        Ok(status) => {
                            if status.is_terminal()
                                || matches!(status, VmStatus::AwaitingInput { .. })
                            {
                                self.vm_auto_running = false;
                                self.status_banner =
                                    format!("{} after {} steps", status.label(), vm.step_count());
                                if matches!(status, VmStatus::AwaitingInput { .. }) {
                                    self.show_bottom_console = true;
                                    self.console_tab = BottomConsoleTab::OutputAndInput;
                                }
                            }
                        }
                        Err(err) => {
                            self.vm_auto_running = false;
                            self.status_banner = format!("Runtime Error: {err}");
                        }
                    }
                } else {
                    self.vm_auto_running = false;
                }
            }
            Message::CycleBoundsPolicy => {
                self.vm_config.bounds_policy = match self.vm_config.bounds_policy {
                    BoundsPolicy::StrictNonNegative => BoundsPolicy::ClampAtZero,
                    BoundsPolicy::ClampAtZero => BoundsPolicy::SignedUnbounded,
                    BoundsPolicy::SignedUnbounded => BoundsPolicy::StrictNonNegative,
                };
                if let Some(vm) = &mut self.vm {
                    vm.update_config(self.vm_config);
                }
                self.status_banner =
                    format!("Bounds policy: {}", self.vm_config.bounds_policy.label());
            }
            Message::CycleEntropyMode => {
                let parsed_seed = self.seed_text.trim().parse::<u64>().unwrap_or(42);
                self.vm_config.entropy_mode = match self.vm_config.entropy_mode {
                    EntropyMode::Random => EntropyMode::Seeded(parsed_seed),
                    EntropyMode::Seeded(_) => EntropyMode::Frozen,
                    EntropyMode::Frozen => EntropyMode::Random,
                };
                self.rebuild_vm_from_document();
                self.status_banner =
                    format!("Entropy mode: {}", self.vm_config.entropy_mode.label());
            }
            Message::SeedInputChanged(val) => {
                self.editor_focused = false;
                self.seed_text = val;
                if let Ok(seed) = self.seed_text.trim().parse::<u64>()
                    && matches!(self.vm_config.entropy_mode, EntropyMode::Seeded(_))
                {
                    self.vm_config.entropy_mode = EntropyMode::Seeded(seed);
                    self.rebuild_vm_from_document();
                }
            }
            Message::ToggleSkipNops => {
                self.vm_config.skip_nops_on_step = !self.vm_config.skip_nops_on_step;
                if let Some(vm) = &mut self.vm {
                    vm.update_config(self.vm_config);
                }
            }
            Message::ConsoleInputChanged(val) => {
                self.editor_focused = false;
                self.console_input_text = val;
            }
            Message::SubmitConsoleInput => {
                let raw = self.console_input_text.clone();
                if let Some(vm) = &mut self.vm {
                    if matches!(vm.status(), VmStatus::AwaitingInput { .. }) {
                        match vm.submit_interactive_input(&raw) {
                            Ok(_) => {
                                self.console_input_text.clear();
                                self.status_banner = format!("Accepted input {raw:?}");
                            }
                            Err(err) => {
                                self.status_banner = format!("Input Error: {err}");
                            }
                        }
                    } else {
                        match vm.io_mut().push_raw_input(&raw) {
                            Ok(parsed) => {
                                self.console_input_text.clear();
                                self.status_banner = format!("Queued input {parsed:?}");
                            }
                            Err(err) => {
                                self.status_banner = format!("Input Error: {err}");
                            }
                        }
                    }
                }
            }
            Message::AdjustSliceAxisX(delta) => {
                self.slice_dim_x = (self.slice_dim_x + delta).max(0);
            }
            Message::AdjustSliceAxisY(delta) => {
                self.slice_dim_y = (self.slice_dim_y + delta).max(0);
            }

            // --- Console & Diagnostics ---
            Message::SelectConsoleTab(tab) => {
                self.console_tab = tab;
            }
            Message::JumpToByteOffset(offset) => {
                self.doc.set_cursor_byte(offset, false);
                self.editor_focused = true;
                self.ensure_cursor_visible();
            }
        }
        Task::none()
    }

    fn handle_editor_action(&mut self, action: EditorCanvasAction) {
        self.cursor_blink_on = true;
        match action {
            EditorCanvasAction::Focus => {
                self.editor_focused = true;
            }
            EditorCanvasAction::Unfocus => {
                self.editor_focused = false;
            }
            EditorCanvasAction::SetCursor {
                byte_offset,
                extend_selection,
            } => {
                self.editor_focused = true;
                self.doc.set_cursor_byte(byte_offset, extend_selection);
            }
            EditorCanvasAction::ScrollDelta { lines_y, cols_x } => {
                let max_line = self.doc.grid().lines.len().saturating_sub(1);
                if lines_y > 0.0 {
                    self.scroll_line = (self.scroll_line + lines_y.ceil() as usize).min(max_line);
                } else if lines_y < 0.0 {
                    self.scroll_line = self.scroll_line.saturating_sub((-lines_y).ceil() as usize);
                }
                if cols_x > 0.0 {
                    self.scroll_col += cols_x.ceil() as usize;
                } else if cols_x < 0.0 {
                    self.scroll_col = self.scroll_col.saturating_sub((-cols_x).ceil() as usize);
                }
            }
            EditorCanvasAction::InsertText(s) => {
                self.doc.insert_text(&s);
                self.ensure_cursor_visible();
                self.on_document_edited();
            }
            EditorCanvasAction::InsertNewline => {
                self.doc.insert_text("\n");
                self.doc.dismiss_completions();
                self.ensure_cursor_visible();
                self.on_document_edited();
            }
            EditorCanvasAction::Backspace { peel_tehta_only } => {
                self.doc.backspace(peel_tehta_only);
                self.ensure_cursor_visible();
                self.on_document_edited();
            }
            EditorCanvasAction::DeleteForward => {
                self.doc.delete_forward();
                self.ensure_cursor_visible();
                self.on_document_edited();
            }
            EditorCanvasAction::MoveLeft(ext) => {
                self.doc.move_left(ext);
                self.ensure_cursor_visible();
            }
            EditorCanvasAction::MoveRight(ext) => {
                self.doc.move_right(ext);
                self.ensure_cursor_visible();
            }
            EditorCanvasAction::MoveUp(ext) => {
                self.doc.move_up(ext);
                self.ensure_cursor_visible();
            }
            EditorCanvasAction::MoveDown(ext) => {
                self.doc.move_down(ext);
                self.ensure_cursor_visible();
            }
            EditorCanvasAction::MoveHome(ext) => {
                self.doc.move_home(ext);
                self.ensure_cursor_visible();
            }
            EditorCanvasAction::MoveEnd(ext) => {
                self.doc.move_end(ext);
                self.ensure_cursor_visible();
            }
            EditorCanvasAction::SelectAll => {
                self.doc.select_all();
            }
            EditorCanvasAction::Copy => {
                if let Some(selected) = self.doc.selected_text()
                    && let Ok(mut cb) = arboard::Clipboard::new()
                {
                    let _ = cb.set_text(selected.to_string());
                    self.status_banner =
                        format!("Copied {} UTF-8 bytes to clipboard", selected.len());
                }
            }
            EditorCanvasAction::Cut => {
                if let Some(removed) = self.doc.delete_selection() {
                    if let Ok(mut cb) = arboard::Clipboard::new() {
                        let _ = cb.set_text(removed);
                    }
                    self.ensure_cursor_visible();
                    self.on_document_edited();
                }
            }
            EditorCanvasAction::Paste => {
                if let Ok(mut cb) = arboard::Clipboard::new()
                    && let Ok(pasted) = cb.get_text()
                {
                    self.doc.insert_text(&pasted);
                    self.doc.dismiss_completions();
                    self.ensure_cursor_visible();
                    self.on_document_edited();
                }
            }
            EditorCanvasAction::Undo => {
                if self.doc.undo() {
                    self.ensure_cursor_visible();
                    self.on_document_edited();
                }
            }
            EditorCanvasAction::Redo => {
                if self.doc.redo() {
                    self.ensure_cursor_visible();
                    self.on_document_edited();
                }
            }
            EditorCanvasAction::TriggerAutocomplete => {
                self.doc.trigger_completions_explicit();
            }
            EditorCanvasAction::DismissAutocomplete => {
                self.doc.dismiss_completions();
            }
            EditorCanvasAction::AutocompletePrev => {
                self.doc.select_prev_completion();
            }
            EditorCanvasAction::AutocompleteNext => {
                self.doc.select_next_completion();
            }
            EditorCanvasAction::AutocompleteAccept(specific_idx) => {
                let accepted = match specific_idx {
                    Some(idx) => self.doc.accept_completion_at(idx),
                    None => self.doc.accept_selected_completion(),
                };
                if accepted {
                    self.editor_focused = true;
                    self.ensure_cursor_visible();
                    self.on_document_edited();
                }
            }
        }
    }

    fn on_document_edited(&mut self) {
        self.vm_auto_running = false;
        self.rebuild_vm_from_document();
        if self.show_find_bar {
            self.recompute_search_matches();
        }
    }

    fn rebuild_vm_from_document(&mut self) {
        self.vm = Some(VirtualMachine::from_parsed(
            self.doc.grid().parsed.clone(),
            self.vm_config,
        ));
    }

    fn open_file_path(&mut self, path: PathBuf) {
        match read_idtm_file(&path) {
            Ok(content) => {
                self.vm_auto_running = false;
                self.doc.set_content(content, Some(path.clone()));
                self.doc.mark_saved();
                self.scroll_line = 0;
                self.scroll_col = 0;
                self.editor_focused = true;
                self.recent_store.record_file(path.clone());
                self.rebuild_vm_from_document();
                self.status_banner = format!("Opened '{}'", path.display());
            }
            Err(err) => {
                self.status_banner = err;
            }
        }
    }

    fn save_to_path(&mut self, path: PathBuf) {
        match write_idtm_file(&path, self.doc.text()) {
            Ok(()) => {
                self.doc.set_file_path(path.clone());
                self.doc.mark_saved();
                self.recent_store.record_file(path.clone());
                if let Some(root) = &self.workspace_folder {
                    self.workspace_files = scan_workspace_idtm_files(root);
                }
                self.status_banner = format!("Saved UTF-8 Tengwar source to '{}'", path.display());
            }
            Err(err) => {
                self.status_banner = err;
            }
        }
    }

    fn active_find_query(&self) -> Option<FindQuery> {
        if let Some(kind) = self.find_instruction_filter {
            Some(FindQuery::ByInstruction(kind))
        } else if !self.find_text.is_empty() {
            Some(FindQuery::Literal(self.find_text.clone()))
        } else {
            None
        }
    }

    fn recompute_search_matches(&mut self) {
        self.search_matches = match self.active_find_query() {
            Some(q) => self.doc.find_matches(&q),
            None => Vec::new(),
        };
    }

    fn ensure_cursor_visible(&mut self) {
        let (line, col) = self.doc.cursor_line_col_0based();
        if line < self.scroll_line {
            self.scroll_line = line;
        } else if line >= self.scroll_line + 12 {
            self.scroll_line = line.saturating_sub(11);
        }
        if col < self.scroll_col {
            self.scroll_col = col;
        } else if col >= self.scroll_col + 18 {
            self.scroll_col = col.saturating_sub(17);
        }
    }

    fn scroll_to_active_vm_ip(&mut self) {
        if let Some(ins) = self.vm.as_ref().and_then(|vm| vm.current_instruction()) {
            let line = ins.span.line.saturating_sub(1);
            if line < self.scroll_line || line >= self.scroll_line + 12 {
                self.scroll_line = line.saturating_sub(4);
            }
        }
    }

    // =========================================================================
    // View Builders
    // =========================================================================

    fn view(&self) -> Element<'_, Message> {
        let unroll = self.unroll();
        let frame = ScrollFrame {
            unroll,
            title: self.title(),
            on_drag: Message::DragWindow,
            on_maximize: Message::ToggleMaximize,
        }
        .view();

        let mut layers = iced::widget::stack![frame]
            .width(Length::Fill)
            .height(Length::Fill);
        if unroll >= 1.0 {
            layers = layers.push(self.view_sheet());
        }
        layers.into()
    }

    /// Wrap a region in an ember veil driven by layout morphs.
    fn veiled<'a>(
        &self,
        el: Element<'a, Message>,
        region: Region,
        seed: u32,
    ) -> Element<'a, Message> {
        let (reveal, appearing) = self.region_veil(region);
        Veil::over(el, reveal, appearing, seed)
    }

    /// Everything inked onto the open sheet, between the rollers.
    fn view_sheet(&self) -> Element<'_, Message> {
        // Roller band: window knobs sit at the right end, the rest is a drag handle.
        let chrome = row![
            horizontal_space(),
            button(text("\u{2013}").size(13).center())
                .on_press(Message::MinimizeWindow)
                .style(knob_button(false))
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .padding(0),
            button(text("\u{00D7}").size(15).center())
                .on_press(Message::CloseScroll)
                .style(knob_button(true))
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .padding(0),
        ]
        .spacing(8)
        .padding([10, 52])
        .align_y(Alignment::Center);
        let chrome = container(chrome).height(Length::Fixed(ROLLER_BAND));

        let body: Element<'_, Message> = match self.ink_reveal() {
            Some(reveal) => {
                let appearing = self.closing_at.is_none();
                Veil::over(self.view_body(), reveal, appearing, 7)
            }
            None => horizontal_space().into(),
        };

        column![
            chrome,
            container(body)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding([0, 46]),
            container(horizontal_space()).height(Length::Fixed(ROLLER_BAND)),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn view_body(&self) -> Element<'_, Message> {
        let lay = self.applied();
        let mut sheet = column![
            self.veiled(self.view_top_toolbar(), Region::Toolbar, 11),
            ManuscriptRuleCanvas::view()
        ]
        .spacing(0)
        .height(Length::Fill);

        if lay.guide {
            let guide = column![self.view_guide_scroll(), ManuscriptRuleCanvas::view()].into();
            sheet = sheet.push(self.veiled(guide, Region::Guide, 101));
        }

        let mut workspace_row = row![].spacing(10).height(Length::Fill);
        if lay.drawer {
            let drawer = if lay.advanced {
                self.view_left_sidebar()
            } else {
                self.view_simple_symbols_drawer()
            };
            workspace_row = workspace_row.push(self.veiled(drawer, Region::Drawer, 202));
        }
        workspace_row =
            workspace_row.push(self.veiled(self.view_center_editor_pane(), Region::Editor, 606));
        if lay.inspector {
            workspace_row = workspace_row.push(self.veiled(
                self.view_right_inspector(),
                Region::Inspector,
                303,
            ));
        }
        sheet = sheet.push(workspace_row);

        if lay.console {
            let console: Element<'_, Message> = if lay.advanced {
                self.view_bottom_console()
            } else {
                column![
                    ManuscriptRuleCanvas::view(),
                    self.view_simple_output_footer()
                ]
                .into()
            };
            sheet = sheet.push(self.veiled(console, Region::Console, 404));
        }

        sheet = sheet.push(self.view_status_bar());

        container(sheet)
            .width(Length::Fill)
            .height(Length::Fill)
            .style(scroll_sheet_container)
            .into()
    }

    fn view_top_toolbar(&self) -> Element<'_, Message> {
        let file_label = self
            .doc
            .file_path()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("untitled.idtm")
            .to_string();
        let brand = row![
            text("\u{E000}\u{E055}\u{E011}")
                .font(TENGWAR_FONT)
                .shaping(Shaping::Advanced)
                .size(34)
                .color(ACCENT_WAX),
            column![
                text("IDTM Studio")
                    .font(DISPLAY_FONT)
                    .size(21)
                    .color(TEXT_PRIMARY),
                text(if self.doc.is_dirty() {
                    format!("{file_label}, unsaved")
                } else {
                    file_label
                })
                .font(ITALIC_FONT)
                .size(12)
                .color(TEXT_DIM),
            ]
            .spacing(0),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        let file_actions = row![
            button(text("New").size(12.5))
                .on_press(Message::NewFile)
                .style(ink_link_button)
                .padding([4, 8]),
            button(text("Open").size(12.5))
                .on_press(Message::OpenFileDialog)
                .style(ink_link_button)
                .padding([4, 8]),
            button(text("Save").size(12.5))
                .on_press(Message::SaveFile)
                .style(ink_link_button)
                .padding([4, 8]),
        ]
        .spacing(2);

        let run_label = if self.vm_auto_running {
            "Running"
        } else {
            "Run"
        };

        let mut run_controls = row![
            button(text(run_label).font(DISPLAY_FONT).size(14))
                .on_press(Message::VmRun)
                .style(bronze_button)
                .padding([7, 24]),
            button(text("Reset").size(12.5))
                .on_press(Message::VmReset)
                .style(ink_link_button)
                .padding([4, 8]),
        ]
        .spacing(6)
        .align_y(Alignment::Center);

        if self.applied().advanced {
            run_controls = run_controls
                .push(
                    button(text("Pause").size(11.5))
                        .on_press(Message::VmPause)
                        .style(ink_link_button)
                        .padding([4, 6]),
                )
                .push(
                    button(text("Step").size(11.5))
                        .on_press(Message::VmStep)
                        .style(ink_link_button)
                        .padding([4, 6]),
                )
                .push(
                    button(text("Stop").size(11.5))
                        .on_press(Message::VmStop)
                        .style(ink_link_button)
                        .padding([4, 6]),
                );
        }

        let mut view_toggles = row![
            button(text("Guide").size(12.5))
                .on_press(Message::ToggleGuide)
                .style(tab_button(self.show_guide))
                .padding([4, 9]),
            button(text("Symbols").size(12.5))
                .on_press(Message::ToggleLeftSidebar)
                .style(tab_button(self.show_left_sidebar))
                .padding([4, 9]),
            button(text("Advanced").size(12.5))
                .on_press(Message::ToggleAdvanced)
                .style(tab_button(self.show_advanced))
                .padding([4, 9]),
        ]
        .spacing(4);

        if self.applied().advanced {
            view_toggles = view_toggles
                .push(
                    button(text("Find").size(11.5))
                        .on_press(Message::ToggleFindBar)
                        .style(tab_button(self.show_find_bar))
                        .padding([4, 7]),
                )
                .push(
                    button(text("Inspector").size(11.5))
                        .on_press(Message::ToggleRightInspector)
                        .style(tab_button(self.show_right_inspector))
                        .padding([4, 7]),
                )
                .push(
                    button(text("Console").size(11.5))
                        .on_press(Message::ToggleBottomConsole)
                        .style(tab_button(self.show_bottom_console))
                        .padding([4, 7]),
                );
        }

        let bar = row![
            brand,
            container(file_actions).padding([0, 18]),
            horizontal_space(),
            run_controls,
            horizontal_space(),
            view_toggles,
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .padding([8, 14]);

        container(bar)
            .width(Length::Fill)
            .style(header_container)
            .into()
    }

    fn view_left_sidebar(&self) -> Element<'_, Message> {
        let tabs = row![
            button(text("Tehtar Ops").size(12))
                .on_press(Message::SelectLeftTab(LeftSidebarTab::Instructions))
                .style(tab_button(self.left_tab == LeftSidebarTab::Instructions))
                .padding([5, 9]),
            button(text("Tengwar").size(12))
                .on_press(Message::SelectLeftTab(LeftSidebarTab::TengwarCarriers))
                .style(tab_button(self.left_tab == LeftSidebarTab::TengwarCarriers))
                .padding([5, 9]),
            button(text("Files & Examples").size(12))
                .on_press(Message::SelectLeftTab(LeftSidebarTab::ProjectExplorer))
                .style(tab_button(self.left_tab == LeftSidebarTab::ProjectExplorer))
                .padding([5, 9]),
        ]
        .spacing(4)
        .padding([8, 8]);

        let body: Element<'_, Message> = match self.left_tab {
            LeftSidebarTab::Instructions => self.view_tehtar_palette(),
            LeftSidebarTab::TengwarCarriers => self.view_tengwar_carrier_browser(),
            LeftSidebarTab::ProjectExplorer => self.view_project_explorer(),
        };

        container(column![tabs, body].spacing(4))
            .width(Length::Fixed(315.0))
            .height(Length::Fill)
            .style(panel_container)
            .into()
    }

    fn view_tehtar_palette(&self) -> Element<'_, Message> {
        let carrier = self.doc.default_carrier();
        let carrier_name = lookup_tengwa(carrier).map_or("Telco", |t| t.name);

        let carrier_banner = container(
            row![
                text(carrier.to_string())
                    .font(TENGWAR_FONT)
                    .shaping(Shaping::Advanced)
                    .size(24)
                    .color(ACCENT_GOLD),
                column![
                    text(format!("Active Carrier: {carrier_name}"))
                        .size(11.5)
                        .color(TEXT_PRIMARY),
                    text("Click Tehta to modify preceding Tengwa or insert")
                        .size(10.5)
                        .color(TEXT_DIM),
                ]
                .spacing(1),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding([6, 10])
        .width(Length::Fill)
        .style(card_container);

        let mut filter_row_1 = row![
            button(text("All").size(10.5))
                .on_press(Message::FilterInstructionCategory(None))
                .style(tab_button(self.palette_category_filter.is_none()))
                .padding([3, 7]),
            button(text("Ptr").size(10.5))
                .on_press(Message::FilterInstructionCategory(Some(
                    InstructionCategory::PointerMotion
                )))
                .style(tab_button(
                    self.palette_category_filter == Some(InstructionCategory::PointerMotion)
                ))
                .padding([3, 7]),
            button(text("Dim").size(10.5))
                .on_press(Message::FilterInstructionCategory(Some(
                    InstructionCategory::DimensionalShift
                )))
                .style(tab_button(
                    self.palette_category_filter == Some(InstructionCategory::DimensionalShift)
                ))
                .padding([3, 7]),
            button(text("Int").size(10.5))
                .on_press(Message::FilterInstructionCategory(Some(
                    InstructionCategory::IntegerOp
                )))
                .style(tab_button(
                    self.palette_category_filter == Some(InstructionCategory::IntegerOp)
                ))
                .padding([3, 7]),
            button(text("Char").size(10.5))
                .on_press(Message::FilterInstructionCategory(Some(
                    InstructionCategory::CharacterOp
                )))
                .style(tab_button(
                    self.palette_category_filter == Some(InstructionCategory::CharacterOp)
                ))
                .padding([3, 7]),
            button(text("Loop").size(10.5))
                .on_press(Message::FilterInstructionCategory(Some(
                    InstructionCategory::ControlFlow
                )))
                .style(tab_button(
                    self.palette_category_filter == Some(InstructionCategory::ControlFlow)
                ))
                .padding([3, 7]),
            button(text("I/O").size(10.5))
                .on_press(Message::FilterInstructionCategory(Some(
                    InstructionCategory::InputOutput
                )))
                .style(tab_button(
                    self.palette_category_filter == Some(InstructionCategory::InputOutput)
                ))
                .padding([3, 7]),
        ]
        .spacing(3);
        filter_row_1 = filter_row_1.align_y(Alignment::Center);

        let mut list = column![].spacing(7).padding([2, 8]);

        for cat in InstructionCategory::ALL {
            if let Some(active_filter) = self.palette_category_filter
                && active_filter != cat
            {
                continue;
            }

            let cat_color = syntax_color(cat);
            list = list.push(
                text(cat.title())
                    .size(11.5)
                    .color(cat_color)
                    .font(Font::MONOSPACE),
            );

            for kind in InstructionKind::ALL
                .into_iter()
                .filter(|k| k.category() == cat)
            {
                let glyph = kind.encode_on_carrier(carrier);
                let tehta = kind.tehta_kind();
                let hex = tehta.map_or("Base Only", TehtaKind::hex_codepoints);
                let entropy_tag = if kind.is_entropy_mutable() {
                    "Mutable"
                } else {
                    "Immune"
                };

                let card = container(
                    column![
                        row![
                            container(
                                text(glyph)
                                    .font(TENGWAR_FONT)
                                    .shaping(Shaping::Advanced)
                                    .size(31)
                                    .color(cat_color),
                            )
                            .width(Length::Fixed(46.0))
                            .align_x(Alignment::Center),
                            column![
                                row![
                                    text(kind.mnemonic())
                                        .size(11)
                                        .font(Font::MONOSPACE)
                                        .color(ACCENT_GOLD),
                                    text(kind.title()).size(12.5).color(TEXT_PRIMARY),
                                ]
                                .spacing(6)
                                .align_y(Alignment::Center),
                                text(format!(
                                    "{} · {} · {} · {}",
                                    kind.wiki_notation(),
                                    hex,
                                    entropy_tag,
                                    kind.slash_trigger()
                                ))
                                .size(10.5)
                                .font(Font::MONOSPACE)
                                .color(TEXT_DIM),
                            ]
                            .spacing(2)
                            .width(Length::Fill),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                        text(kind.specification_text())
                            .size(11)
                            .color(TEXT_SECONDARY),
                        row![
                            button(text("Insert Cluster").size(11))
                                .on_press(Message::InsertInstructionFromPalette(kind))
                                .style(subtle_button)
                                .padding([3, 8]),
                            button(
                                text(if tehta.is_some() {
                                    "Apply Tehta to Prev"
                                } else {
                                    "Clear Prev Tehta"
                                })
                                .size(11)
                            )
                            .on_press(Message::AttachOrInsertTehta(tehta))
                            .style(subtle_button)
                            .padding([3, 8]),
                        ]
                        .spacing(6),
                    ]
                    .spacing(6),
                )
                .padding([8, 9])
                .width(Length::Fill)
                .style(card_container);

                list = list.push(card);
            }
        }

        column![
            container(column![carrier_banner, filter_row_1].spacing(6)).padding([0, 8]),
            scrollable(list).height(Length::Fill),
        ]
        .spacing(6)
        .height(Length::Fill)
        .into()
    }

    fn view_tengwar_carrier_browser(&self) -> Element<'_, Message> {
        let series_tabs = row![
            button(text("All").size(10.5))
                .on_press(Message::FilterTengwaSeries(None))
                .style(tab_button(self.tengwa_series_filter.is_none()))
                .padding([3, 6]),
            button(text("Carriers").size(10.5))
                .on_press(Message::FilterTengwaSeries(Some(TengwaSeries::Carrier)))
                .style(tab_button(
                    self.tengwa_series_filter == Some(TengwaSeries::Carrier)
                ))
                .padding([3, 6]),
            button(text("I").size(10.5))
                .on_press(Message::FilterTengwaSeries(Some(TengwaSeries::Tincotema)))
                .style(tab_button(
                    self.tengwa_series_filter == Some(TengwaSeries::Tincotema)
                ))
                .padding([3, 6]),
            button(text("II").size(10.5))
                .on_press(Message::FilterTengwaSeries(Some(TengwaSeries::Parmatema)))
                .style(tab_button(
                    self.tengwa_series_filter == Some(TengwaSeries::Parmatema)
                ))
                .padding([3, 6]),
            button(text("III").size(10.5))
                .on_press(Message::FilterTengwaSeries(Some(TengwaSeries::Calmatema)))
                .style(tab_button(
                    self.tengwa_series_filter == Some(TengwaSeries::Calmatema)
                ))
                .padding([3, 6]),
            button(text("IV").size(10.5))
                .on_press(Message::FilterTengwaSeries(Some(TengwaSeries::Quessetema)))
                .style(tab_button(
                    self.tengwa_series_filter == Some(TengwaSeries::Quessetema)
                ))
                .padding([3, 6]),
            button(text("Add.").size(10.5))
                .on_press(Message::FilterTengwaSeries(Some(TengwaSeries::Additional)))
                .style(tab_button(
                    self.tengwa_series_filter == Some(TengwaSeries::Additional)
                ))
                .padding([3, 6]),
        ]
        .spacing(3);

        let mut list = column![].spacing(6).padding([2, 8]);
        let pinned = self.doc.default_carrier();

        for series in TengwaSeries::ALL {
            if let Some(f) = self.tengwa_series_filter
                && f != series
            {
                continue;
            }
            list = list.push(
                text(series.title())
                    .size(11.5)
                    .color(ACCENT_GOLD)
                    .font(Font::MONOSPACE),
            );

            for info in TENGWAR_LETTERS.iter().filter(|t| t.series == series) {
                let is_pinned = info.codepoint == pinned;
                let row_card = container(
                    row![
                        container(
                            text(info.codepoint.to_string())
                                .font(TENGWAR_FONT)
                                .shaping(Shaping::Advanced)
                                .size(28)
                                .color(if is_pinned { ACCENT_GOLD } else { TEXT_PRIMARY }),
                        )
                        .width(Length::Fixed(38.0))
                        .align_x(Alignment::Center),
                        column![
                            text(format!("{} ({})", info.name, info.phonetic_hint))
                                .size(12)
                                .color(TEXT_PRIMARY),
                            text(format!(
                                "U+{:04X} · type '{}' or '{}:op'",
                                info.codepoint as u32, info.slug, info.slug
                            ))
                            .size(10)
                            .font(Font::MONOSPACE)
                            .color(TEXT_DIM),
                        ]
                        .spacing(1)
                        .width(Length::Fill),
                        column![
                            button(text("Insert").size(10.5))
                                .on_press(Message::InsertBaseTengwa(info.codepoint))
                                .style(subtle_button)
                                .padding([2, 7]),
                            button(
                                text(if is_pinned { "Pinned" } else { "Use Carrier" }).size(10.5)
                            )
                            .on_press(Message::PinDefaultCarrier(info.codepoint))
                            .style(if is_pinned {
                                bronze_button
                            } else {
                                subtle_button
                            })
                            .padding([2, 7]),
                        ]
                        .spacing(3),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([6, 8])
                .style(if is_pinned {
                    highlighted_card_container
                } else {
                    card_container
                });

                list = list.push(row_card);
            }
        }

        column![
            container(
                column![
                    text(
                        "Base Tengwar act as NOP comments or prose carriers for instruction Tehtar."
                    )
                    .size(11)
                    .color(TEXT_SECONDARY),
                    series_tabs,
                ]
                .spacing(6)
            )
            .padding([0, 8]),
            scrollable(list).height(Length::Fill),
        ]
        .spacing(6)
        .height(Length::Fill)
        .into()
    }

    fn view_project_explorer(&self) -> Element<'_, Message> {
        let mut col = column![].spacing(10).padding([4, 8]);

        // Bundled Verified Examples
        col = col.push(
            text("VERIFIED IDTM EXAMPLES")
                .size(11)
                .font(Font::MONOSPACE)
                .color(ACCENT_GOLD),
        );
        for (idx, ex) in self.bundled_examples.iter().enumerate() {
            let card = container(
                column![
                    row![
                        text(ex.title).size(12).color(TEXT_PRIMARY),
                        horizontal_space(),
                        button(text("Load").size(10.5))
                            .on_press(Message::LoadExample(idx))
                            .style(subtle_button)
                            .padding([2, 8]),
                    ]
                    .align_y(Alignment::Center),
                    text(ex.subtitle).size(10.5).color(TEXT_SECONDARY),
                    text(ex.expected_behavior)
                        .size(10)
                        .font(Font::MONOSPACE)
                        .color(TEXT_DIM),
                ]
                .spacing(3),
            )
            .padding([7, 9])
            .width(Length::Fill)
            .style(card_container);
            col = col.push(card);
        }

        // Workspace .idtm files
        let folder_title = self
            .workspace_folder
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("Workspace");
        col = col.push(
            row![
                text(format!("WORKSPACE ({folder_title})"))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(ACCENT_GOLD),
                horizontal_space(),
                button(text("Browse…").size(10.5))
                    .on_press(Message::OpenFolderDialog)
                    .style(subtle_button)
                    .padding([2, 7]),
            ]
            .align_y(Alignment::Center),
        );

        if self.workspace_files.is_empty() {
            col = col.push(
                text(
                    "No .idtm files in active folder yet. Save a program or open a project folder.",
                )
                .size(11)
                .color(TEXT_DIM),
            );
        } else {
            for path in &self.workspace_files {
                let label = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("program.idtm");
                col = col.push(
                    button(text(format!("📄 {label}")).size(11.5))
                        .on_press(Message::OpenPath(path.clone()))
                        .width(Length::Fill)
                        .style(subtle_button)
                        .padding([4, 8]),
                );
            }
        }

        // Recent Files
        if !self.recent_store.recent_files.is_empty() {
            col = col.push(
                text("RECENT FILES")
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(ACCENT_GOLD),
            );
            for recent in &self.recent_store.recent_files {
                let name = recent
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("file.idtm");
                col = col.push(
                    button(text(format!("🕘 {name}")).size(11))
                        .on_press(Message::OpenPath(recent.clone()))
                        .width(Length::Fill)
                        .style(subtle_button)
                        .padding([4, 8]),
                );
            }
        }

        scrollable(col).height(Length::Fill).into()
    }

    fn view_guide_scroll(&self) -> Element<'_, Message> {
        let header = row![
            text("How to Use This Scroll")
                .font(DISPLAY_FONT)
                .size(17)
                .color(ACCENT_WAX),
            horizontal_space(),
            button(text("Fold away").font(ITALIC_FONT).size(12))
                .on_press(Message::ToggleGuide)
                .style(ink_link_button)
                .padding([2, 8]),
        ]
        .align_y(Alignment::Center);

        let prose = column![
            text("In IDTM, the Elvish letters (tengwar) are silent decoration. Only the tiny marks above and below them (tehtar) are instructions.")
                .size(13.5)
                .color(TEXT_PRIMARY),
            text("Click Symbols to stamp a mark, type / in the scroll (such as /out, /int+, /char+, or /fwd), or load an example below. Then press Run.")
                .font(ITALIC_FONT)
                .size(13)
                .color(TEXT_SECONDARY),
        ]
        .spacing(4);

        let cheat_sheet = row![
            text("Marks").font(DISPLAY_FONT).size(12).color(ACCENT_GOLD),
            text("Number +1 / -1")
                .size(11.5)
                .color(syntax_color(InstructionCategory::IntegerOp)),
            text("Letter +1 / -1")
                .size(11.5)
                .color(syntax_color(InstructionCategory::CharacterOp)),
            text("Move ← / →")
                .size(11.5)
                .color(syntax_color(InstructionCategory::PointerMotion)),
            text("Dimension ↑ / ↓")
                .size(11.5)
                .color(syntax_color(InstructionCategory::DimensionalShift)),
            text("Loop [ ]")
                .size(11.5)
                .color(syntax_color(InstructionCategory::ControlFlow)),
            text("In / Out")
                .size(11.5)
                .color(syntax_color(InstructionCategory::InputOutput)),
        ]
        .spacing(18)
        .align_y(Alignment::Center);

        let example_labels = [
            "Say \"Hi!\"",
            "3D Memory",
            "Number vs Letter",
            "Interactive Echo",
            "Loop Meltdown",
        ];
        let mut examples_row = row![
            text("Examples")
                .font(DISPLAY_FONT)
                .size(12)
                .color(ACCENT_GOLD)
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        for (idx, _ex) in self.bundled_examples.iter().enumerate() {
            let label = example_labels.get(idx).copied().unwrap_or("Example");
            examples_row = examples_row.push(
                button(text(label).size(12))
                    .on_press(Message::LoadExample(idx))
                    .style(ink_link_button)
                    .padding([3, 8]),
            );
        }

        container(
            column![header, prose, cheat_sheet, examples_row]
                .spacing(8)
                .padding([10, 14]),
        )
        .width(Length::Fill)
        .style(header_container)
        .into()
    }

    fn view_simple_symbols_drawer(&self) -> Element<'_, Message> {
        let mut list = column![
            text("Stamp a Mark")
                .font(DISPLAY_FONT)
                .size(15)
                .color(ACCENT_WAX),
            text("Click any mark to write it onto the scroll.")
                .size(11)
                .color(TEXT_SECONDARY),
        ]
        .spacing(6)
        .padding([10, 14]);

        let carrier = self.doc.default_carrier();
        for kind in InstructionKind::ALL {
            if kind == InstructionKind::NoOp {
                continue;
            }
            let (title, desc) = plain_english_instruction_help(kind);
            let glyph = kind.encode_on_carrier(carrier);
            let col = syntax_color(kind.category());

            list = list.push(
                button(
                    row![
                        container(
                            text(glyph)
                                .font(TENGWAR_FONT)
                                .shaping(Shaping::Advanced)
                                .size(22)
                                .color(col),
                        )
                        .width(Length::Fixed(30.0))
                        .center_x(Length::Fixed(30.0)),
                        column![
                            text(title).size(12).color(TEXT_PRIMARY),
                            text(desc).size(10.5).color(TEXT_SECONDARY),
                        ]
                        .spacing(1),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .on_press(Message::InsertInstructionFromPalette(kind))
                .style(ink_link_button)
                .width(Length::Fill)
                .padding([5, 6]),
            );
        }

        container(scrollable(list).height(Length::Fill))
            .width(Length::Fixed(265.0))
            .height(Length::Fill)
            .style(panel_container)
            .into()
    }

    fn view_center_editor_pane(&self) -> Element<'_, Message> {
        let mut center_col = column![]
            .spacing(0)
            .width(Length::Fill)
            .height(Length::Fill);

        if self.applied().find {
            center_col =
                center_col.push(self.veiled(self.view_find_replace_bar(), Region::Find, 505));
        }

        let canvas = TengwarEditorCanvas {
            doc: &self.doc,
            vm: self.vm.as_ref(),
            search_highlights: &self.search_matches,
            scroll_line: self.scroll_line,
            scroll_col: self.scroll_col,
            focused: self.editor_focused,
            cursor_visible: self.cursor_blink_on,
            popup_fx: self.popup_fade.animating(self.now).then(|| PopupFx {
                reveal: self.popup_fade.reveal(self.now),
                appearing: self.popup_fade.appearing(),
                anchor: self.popup_anchor,
            }),
        }
        .view(Message::Editor);

        let (_tok, inspected) = self.doc.inspected_token_and_instruction();
        let (cursor_label, cursor_color) = match inspected {
            Some(ins) => {
                let (title, desc) = plain_english_instruction_help(ins.kind);
                (
                    format!("Under cursor: {title}. {desc}"),
                    syntax_color(ins.kind.category()),
                )
            }
            None => (
                "Click any letter to see what its mark does, or type / to insert an instruction."
                    .to_string(),
                TEXT_SECONDARY,
            ),
        };

        let hint_strip = container(
            row![
                text(cursor_label).size(11.5).color(cursor_color),
                horizontal_space(),
                text("Type / for commands.  Alt+Backspace removes a mark.")
                    .size(10.5)
                    .color(TEXT_DIM),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .padding([6, 14]),
        )
        .width(Length::Fill)
        .style(header_container);

        center_col = center_col.push(canvas).push(hint_strip);
        center_col.into()
    }

    fn view_simple_output_footer(&self) -> Element<'_, Message> {
        let awaiting_input = self
            .vm
            .as_ref()
            .is_some_and(|vm| matches!(vm.status(), VmStatus::AwaitingInput { .. }));

        let out_text = self
            .vm
            .as_ref()
            .map(|vm| vm.io().output_text())
            .unwrap_or("");

        let output_display = scrollable(
            text(if out_text.is_empty() {
                "Nothing written yet. Press Run to read this scroll aloud."
            } else {
                out_text
            })
            .size(15)
            .font(if out_text.is_empty() {
                ITALIC_FONT
            } else {
                BODY_FONT
            })
            .color(if out_text.is_empty() {
                TEXT_DIM
            } else {
                TEXT_PRIMARY
            }),
        )
        .height(Length::Fixed(52.0));

        let mut content = column![
            row![
                text("Output").font(DISPLAY_FONT).size(15).color(ACCENT_WAX),
                horizontal_space(),
                if awaiting_input {
                    text("Waiting for your input below")
                        .size(11.5)
                        .color(STATUS_WARN)
                } else {
                    text("").size(11)
                },
            ]
            .align_y(Alignment::Center),
            output_display,
        ]
        .spacing(4);

        if awaiting_input || !self.console_input_text.is_empty() {
            let input_row = row![
                text("Input:").size(12).color(TEXT_PRIMARY),
                text_input(
                    "Type a number (e.g. 42) or single letter (e.g. A) and press Enter…",
                    &self.console_input_text
                )
                .on_input(Message::ConsoleInputChanged)
                .on_submit(Message::SubmitConsoleInput)
                .size(12)
                .width(Length::Fill)
                .style(dark_text_input),
                button(text("Send").size(12))
                    .on_press(Message::SubmitConsoleInput)
                    .style(bronze_button)
                    .padding([5, 14]),
            ]
            .spacing(8)
            .align_y(Alignment::Center);
            content = content.push(input_row);
        }

        container(content)
            .width(Length::Fill)
            .padding([8, 14])
            .style(header_container)
            .into()
    }

    fn view_find_replace_bar(&self) -> Element<'_, Message> {
        let mut op_filters = row![
            button(text("Text").size(10.5))
                .on_press(Message::SelectInstructionSearchFilter(None))
                .style(tab_button(self.find_instruction_filter.is_none()))
                .padding([2, 6]),
        ]
        .spacing(3);

        for kind in [
            InstructionKind::MoveForward,
            InstructionKind::IncrementDimension,
            InstructionKind::IncrementInt,
            InstructionKind::IncrementChar,
            InstructionKind::LoopStart,
            InstructionKind::Output,
        ] {
            op_filters = op_filters.push(
                button(text(kind.mnemonic()).size(10))
                    .on_press(Message::SelectInstructionSearchFilter(Some(kind)))
                    .style(tab_button(self.find_instruction_filter == Some(kind)))
                    .padding([2, 5]),
            );
        }

        let bar = column![
            row![
                text("Find:")
                    .size(11.5)
                    .font(Font::MONOSPACE)
                    .color(TEXT_SECONDARY),
                text_input("UTF-8 Tengwar or select Op filter →", &self.find_text)
                    .on_input(Message::FindInputChanged)
                    .on_submit(Message::FindNext)
                    .size(12)
                    .width(Length::Fixed(190.0))
                    .style(dark_text_input),
                text("Replace:")
                    .size(11.5)
                    .font(Font::MONOSPACE)
                    .color(TEXT_SECONDARY),
                text_input("Replacement Tengwar", &self.replace_text)
                    .on_input(Message::ReplaceInputChanged)
                    .size(12)
                    .width(Length::Fixed(150.0))
                    .style(dark_text_input),
                button(text("Next").size(11))
                    .on_press(Message::FindNext)
                    .style(subtle_button)
                    .padding([4, 8]),
                button(text("Replace").size(11))
                    .on_press(Message::ReplaceNext)
                    .style(subtle_button)
                    .padding([4, 8]),
                button(text("All").size(11))
                    .on_press(Message::ReplaceAll)
                    .style(subtle_button)
                    .padding([4, 8]),
                text(format!("{} hits", self.search_matches.len()))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(ACCENT_GOLD),
                horizontal_space(),
                button(text("✕").size(11))
                    .on_press(Message::ToggleFindBar)
                    .style(subtle_button)
                    .padding([2, 7]),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            row![
                text("By Op (any prose carrier):")
                    .size(10.5)
                    .color(TEXT_DIM)
                    .font(Font::MONOSPACE),
                op_filters,
                if self.find_instruction_filter.is_some() {
                    Element::from(
                        button(text("Swap Op → OUT (keep carriers)").size(10.5))
                            .on_press(Message::ReplaceCarrierPreserving(InstructionKind::Output))
                            .style(subtle_button)
                            .padding([2, 7]),
                    )
                } else {
                    horizontal_space().into()
                }
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(5)
        .padding([6, 10]);

        container(bar)
            .width(Length::Fill)
            .style(panel_container)
            .into()
    }

    fn view_right_inspector(&self) -> Element<'_, Message> {
        let mut col = column![].spacing(10).padding([8, 10]);

        // 1. Cursor / Active Instruction Inspector
        col = col.push(
            text("INSTRUCTION INSPECTOR")
                .size(11)
                .font(Font::MONOSPACE)
                .color(ACCENT_GOLD),
        );
        col = col.push(self.view_cursor_instruction_card());

        // 2. Execution Visualiser & VM Profile Controls
        col = col.push(
            text("EXECUTION & ENTROPY PROFILE")
                .size(11)
                .font(Font::MONOSPACE)
                .color(ACCENT_GOLD),
        );
        col = col.push(self.view_vm_telemetry_card());

        // 3. 2D Infinite-Dimensional Tensor Plane Visualiser
        col = col.push(
            row![
                text("DIMENSIONAL MEMORY SLICE")
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(ACCENT_GOLD),
                horizontal_space(),
                button(text("dX-").size(10))
                    .on_press(Message::AdjustSliceAxisX(-1))
                    .style(subtle_button)
                    .padding([1, 5]),
                text(format!("d{}", self.slice_dim_x))
                    .size(10.5)
                    .font(Font::MONOSPACE)
                    .color(TEXT_PRIMARY),
                button(text("dX+").size(10))
                    .on_press(Message::AdjustSliceAxisX(1))
                    .style(subtle_button)
                    .padding([1, 5]),
                button(text("dY-").size(10))
                    .on_press(Message::AdjustSliceAxisY(-1))
                    .style(subtle_button)
                    .padding([1, 5]),
                text(format!("d{}", self.slice_dim_y))
                    .size(10.5)
                    .font(Font::MONOSPACE)
                    .color(TEXT_PRIMARY),
                button(text("dY+").size(10))
                    .on_press(Message::AdjustSliceAxisY(1))
                    .style(subtle_button)
                    .padding([1, 5]),
            ]
            .spacing(3)
            .align_y(Alignment::Center),
        );

        col = col.push(
            TensorSliceCanvas {
                vm: self.vm.as_ref(),
                dim_x: self.slice_dim_x,
                dim_y: self.slice_dim_y,
            }
            .view(),
        );

        // 4. Non-Zero Sparse Tensor Cells across all infinite dimensions
        col = col.push(
            text("ALLOCATED TENSOR CELLS")
                .size(11)
                .font(Font::MONOSPACE)
                .color(ACCENT_GOLD),
        );
        col = col.push(self.view_nonzero_cells_card());

        container(scrollable(col).height(Length::Fill))
            .width(Length::Fixed(335.0))
            .height(Length::Fill)
            .style(panel_container)
            .into()
    }

    fn view_cursor_instruction_card(&self) -> Element<'_, Message> {
        let (_tok, inspected) = self.doc.inspected_token_and_instruction();
        let Some(ins) = inspected else {
            return container(
                text("Place the cursor on any Tengwar glyph to inspect its carrier, combining tehta, wiping rules, and runtime mutation state.")
                    .size(11.5)
                    .color(TEXT_DIM),
            )
            .padding([10, 10])
            .width(Length::Fill)
            .style(card_container)
            .into();
        };

        let base_info = lookup_tengwa(ins.base_tengwa);
        let base_label = base_info.map_or("CSUR Tengwa", |b| b.name);
        let cat_col = syntax_color(ins.kind.category());
        let glyph = ins.kind.encode_on_carrier(ins.base_tengwa);

        let runtime_slot = self
            .vm
            .as_ref()
            .and_then(|vm| vm.instructions().get(ins.index));

        let mut details = column![
            row![
                container(
                    text(glyph)
                        .font(TENGWAR_FONT)
                        .shaping(Shaping::Advanced)
                        .size(38)
                        .color(cat_col),
                )
                .width(Length::Fixed(54.0))
                .align_x(Alignment::Center),
                column![
                    text(format!("{} · {}", ins.kind.mnemonic(), ins.kind.title()))
                        .size(13)
                        .color(TEXT_PRIMARY),
                    text(format!(
                        "Carrier: {} (U+{:04X})",
                        base_label, ins.base_tengwa as u32
                    ))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(TEXT_SECONDARY),
                    text(match ins.original_tehta {
                        Some(t) => format!("Tehta: {} ({})", t.tengwar_name(), t.hex_codepoints()),
                        None => "Tehta: None (Unmarked Prose Carrier)".to_string(),
                    })
                    .size(10.5)
                    .font(Font::MONOSPACE)
                    .color(TEXT_DIM),
                ]
                .spacing(2),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text(ins.kind.specification_text())
                .size(11.5)
                .color(TEXT_SECONDARY),
        ]
        .spacing(6);

        if let Some(wipe) = ins.kind.wiping_effect() {
            details = details.push(
                text(format!("⚠ Dual-Type Wiping: {wipe}"))
                    .size(11)
                    .color(STATUS_WARN),
            );
        }

        let entropy_line = if ins.kind.is_entropy_mutable() {
            "Entropy: Mutable (decays into 1 of 10 ops after execution)"
        } else {
            "Entropy: IMMUNE (never mutates, never mutated into)"
        };
        details = details.push(text(entropy_line).size(10.5).font(Font::MONOSPACE).color(
            if ins.kind.is_entropy_mutable() {
                TEXT_DIM
            } else {
                STATUS_OK
            },
        ));

        if let Some(peer) = ins.matching_loop_peer {
            details = details.push(
                text(format!("Loop Peer: Instruction #{peer}"))
                    .size(10.5)
                    .font(Font::MONOSPACE)
                    .color(ACCENT_GOLD),
            );
        }

        if let Some(slot) = runtime_slot
            && slot.is_mutated()
        {
            details = details.push(
                row![
                    text(slot.live_glyph())
                        .font(TENGWAR_FONT)
                        .shaping(Shaping::Advanced)
                        .size(22)
                        .color(MUTATION_EMBER),
                    text(format!(
                        "Runtime Meltdown ({}×): now {}",
                        slot.mutation_count,
                        slot.current_kind.title()
                    ))
                    .size(11)
                    .color(MUTATION_EMBER),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            );
        }

        container(details)
            .padding([9, 10])
            .width(Length::Fill)
            .style(highlighted_card_container)
            .into()
    }

    fn view_vm_telemetry_card(&self) -> Element<'_, Message> {
        let (status_str, step_count, ip_str, active_dim, coord_str, cell_str, mut_count) =
            match &self.vm {
                Some(vm) => {
                    let ip_txt = match vm.current_instruction() {
                        Some(ins) => format!("#{} ({})", ins.index, ins.current_kind.mnemonic()),
                        None => "END".to_string(),
                    };
                    (
                        vm.status().label(),
                        vm.step_count(),
                        ip_txt,
                        vm.pointer().active_dimension(),
                        vm.pointer().coord().to_string(),
                        vm.current_cell().inspector_summary(),
                        vm.mutations().len(),
                    )
                }
                None => (
                    "Idle".to_string(),
                    0,
                    "-".to_string(),
                    0,
                    "origin".to_string(),
                    "int 0".to_string(),
                    0,
                ),
            };

        let mut profile_controls = column![
            row![
                button(text(self.vm_config.entropy_mode.label()).size(10.5))
                    .on_press(Message::CycleEntropyMode)
                    .style(subtle_button)
                    .padding([3, 7]),
                if matches!(self.vm_config.entropy_mode, EntropyMode::Seeded(_)) {
                    Element::from(
                        text_input("Seed", &self.seed_text)
                            .on_input(Message::SeedInputChanged)
                            .size(11)
                            .width(Length::Fixed(64.0))
                            .style(dark_text_input),
                    )
                } else {
                    horizontal_space().into()
                },
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            row![
                button(text(self.vm_config.bounds_policy.label()).size(10.5))
                    .on_press(Message::CycleBoundsPolicy)
                    .style(subtle_button)
                    .padding([3, 7]),
                button(
                    text(if self.vm_config.skip_nops_on_step {
                        "Step: Skip NOPs"
                    } else {
                        "Step: Include NOPs"
                    })
                    .size(10.5)
                )
                .on_press(Message::ToggleSkipNops)
                .style(subtle_button)
                .padding([3, 7]),
            ]
            .spacing(5),
        ]
        .spacing(5);

        let telemetry = column![
            text(format!("Status : {status_str}"))
                .size(11.5)
                .font(Font::MONOSPACE)
                .color(ACCENT_GOLD),
            text(format!("Steps  : {step_count}   │ IP: {ip_str}"))
                .size(11)
                .font(Font::MONOSPACE)
                .color(TEXT_PRIMARY),
            text(format!("Axis   : Dimension d{active_dim}"))
                .size(11)
                .font(Font::MONOSPACE)
                .color(TEXT_SECONDARY),
            text(format!("Coord  : {coord_str}"))
                .size(11)
                .font(Font::MONOSPACE)
                .color(TEXT_SECONDARY),
            text(format!("Cell   : {cell_str}"))
                .size(11)
                .font(Font::MONOSPACE)
                .color(STATUS_OK),
            text(format!("Decays : {mut_count} post-exec mutations"))
                .size(10.5)
                .font(Font::MONOSPACE)
                .color(MUTATION_EMBER),
        ]
        .spacing(3);

        profile_controls = profile_controls.push(telemetry);

        container(profile_controls)
            .padding([8, 10])
            .width(Length::Fill)
            .style(card_container)
            .into()
    }

    fn view_nonzero_cells_card(&self) -> Element<'_, Message> {
        let entries = self
            .vm
            .as_ref()
            .map(|vm| vm.memory().non_zero_cells())
            .unwrap_or_default();

        if entries.is_empty() {
            return container(
                text("All infinite tensor cells currently hold default state ((empty), int 0).")
                    .size(11)
                    .color(TEXT_DIM),
            )
            .padding([8, 10])
            .width(Length::Fill)
            .style(card_container)
            .into();
        }

        let mut list = column![].spacing(3);
        for (coord, cell) in entries.into_iter().take(24) {
            list = list.push(
                text(format!("{} → {}", coord, cell.inspector_summary()))
                    .size(10.5)
                    .font(Font::MONOSPACE)
                    .color(TEXT_SECONDARY),
            );
        }

        container(list)
            .padding([8, 10])
            .width(Length::Fill)
            .style(card_container)
            .into()
    }

    fn view_bottom_console(&self) -> Element<'_, Message> {
        let diag_count = self.doc.grid().parsed.diagnostics.len();
        let history_count = self.vm.as_ref().map_or(0, |vm| vm.history().len());
        let awaiting_input = self
            .vm
            .as_ref()
            .is_some_and(|vm| matches!(vm.status(), VmStatus::AwaitingInput { .. }));

        let header = row![
            button(
                text(if awaiting_input {
                    "● Program Output & Input (ԑ Prompt!)"
                } else {
                    "Program Output & Input"
                })
                .size(11.5)
            )
            .on_press(Message::SelectConsoleTab(BottomConsoleTab::OutputAndInput))
            .style(tab_button(
                self.console_tab == BottomConsoleTab::OutputAndInput
            ))
            .padding([4, 9]),
            button(text(format!("Execution & Meltdown History ({history_count})")).size(11.5))
                .on_press(Message::SelectConsoleTab(
                    BottomConsoleTab::ExecutionHistory
                ))
                .style(tab_button(
                    self.console_tab == BottomConsoleTab::ExecutionHistory
                ))
                .padding([4, 9]),
            button(text(format!("Diagnostics ({diag_count})")).size(11.5))
                .on_press(Message::SelectConsoleTab(BottomConsoleTab::Diagnostics))
                .style(tab_button(
                    self.console_tab == BottomConsoleTab::Diagnostics
                ))
                .padding([4, 9]),
            horizontal_space(),
        ]
        .spacing(5)
        .padding([5, 10]);

        let body: Element<'_, Message> = match self.console_tab {
            BottomConsoleTab::OutputAndInput => {
                let out_text = self
                    .vm
                    .as_ref()
                    .map(|vm| vm.io().output_text())
                    .unwrap_or("");

                let output_box = container(
                    scrollable(
                        text(if out_text.is_empty() {
                            "(No output emitted yet. Use Doubled Left Curl 'з' to output current cell.)"
                        } else {
                            out_text
                        })
                        .size(13)
                        .font(Font::MONOSPACE)
                        .color(if out_text.is_empty() {
                            TEXT_DIM
                        } else {
                            TEXT_PRIMARY
                        }),
                    )
                    .height(Length::Fill),
                )
                .padding([8, 10])
                .width(Length::Fill)
                .height(Length::Fill)
                .style(card_container);

                let prompt_label = if awaiting_input {
                    "ԑ Awaiting Input (int or char):"
                } else {
                    "Pre-queue Input (ԑ):"
                };

                let input_row = row![
                    text(prompt_label)
                        .size(11.5)
                        .font(Font::MONOSPACE)
                        .color(if awaiting_input {
                            ACCENT_GOLD
                        } else {
                            TEXT_SECONDARY
                        }),
                    text_input(
                        "Enter signed integer (e.g. 42) or single character (e.g. A)…",
                        &self.console_input_text
                    )
                    .on_input(Message::ConsoleInputChanged)
                    .on_submit(Message::SubmitConsoleInput)
                    .size(12)
                    .width(Length::Fixed(380.0))
                    .style(dark_text_input),
                    button(text("Submit Input").size(11.5))
                        .on_press(Message::SubmitConsoleInput)
                        .style(if awaiting_input {
                            bronze_button
                        } else {
                            subtle_button
                        })
                        .padding([4, 10]),
                ]
                .spacing(8)
                .align_y(Alignment::Center);

                column![output_box, input_row]
                    .spacing(6)
                    .padding([4, 10])
                    .height(Length::Fill)
                    .into()
            }
            BottomConsoleTab::ExecutionHistory => {
                let mut rows = column![].spacing(3).padding([4, 10]);
                if let Some(vm) = &self.vm {
                    if vm.history().is_empty() {
                        rows = rows.push(
                            text("No instructions executed yet. Press Run (F5) or Step (F10).")
                                .size(11.5)
                                .color(TEXT_DIM),
                        );
                    } else {
                        for rec in vm.history().iter().rev().take(80) {
                            let decay_note = match rec.mutated_to {
                                Some(next) => {
                                    format!(" │ ⚡ melted → {}", next.mnemonic())
                                }
                                None => " │ immune".to_string(),
                            };
                            let out_note = match &rec.emitted_output {
                                Some(s) => format!(" │ out={s:?}"),
                                None => String::new(),
                            };
                            rows = rows.push(
                                text(format!(
                                    "Step #{:<5} IP #{:<3} {:<6} d{:<2} {:<16} cell={}{}{}",
                                    rec.step_number,
                                    rec.instruction_index,
                                    rec.executed_kind.mnemonic(),
                                    rec.active_dimension,
                                    rec.pointer_coord.to_string(),
                                    rec.cell_after.inspector_summary(),
                                    out_note,
                                    decay_note
                                ))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(TEXT_SECONDARY),
                            );
                        }
                    }
                }
                scrollable(rows).height(Length::Fill).into()
            }
            BottomConsoleTab::Diagnostics => {
                let mut rows = column![].spacing(4).padding([4, 10]);
                let diags = &self.doc.grid().parsed.diagnostics;
                if diags.is_empty() {
                    rows = rows.push(
                        text("✓ No static diagnostics. Tengwar CSUR clusters and loop delimiters are clean.")
                            .size(11.5)
                            .color(STATUS_OK),
                    );
                } else {
                    for d in diags {
                        let col = match d.severity {
                            DiagnosticSeverity::Error => STATUS_ERR,
                            DiagnosticSeverity::Warning => STATUS_WARN,
                            DiagnosticSeverity::Info => ACCENT_BRONZE,
                        };
                        rows = rows.push(
                            button(
                                text(format!(
                                    "[{}] Ln {}, Col {}: {}",
                                    d.code, d.span.line, d.span.col, d.message
                                ))
                                .size(11.5)
                                .font(Font::MONOSPACE)
                                .color(col),
                            )
                            .on_press(Message::JumpToByteOffset(d.span.byte_start))
                            .style(subtle_button)
                            .width(Length::Fill)
                            .padding([4, 8]),
                        );
                    }
                }
                scrollable(rows).height(Length::Fill).into()
            }
        };

        container(column![header, body].spacing(2))
            .width(Length::Fill)
            .height(Length::Fixed(185.0))
            .style(panel_container)
            .into()
    }

    fn view_status_bar(&self) -> Element<'_, Message> {
        let (ln, col) = self.doc.cursor_line_col_1based();
        let instr_total = self.doc.grid().parsed.instructions.len();
        let active_ops = self
            .doc
            .grid()
            .parsed
            .instructions
            .iter()
            .filter(|i| i.kind != InstructionKind::NoOp)
            .count();

        let vm_state = self
            .vm
            .as_ref()
            .map(|vm| vm.status().label())
            .unwrap_or_else(|| "Ready".to_string());

        let carrier = self.doc.default_carrier();
        let carrier_slug = lookup_tengwa(carrier).map_or("telco", |t| t.slug);
        let _ = SHORT_CARRIER;

        let bar = if self.applied().advanced {
            row![
                text(&self.status_banner).size(11.5).color(TEXT_PRIMARY),
                horizontal_space(),
                text(format!("VM: {vm_state}"))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(ACCENT_GOLD),
                text("│").color(BORDER_SUBTLE),
                text(format!("{active_ops} ops ({instr_total} tengwar)"))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(TEXT_SECONDARY),
                text("│").color(BORDER_SUBTLE),
                text(format!("Carrier: {carrier_slug}"))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(TEXT_SECONDARY),
                text("│").color(BORDER_SUBTLE),
                text(format!("Ln {ln}, Col {col}"))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(TEXT_SECONDARY),
                text("│").color(BORDER_SUBTLE),
                text("UTF-8 (CSUR U+E000) │ IDTM")
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(ACCENT_BRONZE),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .padding([5, 14])
        } else {
            row![
                text(&self.status_banner).size(11.5).color(TEXT_PRIMARY),
                horizontal_space(),
                text(format!("{active_ops} instructions · Line {ln}, Col {col}"))
                    .size(11)
                    .color(TEXT_SECONDARY),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .padding([5, 14])
        };

        container(bar)
            .width(Length::Fill)
            .style(status_bar_container)
            .into()
    }
}

fn plain_english_instruction_help(kind: InstructionKind) -> (&'static str, &'static str) {
    match kind {
        InstructionKind::NoOp => ("Unmarked Letter", "Decoration only (ignored when running)"),
        InstructionKind::MoveForward => ("Move Right (→)", "Step one cell forward"),
        InstructionKind::MoveBackward => ("Move Left (←)", "Step one cell backward"),
        InstructionKind::IncrementDimension => {
            ("Next Dimension (↑)", "Move up to the next dimension")
        }
        InstructionKind::DecrementDimension => {
            ("Prev Dimension (↓)", "Move down to the previous dimension")
        }
        InstructionKind::IncrementChar => {
            ("Next Letter (+1)", "Advance cell letter (clears number)")
        }
        InstructionKind::DecrementChar => {
            ("Prev Letter (-1)", "Step cell letter back (clears number)")
        }
        InstructionKind::IncrementInt => ("Add 1 (+1)", "Add 1 to cell number (clears letter)"),
        InstructionKind::DecrementInt => (
            "Subtract 1 (-1)",
            "Subtract 1 from cell number (clears letter)",
        ),
        InstructionKind::LoopStart => ("Start Loop [", "Repeat until current cell is empty / 0"),
        InstructionKind::LoopEnd => ("End Loop ]", "Jump back to matching Start Loop ["),
        InstructionKind::Output => ("Print Output", "Show current cell's letter or number"),
        InstructionKind::Input => ("Ask for Input", "Pause and ask you for a letter or number"),
    }
}

#[cfg(test)]
mod morph_tests {
    use super::{Region, SheetLayout};

    #[test]
    fn opening_drawer_moves_editor_not_toolbar() {
        let a = SheetLayout {
            guide: true,
            drawer: false,
            inspector: false,
            console: true,
            find: false,
            advanced: false,
        };
        let b = SheetLayout { drawer: true, ..a };
        assert!(a.disturbs(&b, Region::Drawer));
        assert!(a.disturbs(&b, Region::Editor));
        assert!(!a.disturbs(&b, Region::Toolbar));
        assert!(!a.disturbs(&b, Region::Console));
        assert!(!a.disturbs(&a, Region::Editor));
    }
}
