use serde::{Deserialize, Serialize};

use crate::memory::SparseCoord;

/// Policy governing lower-bound (`< 0`) coordinate and dimension movements.
///
/// The 2014 IDTM specification labels both dimensions and cell indices `0 to ∞`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BoundsPolicy {
    /// Halts with a runtime underflow error if pointer position or dimension index drops below `0`.
    #[default]
    StrictNonNegative,
    /// Clamps pointer positions and dimension indices at `0` without halting.
    ClampAtZero,
    /// Allows arbitrary negative coordinates (`-∞ to ∞`).
    SignedUnbounded,
}

impl BoundsPolicy {
    pub const fn label(self) -> &'static str {
        match self {
            Self::StrictNonNegative => "Strict (0..∞, error < 0)",
            Self::ClampAtZero => "Clamped (0..∞, clamp at 0)",
            Self::SignedUnbounded => "Signed (-∞..∞)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, Serialize, Deserialize)]
pub enum PointerError {
    #[error(
        "pointer underflow in dimension {dimension}: cannot move backward from cell 0 under Strict (0..∞) bounds"
    )]
    CoordinateUnderflow { dimension: i128 },
    #[error(
        "dimension underflow: cannot decrement active dimension below 0 under Strict (0..∞) bounds"
    )]
    DimensionUnderflow,
}

/// Manages the IDTM pointer's active movement dimension and infinite-dimensional coordinate vector.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PointerState {
    active_dimension: i128,
    coord: SparseCoord,
}

impl PointerState {
    pub fn new() -> Self {
        Self {
            active_dimension: 0,
            coord: SparseCoord::origin(),
        }
    }

    pub fn reset(&mut self) {
        self.active_dimension = 0;
        self.coord = SparseCoord::origin();
    }

    #[inline]
    pub const fn active_dimension(&self) -> i128 {
        self.active_dimension
    }

    #[inline]
    pub const fn coord(&self) -> &SparseCoord {
        &self.coord
    }

    /// Position of the pointer along the currently active dimension.
    #[inline]
    pub fn active_axis_position(&self) -> i128 {
        self.coord.get(self.active_dimension)
    }

    /// `..` (under): Move pointer one cell forward in `active_dimension`.
    pub fn move_forward(&mut self) {
        let cur = self.coord.get(self.active_dimension);
        self.coord.set(self.active_dimension, cur.saturating_add(1));
    }

    /// `_` (under): Move pointer one cell backward in `active_dimension`.
    pub fn move_backward(&mut self, policy: BoundsPolicy) -> Result<(), PointerError> {
        let cur = self.coord.get(self.active_dimension);
        if cur > 0 {
            self.coord.set(self.active_dimension, cur - 1);
            return Ok(());
        }
        match policy {
            BoundsPolicy::StrictNonNegative => Err(PointerError::CoordinateUnderflow {
                dimension: self.active_dimension,
            }),
            BoundsPolicy::ClampAtZero => Ok(()),
            BoundsPolicy::SignedUnbounded => {
                self.coord.set(self.active_dimension, cur.saturating_sub(1));
                Ok(())
            }
        }
    }

    /// `^` (above): Increment active dimension index.
    pub fn increment_dimension(&mut self) {
        self.active_dimension = self.active_dimension.saturating_add(1);
    }

    /// `...` (above): Decrement active dimension index.
    pub fn decrement_dimension(&mut self, policy: BoundsPolicy) -> Result<(), PointerError> {
        if self.active_dimension > 0 {
            self.active_dimension -= 1;
            return Ok(());
        }
        match policy {
            BoundsPolicy::StrictNonNegative => Err(PointerError::DimensionUnderflow),
            BoundsPolicy::ClampAtZero => Ok(()),
            BoundsPolicy::SignedUnbounded => {
                self.active_dimension = self.active_dimension.saturating_sub(1);
                Ok(())
            }
        }
    }
}
