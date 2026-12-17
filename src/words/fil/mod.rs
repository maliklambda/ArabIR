use crate::concepts::Pronoun;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fil {
    pub kind: FilKind,

    /// Every fi'l on its own comes with an inside doer.
    pub inside_doer: Pronoun,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FilKind {
    /// Fi'l that is stuck in the past
    Madhi,

    /// Fi'l that is stuck in present or future
    Mudhari,

    /// Fi'l that commands or forbids something
    /// May NOT be used for first person
    /// Assert: !inside_doer.is_first_person()
    AmrOrNahy,
}
