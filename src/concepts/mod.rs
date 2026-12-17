/// All tenses supported by the arabic language.
pub enum Tenses {
    Past,
    Present,
    Future,
}

/// All pronouns (or Dhamaair)
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pronoun {
    /* Masculine third person */
    /// Masculine Singular
    Huwa,
    /// Masculine Dual
    Humaa,
    /// Masculine Plural
    Hum,

    /* Feminine third person */
    /// Feminine Singular
    Hiya,
    /// Feminine Dual
    HumaaFmn,
    /// Feminine Plural
    Hunna,

    /* Masculine second person */
    /// Masculine Singular
    Anta,
    /// Masculine Dual
    Antumaa,
    /// Masculine Plural
    Antum,

    /* Feminine second person */
    /// Feminine Singular
    Anti,
    /// Feminine Dual
    AntumaaFmn,
    /// Feminine Plural
    Antunna,

    /* First person */
    /// I/Myself
    Ana,
    /// We
    Nahnu,
}
