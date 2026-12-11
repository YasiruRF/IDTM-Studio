use std::collections::{BTreeMap, HashMap};
use std::fmt;

use idtm_core::CellChar;
use serde::{Deserialize, Serialize};

/// Canonical sparse coordinate in IDTM's countably infinite-dimensional memory tensor.
///
/// Only non-zero coordinates are stored (`axis_index -> coordinate`), so the infinite origin
/// `(0, 0, 0, ...)` allocates zero entries and equality/hashing remain canonical.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct SparseCoord {
    axes: BTreeMap<i128, i128>,
}

impl SparseCoord {
    pub fn origin() -> Self {
        Self::default()
    }

    pub fn get(&self, dimension: i128) -> i128 {
        self.axes.get(&dimension).copied().unwrap_or(0)
    }

    pub fn set(&mut self, dimension: i128, value: i128) {
        if value == 0 {
            self.axes.remove(&dimension);
        } else {
            self.axes.insert(dimension, value);
        }
    }

    pub fn is_origin(&self) -> bool {
        self.axes.is_empty()
    }

    pub fn non_zero_axes(&self) -> &BTreeMap<i128, i128> {
        &self.axes
    }

    /// Projects this infinite-dimensional coordinate onto a 2D slice `(dim_x, dim_y)`,
    /// returning `Some((x, y))` only if all *other* axes match `reference_other_axes`.
    pub fn project_slice(
        &self,
        dim_x: i128,
        dim_y: i128,
        reference: &SparseCoord,
    ) -> Option<(i128, i128)> {
        for (&axis, &val) in &self.axes {
            if axis != dim_x && axis != dim_y && reference.get(axis) != val {
                return None;
            }
        }
        for (&axis, &val) in &reference.axes {
            if axis != dim_x && axis != dim_y && self.get(axis) != val {
                return None;
            }
        }
        Some((self.get(dim_x), self.get(dim_y)))
    }
}

impl fmt::Display for SparseCoord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.axes.is_empty() {
            return write!(f, "origin (all 0)");
        }
        write!(f, "[")?;
        for (idx, (dim, pos)) in self.axes.iter().enumerate() {
            if idx > 0 {
                write!(f, ", ")?;
            }
            write!(f, "d{dim}:{pos}")?;
        }
        write!(f, "]")
    }
}

/// Dual-type IDTM memory cell enforcing strict mutual exclusion (wiping) between `char` and `int`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Cell {
    char_slot: CellChar,
    int_slot: i128,
}

impl Cell {
    #[inline]
    pub const fn new() -> Self {
        Self {
            char_slot: CellChar::Empty,
            int_slot: 0,
        }
    }

    #[inline]
    pub const fn char_value(&self) -> CellChar {
        self.char_slot
    }

    #[inline]
    pub const fn int_value(&self) -> i128 {
        self.int_slot
    }

    /// Per IDTM spec (`ˀ` loop condition): cell is zero iff `char == (empty)` AND `int == 0`.
    #[inline]
    pub const fn is_default_zero(&self) -> bool {
        self.char_slot.is_empty() && self.int_slot == 0
    }

    /// `.` (above): Set `int` value to `0`, then increment `char` value along the 90-state ring.
    pub fn increment_char(&mut self) {
        self.int_slot = 0;
        self.char_slot = self.char_slot.increment();
    }

    /// `/` (above): Set `int` value to `0`, then decrement `char` value along the 90-state ring.
    pub fn decrement_char(&mut self) {
        self.int_slot = 0;
        self.char_slot = self.char_slot.decrement();
    }

    /// `..` (above): Set `char` value to `(empty)`, then increment `int` value by `1`.
    pub fn increment_int(&mut self) {
        self.char_slot = CellChar::Empty;
        self.int_slot = self.int_slot.saturating_add(1);
    }

    /// `//` (above): Set `char` value to `(empty)`, then decrement `int` value by `1`.
    pub fn decrement_int(&mut self) {
        self.char_slot = CellChar::Empty;
        self.int_slot = self.int_slot.saturating_sub(1);
    }

    /// Empties both slots (`char = (empty), int = 0`).
    pub fn clear(&mut self) {
        self.char_slot = CellChar::Empty;
        self.int_slot = 0;
    }

    /// Assigns an integer input after wiping the character slot.
    pub fn set_int(&mut self, value: i128) {
        self.char_slot = CellChar::Empty;
        self.int_slot = value;
    }

    /// Assigns a character input after wiping the integer slot to `0`.
    pub fn set_char(&mut self, ch: CellChar) {
        self.int_slot = 0;
        self.char_slot = ch;
    }

    /// Formats the output emitted by `з` (Doubled Left Curl):
    /// *"If the char value is (empty), output the int value of the current cell. Otherwise, output the char value."*
    pub fn format_output(&self) -> String {
        match self.char_slot.as_char() {
            Some(c) => c.to_string(),
            None => self.int_slot.to_string(),
        }
    }

    /// Concise summary for the visualiser inspector.
    pub fn inspector_summary(&self) -> String {
        match self.char_slot.as_char() {
            Some(' ') => "char ' ' (space)".to_string(),
            Some(c) => format!("char '{c}' (ring #{})", self.char_slot.ring_index()),
            None => format!("int {}", self.int_slot),
        }
    }
}

/// Sparse infinite-dimensional memory store.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InfiniteMemory {
    cells: HashMap<SparseCoord, Cell>,
    max_allocated_cells: usize,
}

impl InfiniteMemory {
    pub fn new(max_allocated_cells: usize) -> Self {
        Self {
            cells: HashMap::new(),
            max_allocated_cells,
        }
    }

    pub fn read(&self, coord: &SparseCoord) -> Cell {
        self.cells.get(coord).copied().unwrap_or_default()
    }

    pub fn mutate<F>(&mut self, coord: &SparseCoord, f: F) -> Result<Cell, MemoryLimitError>
    where
        F: FnOnce(&mut Cell),
    {
        let mut cell = self.read(coord);
        f(&mut cell);
        if cell.is_default_zero() {
            self.cells.remove(coord);
        } else {
            if !self.cells.contains_key(coord) && self.cells.len() >= self.max_allocated_cells {
                return Err(MemoryLimitError {
                    limit: self.max_allocated_cells,
                });
            }
            self.cells.insert(coord.clone(), cell);
        }
        Ok(cell)
    }

    pub fn active_cell_count(&self) -> usize {
        self.cells.len()
    }

    pub fn non_zero_cells(&self) -> Vec<(SparseCoord, Cell)> {
        let mut entries: Vec<(SparseCoord, Cell)> = self
            .cells
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0));
        entries
    }

    pub fn clear(&mut self) {
        self.cells.clear();
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("allocated non-zero cell limit ({limit}) exceeded")]
pub struct MemoryLimitError {
    pub limit: usize,
}
