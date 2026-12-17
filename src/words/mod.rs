pub mod ism;
pub mod fil;
pub mod harf;



/// Every word in the arabic language falls under one of these three categories.
///
/// An easy definition for each of them is that a word must be of that kind if it cannot be the two
/// other ones. For example, if a word cannot be Ism or Harf, it must be a Fi'l.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Word {
    /// A person, place, thing, idea, concept, adjective, adverb and more.
    Ism (ism::Ism),

    /// A word stuck in a tense. 
    /// May also be defined as a verb in action (i.e. verb + its acteur).
    Fil (fil::Fil),

    /// A word that does not make sense on its own.
    /// It needs a word that comes after it to be sensible.
    Harf (harf::Harf),
}
