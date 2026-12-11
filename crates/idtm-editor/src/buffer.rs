use std::collections::VecDeque;
use std::path::PathBuf;

use idtm_complete::{CompletionEngine, CompletionItem, CompletionResponse};
use idtm_core::{
    DecodedInstruction, InstructionKind, SHORT_CARRIER, TehtaKind, Token, is_base_tengwa,
};
use ropey::Rope;

use crate::grid::{EditorVisualGrid, VisualCell, VisualCellKind};
use crate::search::{FindQuery, SearchMatch, find_all, replace_all_literal};

const MAX_UNDO_SNAPSHOTS: usize = 256;

#[derive(Debug, Clone)]
struct UndoSnapshot {
    text: String,
    cursor_byte: usize,
    selection_anchor: Option<usize>,
}

/// Complete pure-Rust IDTM Tengwar Editor document model.
///
/// Combines a UTF-8 `ropey::Rope`, cluster-safe visual cell grid, multi-level undo/redo,
/// selection & clipboard primitives, Unicode + Instruction-aware find/replace, and live
/// integration with `idtm-complete`'s 4-mode Autocomplete Engine.
#[derive(Debug, Clone)]
pub struct EditorDocument {
    rope: Rope,
    text_cache: String,
    grid: EditorVisualGrid,
    cursor_byte: usize,
    selection_anchor: Option<usize>,
    preferred_col: Option<usize>,
    file_path: Option<PathBuf>,
    dirty: bool,
    undo_stack: VecDeque<UndoSnapshot>,
    redo_stack: Vec<UndoSnapshot>,
    completion_engine: CompletionEngine,
    completions: CompletionResponse,
    completion_visible: bool,
    selected_completion: usize,
}

impl Default for EditorDocument {
    fn default() -> Self {
        Self::new(String::new(), None)
    }
}

impl EditorDocument {
    pub fn new(initial_text: String, file_path: Option<PathBuf>) -> Self {
        let rope = Rope::from_str(&initial_text);
        let grid = EditorVisualGrid::build(&initial_text);
        let completion_engine = CompletionEngine::new(SHORT_CARRIER);
        Self {
            rope,
            text_cache: initial_text,
            grid,
            cursor_byte: 0,
            selection_anchor: None,
            preferred_col: None,
            file_path,
            dirty: false,
            undo_stack: VecDeque::with_capacity(64),
            redo_stack: Vec::new(),
            completion_engine,
            completions: CompletionResponse::default(),
            completion_visible: false,
            selected_completion: 0,
        }
    }

    pub fn set_content(&mut self, text: String, file_path: Option<PathBuf>) {
        self.rope = Rope::from_str(&text);
        self.grid = EditorVisualGrid::build(&text);
        self.text_cache = text;
        self.cursor_byte = 0;
        self.selection_anchor = None;
        self.preferred_col = None;
        self.file_path = file_path;
        self.dirty = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.dismiss_completions();
    }

    pub fn text(&self) -> &str {
        &self.text_cache
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn grid(&self) -> &EditorVisualGrid {
        &self.grid
    }

    pub const fn cursor_byte(&self) -> usize {
        self.cursor_byte
    }

    /// Returns 1-based `(line, visual_col)` for status bar display.
    pub fn cursor_line_col_1based(&self) -> (usize, usize) {
        let (l, c) = self.grid.byte_to_line_col(self.cursor_byte);
        (l + 1, c + 1)
    }

    /// Returns 0-based `(line, visual_col)` for canvas layout.
    pub fn cursor_line_col_0based(&self) -> (usize, usize) {
        self.grid.byte_to_line_col(self.cursor_byte)
    }

    pub fn file_path(&self) -> Option<&PathBuf> {
        self.file_path.as_ref()
    }

    pub fn set_file_path(&mut self, path: PathBuf) {
        self.file_path = Some(path);
    }

    pub const fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn mark_saved(&mut self) {
        self.dirty = false;
    }

    pub fn set_default_carrier(&mut self, carrier: char) {
        self.completion_engine.set_default_carrier(carrier);
    }

    pub const fn default_carrier(&self) -> char {
        self.completion_engine.default_carrier()
    }

    /// Ordered UTF-8 byte range `Some((start, end))` if a non-empty selection is active.
    pub fn selection_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_anchor?;
        if anchor == self.cursor_byte {
            None
        } else if anchor < self.cursor_byte {
            Some((anchor, self.cursor_byte))
        } else {
            Some((self.cursor_byte, anchor))
        }
    }

