use crate::token::TokenKind;
#[derive(Debug)]
pub struct Lexer<'a> {
    characters: &'a str,
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            characters: source,
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.characters[self.pos..].chars().next()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn read_string(&mut self) -> TokenKind<'a> {
        self.advance();
        let start = self.pos;
        while let Some(ch) = self.peek() {
            self.advance();
            if ch == '\"' {
                break;
            }
        }

        TokenKind::String(&self.characters[start..self.pos - 1])
    }

    fn read_number(&mut self) -> TokenKind<'a> {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            match ch {
                '0'..='9' => {
                    self.advance();
                }
                _ => {
                    break;
                }
            }
        }

        TokenKind::Number(&self.characters[start..self.pos])
    }

    fn next(&mut self) -> TokenKind<'a> {
        while let Some(ch) = self.peek() {
            match ch {
                ' ' | '\n' | '\t' | '\r' => {
                    self.advance();
                }

                '{' => {
                    self.advance();
                    return TokenKind::Lbrace;
                }
                '}' => {
                    self.advance();
                    return TokenKind::Rbrace;
                }
                '[' => {
                    self.advance();
                    return TokenKind::Lbracket;
                }
                ']' => {
                    self.advance();
                    return TokenKind::Rbracket;
                }

                ',' => {
                    self.advance();
                    return TokenKind::Comma;
                }

                '\"' => {
                    return self.read_string();
                }

                '0'..='9' => {
                    return self.read_number();
                }

                ':' => {
                    self.advance();
                    return TokenKind::Colon;
                }

                _ => {
                    panic!("unexpected character {}", ch)
                }
            }
        }

        TokenKind::Eof
    }

    pub fn get_tokens(lexer: &mut Lexer<'a>) -> Vec<TokenKind<'a>> {
        let mut v: Vec<TokenKind<'a>> = Vec::new();

        loop {
            let t = lexer.next();

            match t {
                TokenKind::Eof => {
                    v.push(t);
                    break;
                }
                _ => {
                    v.push(t);
                }
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lex_json() {
        let mut lex = Lexer::new("{\n \"name\": \"sebastian\"}");
        let v = Lexer::get_tokens(&mut lex);

        assert_eq!(
            v,
            vec![
                TokenKind::Lbrace,
                TokenKind::String("name"),
                TokenKind::Colon,
                TokenKind::String("sebastian"),
                TokenKind::Rbrace,
                TokenKind::Eof
            ]
        )
    }
}

