pub mod filiyah;
pub mod ismiyah;

///
#[derive(Debug, Clone, PartialEq)]
pub enum Sentence {
    /// Ism based sentence
    JumlahIsmiyah(ismiyah::JumlahIsmiyah),

    /// Fi'l based sentence
    JumlahFiliyah(filiyah::JumlahFiliyah),
}
