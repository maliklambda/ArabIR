use crate::words::ism::Ism;

#[derive(Debug, Clone, PartialEq)]
pub struct JumlahIsmiyah {
    /// The subject of the sentence.
    /// Must be Raf' or Inna+Ism (fi mahalli Raf')
    pub mubtada: Ism,

    /// The main info about the subject.
    pub khabar: Ism,

    /// Additional info about the subject.
    pub mutalliq_bil_khabar: Vec<()>,
}