    pub fn selected_text(&self) -> Option<&str> {
        let (start, end) = self.selection_range()?;
        Some(&self.text_cache[start..end])
    }

    pub fn select_all(&mut self) {
        self.selection_anchor = Some(0);
        self.cursor_byte = self.text_cache.len();
        self.preferred_col = None;
        self.dismiss_completions();
    }

    pub fn set_cursor_byte(&mut self, byte_offset: usize, extend_selection: bool) {
        let clamped = self.snap_to_cell_boundary(byte_offset);
        if extend_selection {
            if self.selection_anchor.is_none() {
                self.selection_anchor = Some(self.cursor_byte);
            }
        } else {
            self.selection_anchor = None;
        }
        self.cursor_byte = clamped;
        self.preferred_col = None;
        self.dismiss_completions();
    }

    /// Returns the token or instruction currently under or immediately before the cursor for the Inspector panel.
    pub fn inspected_token_and_instruction(&self) -> (Option<&Token>, Option<&DecodedInstruction>) {
        let tok = self.grid.parsed.token_at_byte(self.cursor_byte);
        let ins = tok
            .and_then(|t| t.instruction_index)
            .and_then(|idx| self.grid.parsed.instructions.get(idx));
        (tok, ins)
    }

    // --- Editing Operations ---

    /// Inserts arbitrary UTF-8 text at the cursor (replacing any active selection) and refreshes autocomplete.
    pub fn insert_text(&mut self, text: &str) {
        if text.is_empty() && self.selection_range().is_none() {
            return;
        }
        self.push_undo_snapshot();
        let (start, end) = self
            .selection_range()
            .unwrap_or((self.cursor_byte, self.cursor_byte));
        self.splice_bytes(start, end, text);
        self.cursor_byte = start + text.len();
        self.selection_anchor = None;
        self.preferred_col = None;
        self.refresh_completions(false);
    }

    /// Inserts a base Tengwa character from the Symbol Palette.
    pub fn insert_base_tengwa(&mut self, tengwa: char) {
        if is_base_tengwa(tengwa) {
            let mut buf = [0u8; 4];
            let s = tengwa.encode_utf8(&mut buf).to_string();
            self.insert_text(&s);
        }
    }

    /// Smart Symbol Palette Tehta insertion:
    /// - If the cell immediately preceding the cursor is a `Tengwa` cluster (and there is no selection),
    ///   replaces or attaches `tehta` directly on that base Tengwa!
    /// - Otherwise, inserts `default_carrier + tehta` as a complete standalone instruction glyph!
    pub fn apply_or_insert_tehta(&mut self, tehta: Option<TehtaKind>) {
        if self.selection_range().is_some() {
            let glyph = match tehta {
                Some(t) => t.instruction().encode_on_carrier(self.default_carrier()),
                None => self.default_carrier().to_string(),
            };
            self.insert_text(&glyph);
            self.dismiss_completions();
            return;
        }

        if let Some(prev_cell) = self.cell_immediately_before_cursor().cloned()
            && let VisualCellKind::Tengwa { base, .. } = prev_cell.kind
        {
            self.push_undo_snapshot();
            let replacement = match tehta {
                Some(t) => t.instruction().encode_on_carrier(base),
                None => base.to_string(),
            };
            self.splice_bytes(prev_cell.byte_start, prev_cell.byte_end, &replacement);
            self.cursor_byte = prev_cell.byte_start + replacement.len();
            self.selection_anchor = None;
            self.preferred_col = None;
            self.dismiss_completions();
            return;
        }

        // No preceding Tengwa: insert on default carrier
        let glyph = match tehta {
            Some(t) => t.instruction().encode_on_carrier(self.default_carrier()),
            None => self.default_carrier().to_string(),
        };
        self.insert_text(&glyph);
        self.dismiss_completions();
    }

    /// Inserts a complete `(carrier + instruction tehta)` glyph at the cursor.
    pub fn insert_instruction(&mut self, kind: InstructionKind) {
        let glyph = kind.encode_on_carrier(self.default_carrier());
        self.insert_text(&glyph);
        self.dismiss_completions();
    }

