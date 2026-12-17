use crate::words::{fil::Fil, ism::Ism};

#[derive(Debug, Clone, PartialEq)]
pub struct JumlahFiliyah {
    /// The verb/act of the sentence
    pub fil: Fil,

    /// The doer of the action.
    /// May be external or internal (implied by fi'l).
    pub faail: Faail,

    /// Information about the act (where, what, when, why, how)
    /// Each Maf'uul carries one info.
    pub mafuuls: Vec<Mafuul>,
}

/// The doer of a fi'l.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Faail {
    /// Implied by fi'l itself
    Inside,

    /// External doer.
    /// Must be Raf' status
    /// Assert: ism.status == Raf'
    /// TODO: make this Option<Box<dyn impl Raf'>>
    Outside(Ism),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mafuul {
    /// What question does the maf'uul answer?
    pub kind: MafuulKind,

    /// Must be Nasb status
    /// Assert ism.status == Nasb
    /// TODO: change this to Box(dyn impl Nasb)
    pub ism: Ism,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MafuulKind {
    MafuulBihi,
    MafuulFiihi,
    MafuulHaal,
}
