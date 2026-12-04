//! Editor-facing names for the canonical property-grid value contract.
//!
//! The aliases deliberately avoid a second Inspector-only value/editor model.
//! Serialization, the property grid, and editor history therefore exchange the
//! exact same types.

pub use crate::general::{
    PropertyEditError as InspectorEditError, PropertyEditorKind as InspectorEditorKind,
    PropertyGridValue as InspectorValue,
};
