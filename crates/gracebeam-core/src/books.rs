//! The 66 books of the Protestant canon with OSIS ids, English and Indonesian (LAI) names.

pub struct Book {
    /// 1-based canonical number (Genesis = 1 ... Revelation = 66).
    pub number: u8,
    pub osis: &'static str,
    pub en: &'static str,
    pub id: &'static str,
    /// Extra abbreviations (English and Indonesian).
    pub abbrevs: &'static [&'static str],
}

macro_rules! books {
    ($( $n:literal $osis:literal $en:literal $id:literal [$($a:literal),*] ;)*) => {
        pub const BOOKS: &[Book] = &[ $( Book { number: $n, osis: $osis, en: $en, id: $id, abbrevs: &[$($a),*] } ),* ];
    };
}

books! {
    1 "Gen" "Genesis" "Kejadian" ["Gn", "Kej"];
    2 "Exod" "Exodus" "Keluaran" ["Ex", "Exo", "Kel"];
    3 "Lev" "Leviticus" "Imamat" ["Lv", "Im"];
    4 "Num" "Numbers" "Bilangan" ["Nm", "Bil"];
    5 "Deut" "Deuteronomy" "Ulangan" ["Dt", "Ul"];
    6 "Josh" "Joshua" "Yosua" ["Jos", "Yos"];
    7 "Judg" "Judges" "Hakim-hakim" ["Jdg", "Hak"];
    8 "Ruth" "Ruth" "Rut" ["Rt"];
    9 "1Sam" "1 Samuel" "1 Samuel" ["1Sa", "1Sm"];
    10 "2Sam" "2 Samuel" "2 Samuel" ["2Sa", "2Sm"];
    11 "1Kgs" "1 Kings" "1 Raja-raja" ["1Ki", "1Kg", "1Raj"];
    12 "2Kgs" "2 Kings" "2 Raja-raja" ["2Ki", "2Kg", "2Raj"];
    13 "1Chr" "1 Chronicles" "1 Tawarikh" ["1Ch", "1Taw"];
    14 "2Chr" "2 Chronicles" "2 Tawarikh" ["2Ch", "2Taw"];
    15 "Ezra" "Ezra" "Ezra" ["Ezr"];
    16 "Neh" "Nehemiah" "Nehemia" ["Ne"];
    17 "Esth" "Esther" "Ester" ["Est"];
    18 "Job" "Job" "Ayub" ["Jb", "Ayb"];
    19 "Ps" "Psalms" "Mazmur" ["Psa", "Psalm", "Pss", "Mzm", "Maz"];
    20 "Prov" "Proverbs" "Amsal" ["Pr", "Prv", "Ams"];
    21 "Eccl" "Ecclesiastes" "Pengkhotbah" ["Ecc", "Qoh", "Pkh"];
    22 "Song" "Song of Songs" "Kidung Agung" ["SoS", "Sng", "Kid"];
    23 "Isa" "Isaiah" "Yesaya" ["Is", "Yes"];
    24 "Jer" "Jeremiah" "Yeremia" ["Je", "Yer"];
    25 "Lam" "Lamentations" "Ratapan" ["La", "Rat"];
    26 "Ezek" "Ezekiel" "Yehezkiel" ["Eze", "Ezk", "Yeh"];
    27 "Dan" "Daniel" "Daniel" ["Dn"];
    28 "Hos" "Hosea" "Hosea" ["Ho"];
    29 "Joel" "Joel" "Yoel" ["Jl", "Yl"];
    30 "Amos" "Amos" "Amos" ["Am"];
    31 "Obad" "Obadiah" "Obaja" ["Ob"];
    32 "Jonah" "Jonah" "Yunus" ["Jon", "Yun"];
    33 "Mic" "Micah" "Mikha" ["Mi"];
    34 "Nah" "Nahum" "Nahum" ["Na"];
    35 "Hab" "Habakkuk" "Habakuk" ["Hb"];
    36 "Zeph" "Zephaniah" "Zefanya" ["Zep", "Zef"];
    37 "Hag" "Haggai" "Hagai" ["Hg"];
    38 "Zech" "Zechariah" "Zakharia" ["Zec", "Za"];
    39 "Mal" "Malachi" "Maleakhi" ["Ml"];
    40 "Matt" "Matthew" "Matius" ["Mt", "Mat"];
    41 "Mark" "Mark" "Markus" ["Mk", "Mrk"];
    42 "Luke" "Luke" "Lukas" ["Lk", "Luk"];
    43 "John" "John" "Yohanes" ["Jn", "Jhn", "Yoh"];
    44 "Acts" "Acts" "Kisah Para Rasul" ["Ac", "Kis"];
    45 "Rom" "Romans" "Roma" ["Ro", "Rm"];
    46 "1Cor" "1 Corinthians" "1 Korintus" ["1Co", "1Kor"];
    47 "2Cor" "2 Corinthians" "2 Korintus" ["2Co", "2Kor"];
    48 "Gal" "Galatians" "Galatia" ["Ga"];
    49 "Eph" "Ephesians" "Efesus" ["Ef"];
    50 "Phil" "Philippians" "Filipi" ["Php", "Flp"];
    51 "Col" "Colossians" "Kolose" ["Kol"];
    52 "1Thess" "1 Thessalonians" "1 Tesalonika" ["1Th", "1Tes"];
    53 "2Thess" "2 Thessalonians" "2 Tesalonika" ["2Th", "2Tes"];
    54 "1Tim" "1 Timothy" "1 Timotius" ["1Ti"];
    55 "2Tim" "2 Timothy" "2 Timotius" ["2Ti"];
    56 "Titus" "Titus" "Titus" ["Tit"];
    57 "Phlm" "Philemon" "Filemon" ["Phm", "Flm"];
    58 "Heb" "Hebrews" "Ibrani" ["Ibr"];
    59 "Jas" "James" "Yakobus" ["Jm", "Yak"];
    60 "1Pet" "1 Peter" "1 Petrus" ["1Pe", "1Pt", "1Ptr"];
    61 "2Pet" "2 Peter" "2 Petrus" ["2Pe", "2Pt", "2Ptr"];
    62 "1John" "1 John" "1 Yohanes" ["1Jn", "1Jo", "1Yoh"];
    63 "2John" "2 John" "2 Yohanes" ["2Jn", "2Jo", "2Yoh"];
    64 "3John" "3 John" "3 Yohanes" ["3Jn", "3Jo", "3Yoh"];
    65 "Jude" "Jude" "Yudas" ["Jud", "Yud"];
    66 "Rev" "Revelation" "Wahyu" ["Re", "Rv", "Why"];
}

