



/// The status of an Ism.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Status {
    /// The doer/acteur.
    /// Also serves as the default status.
    Raf,

    /// A detail of some kind.
    Nasb,

    /// Something that is posessed or ism that comes after certain prepositions.
    Jarr
}
