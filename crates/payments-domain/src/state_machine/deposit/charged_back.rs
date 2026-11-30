use super::State;

/// A reversed deposit that accepts no further state changes.
pub(crate) struct ChargedBack;

impl State for ChargedBack {}
