pub enum CalendarIdentifier {
    Gregory,
    Buddhist,
    Chinese,
    Coptic,
    Dangi,
    Ethioaa,
    Ethiopic,
    Hebrew,
    Indian,
    Islamic,
    IslamicUmalqura,
    IslamicTbla,
    IslamicCivil,
    IslamicRgsa,
    Iso8601,
    Japanese,
    Persion,
    Roc
}

pub trait Calendar {
    fn identifier(&self) -> CalendarIdentifier;

    // fn from_julian_day(jd: i32) -> CalendarDate;

    fn get_eras(&self) -> Vec<String>;
}