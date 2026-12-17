/// All info related to the status of an Ism.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct StatusInfo {
    pub status: Status,
    pub weight: Weight,
    pub flexibility: Flexibility,
}

/// The status of an Ism.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Status {
    /// The doer/acteur.
    /// Also serves as the default status.
    #[default]
    Raf,

    /// A detail of some kind.
    Nasb,

    /// Something that is posessed or ism that comes after certain prepositions.
    Jarr,
}

/// The weight of an Ism.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Weight {
    /// Default
    #[default]
    Heavy,

    /// Remove the "n" sound at the end (e.g. remove tanwiin)
    Light,

    /// For isms starting with Alif+Laam, the question of their weight becomes invalid.
    /// Assert: Ism.starts_with("AL")
    NonApplicable,
}

/// Flexibility of an Ism
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Flexibility {
    #[default]
    FullyFlexible,
    PartlyFlexible,
    NonFlexible,
}
