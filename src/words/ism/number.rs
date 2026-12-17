

/// Denote the number of an Ism.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Number {
    /// One
    Singular,

    /// Two 
    Dual,

    /// Three or more
    Plural (PluralKind),
}


/// Kinds of plurals that an ism in plural may posess.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PluralKind {
    /// Isms with the ending of "uuna" and "iina"
    /// Masculine plural is inclusive: n women + 1 man = masculine
    MasculinePl,

    /// Isms with the ending of "aatun" or "aatin"
    FemininePl,

    /// Words that are plural because the Arabs said so.
    /// Qawn, Nas and Qarn.
    PlBecauseArabsSaidSo,

    /// Treated as singular + feminine or what is really is (i.e. masculine/feminine + plural)
    HumanBrokenPl,

    /// Always treated as singular + feminine 
    NonHumanBrokenPl,
}