    /// Deletes the active selection or the entire visual cell (`Tengwa + Tehta`) preceding the cursor.
    /// If `peel_tehta_only` is `true` and the preceding cell is a marked Tengwa, removes only its tehta!
    pub fn backspace(&mut self, peel_tehta_only: bool) {
        if let Some((start, end)) = self.selection_range() {
            self.push_undo_snapshot();
            self.splice_bytes(start, end, "");
            self.cursor_byte = start;
            self.selection_anchor = None;
            self.preferred_col = None;
            self.refresh_completions(false);
            return;
        }

        if self.cursor_byte == 0 {
            return;
        }

        if let Some(prev_cell) = self.cell_immediately_before_cursor().cloned() {
            self.push_undo_snapshot();
            if peel_tehta_only
                && let VisualCellKind::Tengwa {
                    base,
                    tehta: Some(_),
                    ..
                } = prev_cell.kind
            {
                let bare = base.to_string();
                self.splice_bytes(prev_cell.byte_start, prev_cell.byte_end, &bare);
                self.cursor_byte = prev_cell.byte_start + bare.len();
            } else {
                self.splice_bytes(prev_cell.byte_start, prev_cell.byte_end, "");
                self.cursor_byte = prev_cell.byte_start;
            }
            self.preferred_col = None;
            self.refresh_completions(false);
            return;
        }

        // Deleting a newline across lines
        let (line_idx, _) = self.grid.byte_to_line_col(self.cursor_byte);
        if line_idx > 0 {
            self.push_undo_snapshot();
            let prev_content_end = self.grid.lines[line_idx - 1].content_byte_end;
            let cur_start = self.cursor_byte;
            self.splice_bytes(prev_content_end, cur_start, "");
            self.cursor_byte = prev_content_end;
            self.preferred_col = None;
            self.dismiss_completions();
        }
    }

    /// Forward-deletes the active selection or the visual cell at the cursor.
    pub fn delete_forward(&mut self) {
        if let Some((start, end)) = self.selection_range() {
            self.push_undo_snapshot();
            self.splice_bytes(start, end, "");
            self.cursor_byte = start;
            self.selection_anchor = None;
            self.preferred_col = None;
            self.refresh_completions(false);
            return;
        }

        if self.cursor_byte >= self.text_cache.len() {
            return;
        }

        let (line_idx, col_idx) = self.grid.byte_to_line_col(self.cursor_byte);
        let range_to_remove = {
            let line = &self.grid.lines[line_idx];
            if let Some(cell) = line.cells.get(col_idx) {
                Some((cell.byte_start, cell.byte_end))
            } else if line.full_byte_end > line.content_byte_end {
                Some((line.content_byte_end, line.full_byte_end))
            } else {
                None
            }
        };
        if let Some((s, e)) = range_to_remove {
            self.push_undo_snapshot();
            self.splice_bytes(s, e, "");
            self.cursor_byte = s;
        }
        self.preferred_col = None;
        self.refresh_completions(false);
    }

    pub fn delete_selection(&mut self) -> Option<String> {
        let (start, end) = self.selection_range()?;
        let removed = self.text_cache[start..end].to_string();
        self.push_undo_snapshot();
        self.splice_bytes(start, end, "");
        self.cursor_byte = start;
        self.selection_anchor = None;
        self.preferred_col = None;
        self.dismiss_completions();
        Some(removed)
    }

    // --- Cluster-Safe Cursor Navigation ---

    pub fn move_left(&mut self, extend_selection: bool) {
        if !extend_selection && let Some((start, _)) = self.selection_range() {
            self.cursor_byte = start;
            self.selection_anchor = None;
            self.preferred_col = None;
            self.dismiss_completions();
            return;
        }

        let target = if let Some(prev) = self.cell_immediately_before_cursor() {
            prev.byte_start
        } else {
            let (line_idx, _) = self.grid.byte_to_line_col(self.cursor_byte);
            if line_idx > 0 {
                self.grid.lines[line_idx - 1].content_byte_end
            } else {
                0
            }
        };
        self.set_cursor_byte(target, extend_selection);
    }