/// Lowercase and keep only letters and digits: `"1 Kor."` → `"1kor"`.
pub fn normalize(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

pub fn by_number(n: u8) -> Option<&'static Book> {
    BOOKS.get(usize::from(n).checked_sub(1)?)
}

pub fn by_osis(osis: &str) -> Option<&'static Book> {
    BOOKS.iter().find(|b| b.osis.eq_ignore_ascii_case(osis))
}

fn keys(b: &Book) -> impl Iterator<Item = String> + '_ {
    [b.osis, b.en, b.id].into_iter().chain(b.abbrevs.iter().copied()).map(normalize)
}

/// Find a book by name, abbreviation (English or Indonesian) or unambiguous-enough prefix.
/// Exact matches win; otherwise the first book in canonical order whose name starts with the input.
pub fn find(name: &str) -> Option<&'static Book> {
    let key = normalize(name);
    if key.is_empty() {
        return None;
    }
    if let Some(b) = BOOKS.iter().find(|b| keys(b).any(|k| k == key)) {
        return Some(b);
    }
    if key.chars().filter(|c| c.is_alphabetic()).count() < 2 {
        return None;
    }
    if let Some(b) = BOOKS.iter().find(|b| keys(b).any(|k| k.starts_with(&key))) {
        return Some(b);
    }
    // Typo tolerance: closest full name or abbreviation by edit distance.
    let letters = key.chars().filter(|c| c.is_alphabetic()).count();
    if letters < 4 {
        return None;
    }
    let max = if letters <= 6 { 1 } else { 2 };
    BOOKS
        .iter()
        .filter_map(|b| {
            let d = keys(b).filter(|k| k.chars().count() >= 3).map(|k| crate::fuzzy::edit_distance(&key, &k)).min()?;
            (d <= max).then_some((d, b))
        })
        .min_by_key(|(d, b)| (*d, b.number))
        .map(|(_, b)| b)
}

impl Book {
    /// Display name in the language of the Bible module (`id`/`ind` → Indonesian).
    pub fn display(&self, language: &str) -> &'static str {
        let l = language.to_ascii_lowercase();
        if l.starts_with("id") || l == "ind" || l == "in" {
            self.id
        } else {
            self.en
        }
    }
}
