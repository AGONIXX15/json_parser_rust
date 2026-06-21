#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind<'a> {
    Lbrace,
    Rbrace,
    Lbracket,
    Rbracket,
    String(&'a str),
    Number(&'a str),
    Colon,
    Comma,
    Eof,
}
