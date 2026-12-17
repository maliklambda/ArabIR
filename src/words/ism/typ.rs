/// Type of an Ism.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Typ {
    Common,

    /// Ma'ruufah
    Proper,
}


enum ReasonsForProper {
    /// Ism starts with AL
    AlifLaamstart,

    /// Names of places, persons etc.
    ProperNames,

    /// Freestanding pronouns
    Pronouns,

    /// Ismul Ishaarah (haadhaa) are always proper
    Pointers,

    /// Alladhi and such are always proper.
    IsmMawsuul,

    /// The one being called.
    Munaadi,

    /// If the Mudhaf ilayh is proper, then so is the Mudhaf.
    MudahfWithProperMudhafIlayh,
}
