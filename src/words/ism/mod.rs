#![allow(dead_code)]
pub mod gender;
pub mod number;
pub mod status;
pub mod typ;

/// Most fundamental kind of word in Arabic.
///
/// Describes a person, place, thing, idea, concept, adjective, adverb and more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ism {
    pub status: status::StatusInfo,
    pub number: number::Number,
    pub gender: gender::Gender,
    pub typ: typ::Typ,
}