    pub fn move_right(&mut self, extend_selection: bool) {
        if !extend_selection && let Some((_, end)) = self.selection_range() {
            self.cursor_byte = end;
            self.selection_anchor = None;
            self.preferred_col = None;
            self.dismiss_completions();
            return;
        }

        let (line_idx, col_idx) = self.grid.byte_to_line_col(self.cursor_byte);
        let line = &self.grid.lines[line_idx];
        let target = if let Some(cell) = line.cells.get(col_idx) {
            cell.byte_end
        } else if line_idx + 1 < self.grid.lines.len() {
            self.grid.lines[line_idx + 1].byte_start
        } else {
            self.text_cache.len()
        };
        self.set_cursor_byte(target, extend_selection);
    }

    pub fn move_up(&mut self, extend_selection: bool) {
        let (line_idx, col_idx) = self.grid.byte_to_line_col(self.cursor_byte);
        let desired_col = self.preferred_col.unwrap_or(col_idx);
        let target = if line_idx > 0 {
            self.grid.line_col_to_byte(line_idx - 1, desired_col)
        } else {
            0
        };
        self.set_cursor_byte(target, extend_selection);
        self.preferred_col = Some(desired_col);
    }

    pub fn move_down(&mut self, extend_selection: bool) {
        let (line_idx, col_idx) = self.grid.byte_to_line_col(self.cursor_byte);
        let desired_col = self.preferred_col.unwrap_or(col_idx);
        let target = if line_idx + 1 < self.grid.lines.len() {
            self.grid.line_col_to_byte(line_idx + 1, desired_col)
        } else {
            self.text_cache.len()
        };
        self.set_cursor_byte(target, extend_selection);
        self.preferred_col = Some(desired_col);
    }

    pub fn move_home(&mut self, extend_selection: bool) {
        let (line_idx, _) = self.grid.byte_to_line_col(self.cursor_byte);
        let target = self.grid.lines[line_idx].byte_start;
        self.set_cursor_byte(target, extend_selection);
    }

    pub fn move_end(&mut self, extend_selection: bool) {
        let (line_idx, _) = self.grid.byte_to_line_col(self.cursor_byte);
        let target = self.grid.lines[line_idx].content_byte_end;
        self.set_cursor_byte(target, extend_selection);
    }

    // --- Undo / Redo ---

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop_back() else {
            return false;
        };
        self.redo_stack.push(self.current_snapshot());
        self.restore_snapshot(prev);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        if self.undo_stack.len() >= MAX_UNDO_SNAPSHOTS {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(self.current_snapshot());
        self.restore_snapshot(next);
        true
    }

    // --- Find & Replace ---

    pub fn find_matches(&self, query: &FindQuery) -> Vec<SearchMatch> {
        find_all(&self.text_cache, query)
    }

    pub fn jump_to_next_match(&mut self, query: &FindQuery) -> Option<SearchMatch> {
        let matches = self.find_matches(query);
        if matches.is_empty() {
            return None;
        }
        let hit = matches
            .iter()
            .copied()
            .find(|m| {
                m.byte_start >= self.cursor_byte
                    && Some((m.byte_start, m.byte_end)) != self.selection_range()
            })
            .unwrap_or(matches[0]);
        self.selection_anchor = Some(hit.byte_start);
        self.cursor_byte = hit.byte_end;
        self.preferred_col = None;
        self.dismiss_completions();
        Some(hit)
    }

    pub fn replace_current_or_next(&mut self, query: &FindQuery, replacement: &str) -> usize {
        if let Some((sel_start, sel_end)) = self.selection_range() {
            let matches = self.find_matches(query);
            if matches
                .iter()
                .any(|m| m.byte_start == sel_start && m.byte_end == sel_end)
            {
                self.push_undo_snapshot();
                self.splice_bytes(sel_start, sel_end, replacement);
                self.cursor_byte = sel_start + replacement.len();
                self.selection_anchor = None;
                let _ = self.jump_to_next_match(query);
                return 1;
            }
        }
        if self.jump_to_next_match(query).is_some() {
            return self.replace_current_or_next(query, replacement);
        }
        0
    }

    pub fn replace_all(&mut self, query: &FindQuery, replacement: &str) -> usize {
        let (updated, count) = replace_all_literal(&self.text_cache, query, replacement);
        if count > 0 {
            self.push_undo_snapshot();
            self.rope = Rope::from_str(&updated);
            self.grid = EditorVisualGrid::build(&updated);
            self.text_cache = updated;
            self.cursor_byte = self.cursor_byte.min(self.text_cache.len());
            self.selection_anchor = None;
            self.dirty = true;
            self.dismiss_completions();
        }
        count
    }

