#![allow(dead_code)]
mod number;
mod gender;
mod status;
mod typ;


/// Most fundamental kind of word in Arabic. 
///
/// Describes a person, place, thing, idea, concept, adjective, adverb and more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ism {
    pub status: status::Status,
    pub number: number::Number,
    pub gender: gender::Gender,
    pub typ: typ::Typ,
}

