use arab_ir::{
    concepts::Pronoun, sentences::{
        Sentence::{JumlahFiliyah, JumlahIsmiyah}, filiyah::{self, Faail}, ismiyah,
    }, words::{fil::{Fil, FilKind}, ism::{Ism, gender::Gender, number::Number, status::{Status::{self, Raf}, StatusInfo, Weight}, typ::Typ}},
};

fn main() {
    let ji1 = JumlahIsmiyah(ismiyah::JumlahIsmiyah {
        mubtada: Ism {
            status: StatusInfo::default(),
            number: Number::Singular,
            gender: Gender::Masculine,
            typ: Typ::Proper,
        },
        khabar: Ism {
            status: StatusInfo::default(),
            number: Number::Singular,
            gender: Gender::Masculine,
            typ: Typ::Common,
        },
        mutaalliqs_bil_khabar: vec![],
    });

    let jf1 = JumlahFiliyah(filiyah::JumlahFiliyah{
        fil: Fil { kind: FilKind::Madhi, inside_doer: Pronoun::Huwa },
        faail: Faail::Outside(Ism { status: StatusInfo { status: (), weight: (), flexibility: () }, number: , gender: (), typ: () }),
        mafuuls: vec![],
    });
    println!("Hello, world!");
}
