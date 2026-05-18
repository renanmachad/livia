#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguageEnum {
    PtBr,
    EnUs,
}

impl LanguageEnum {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "pt-BR" => Some(LanguageEnum::PtBr),
            "en-US" => Some(LanguageEnum::EnUs),
            _ => None,
        }
    }
}

pub fn parse_language(s: &str) -> Result<LanguageEnum, String> {
    // todo use log instead `format!()`
    LanguageEnum::from_str(s).ok_or_else(|| format!("idioma inválido: {s}"))
}