    // --- Dedicated Autocomplete Lifecycle ---

    pub fn trigger_completions_explicit(&mut self) {
        self.refresh_completions(true);
    }

    pub fn dismiss_completions(&mut self) {
        self.completion_visible = false;
        self.selected_completion = 0;
    }

    pub const fn is_completion_visible(&self) -> bool {
        self.completion_visible
    }

    pub fn completions(&self) -> &CompletionResponse {
        &self.completions
    }

    pub const fn selected_completion_index(&self) -> usize {
        self.selected_completion
    }

    pub fn select_next_completion(&mut self) {
        if !self.completions.items.is_empty() {
            self.selected_completion =
                (self.selected_completion + 1) % self.completions.items.len();
        }
    }

    pub fn select_prev_completion(&mut self) {
        if !self.completions.items.is_empty() {
            if self.selected_completion == 0 {
                self.selected_completion = self.completions.items.len() - 1;
            } else {
                self.selected_completion -= 1;
            }
        }
    }

    pub fn accept_selected_completion(&mut self) -> bool {
        self.accept_completion_at(self.selected_completion)
    }

    pub fn accept_completion_at(&mut self, index: usize) -> bool {
        if !self.completion_visible {
            return false;
        }
        let Some(item): Option<CompletionItem> = self.completions.items.get(index).cloned() else {
            return false;
        };
        self.push_undo_snapshot();
        self.splice_bytes(item.replace_start, item.replace_end, &item.insert_text);
        self.cursor_byte = (item.replace_start + item.insert_text.len())
            .saturating_sub(item.cursor_backtrack_bytes);
        self.selection_anchor = None;
        self.preferred_col = None;
        self.dismiss_completions();
        true
    }

    // --- Internal Helpers ---

    fn refresh_completions(&mut self, explicit: bool) {
        self.completions =
            self.completion_engine
                .complete(&self.text_cache, self.cursor_byte, explicit);
        self.completion_visible = !self.completions.items.is_empty();
        if self.selected_completion >= self.completions.items.len() {
            self.selected_completion = 0;
        }
    }

    fn current_snapshot(&self) -> UndoSnapshot {
        UndoSnapshot {
            text: self.text_cache.clone(),
            cursor_byte: self.cursor_byte,
            selection_anchor: self.selection_anchor,
        }
    }

    fn push_undo_snapshot(&mut self) {
        if self.undo_stack.len() >= MAX_UNDO_SNAPSHOTS {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(self.current_snapshot());
        self.redo_stack.clear();
    }

    fn restore_snapshot(&mut self, snap: UndoSnapshot) {
        self.rope = Rope::from_str(&snap.text);
        self.grid = EditorVisualGrid::build(&snap.text);
        self.text_cache = snap.text;
        self.cursor_byte = snap.cursor_byte.min(self.text_cache.len());
        self.selection_anchor = snap.selection_anchor.map(|a| a.min(self.text_cache.len()));
        self.preferred_col = None;
        self.dirty = true;
        self.dismiss_completions();
    }

    fn splice_bytes(&mut self, start_byte: usize, end_byte: usize, replacement: &str) {
        let start_char = self.rope.byte_to_char(start_byte);
        let end_char = self.rope.byte_to_char(end_byte);
        if start_char < end_char {
            self.rope.remove(start_char..end_char);
        }
        if !replacement.is_empty() {
            self.rope.insert(start_char, replacement);
        }
        self.text_cache = self.rope.to_string();
        self.grid = EditorVisualGrid::build(&self.text_cache);
        self.dirty = true;
    }

    fn cell_immediately_before_cursor(&self) -> Option<&VisualCell> {
        let (line_idx, _) = self.grid.byte_to_line_col(self.cursor_byte);
        let line = &self.grid.lines[line_idx];
        line.cells.iter().find(|c| c.byte_end == self.cursor_byte)
    }

    fn snap_to_cell_boundary(&self, byte_offset: usize) -> usize {
        let clamped = byte_offset.min(self.text_cache.len());
        let (line_idx, _) = self.grid.byte_to_line_col(clamped);
        let line = &self.grid.lines[line_idx];
        for cell in &line.cells {
            if clamped > cell.byte_start && clamped < cell.byte_end {
                return cell.byte_start;
            }
        }
        clamped
    }
}
