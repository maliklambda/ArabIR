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
    status: status::Status,
    number: number::Number,
    gender: gender::Gender,
    typ: typ::Typ,
    // TODO: Light vs. Heavy vs. Non-Applicable
    // TODO: Fully flexible vs. partly flexible vs. non-flexible
}

