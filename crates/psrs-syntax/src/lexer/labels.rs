use super::RawTokenKind;

impl RawTokenKind {
    pub(crate) fn keyword_label(&self) -> Option<&'static str> {
        Some(match self {
            RawTokenKind::Ado => "ado",
            RawTokenKind::As => "as",
            RawTokenKind::Case => "case",
            RawTokenKind::Class => "class",
            RawTokenKind::Data => "data",
            RawTokenKind::Derive => "derive",
            RawTokenKind::Do => "do",
            RawTokenKind::Else => "else",
            RawTokenKind::Forall => "forall",
            RawTokenKind::Foreign => "foreign",
            RawTokenKind::Hiding => "hiding",
            RawTokenKind::If => "if",
            RawTokenKind::Import => "import",
            RawTokenKind::In => "in",
            RawTokenKind::Infix => "infix",
            RawTokenKind::Infixl => "infixl",
            RawTokenKind::Infixr => "infixr",
            RawTokenKind::Instance => "instance",
            RawTokenKind::Let => "let",
            RawTokenKind::Module => "module",
            RawTokenKind::Newtype => "newtype",
            RawTokenKind::Of => "of",
            RawTokenKind::Role => "role",
            RawTokenKind::Then => "then",
            RawTokenKind::Type => "type",
            RawTokenKind::Where => "where",
            _ => return None,
        })
    }
}
