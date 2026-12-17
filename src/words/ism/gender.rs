/// Gender of an Ism.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Gender {
    /// Default gender
    #[default]
    Masculine,

    /// Something that is feminine by nature.
    /// Examples: a girl, a mother, a cow, etc.
    RealFeminine,

    /// Something that is not naturally feminine, but
    /// is viewed as gramatically feminine
    FakeFeminine(FakeFeminineKind),
}

/// Isms that are unnaturally feminine and the reason for it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FakeFeminineKind {
    FmnBecauseOfEnding,

    /// Words that simply are treated as feminine.
    /// Examples are: Well, war, cup, ...
    /// TODO: Provide link to full list of words
    FmnBecauseArabsSaidSo,

    /// May be treated as feminine (but is not required)
    /// Assert: Must have Number == Singular
    HumanBrokenPlural,

    /// Is always treated as feminine
    /// Assert: Must have Number == Singular
    NonHumanBrokenPlural,
}
