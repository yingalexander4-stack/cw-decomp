//! Cube World Alpha's seeded names. Place names use the default vocabulary of
//! `generateName` (Cube.exe 0x005a0ed0); characters also have racial vocabularies.

/// Prefix and suffix vocabulary of the native name generator.
pub struct NameTable {
    pub prefix: &'static [&'static str],
    pub suffix: &'static [&'static str],
}

// 0x0076b808 / 0x0076b9f0 (20 entries each): the default tables.
pub const PLACE_NAMES: NameTable = NameTable {
    prefix: &[
        "Kro", "Aru", "As", "Ge", "Kur", "Lugo", "Iko", "Liku", "Tero", "Var", "An", "The", "Ga",
        "Lan", "Dura", "Dama", "Se", "Thal", "Nar", "San",
    ],
    suffix: &[
        "no", "mi", "la", "sel", "ron", "ion", "kor", "lon", "rok", "tar", "den", "gar", "dar",
        "dara", "lan", "ka", "gor", "rior", "ria", "mor",
    ],
};

impl NameTable {
    pub fn syllables(&self, seed: u32) -> (&'static str, &'static str) {
        let prefix = (seed / 7).wrapping_add(seed.wrapping_mul(13)) as usize % self.prefix.len();
        let suffix = seed.wrapping_mul(7).wrapping_add(seed / 10) as usize % self.suffix.len();
        (self.prefix[prefix], self.suffix[suffix])
    }
}
