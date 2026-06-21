use crate::ast::JsonNode;
use crate::lexer::Lexer;
use crate::token::TokenKind;

pub struct Parser<'a> {
    tokens: Vec<TokenKind<'a>>,
    pos: usize,
}

impl<'a> Parser<'a> {
    pub fn new(tokens: Vec<TokenKind<'a>>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<TokenKind<'a>> {
        self.tokens.get(self.pos).cloned()
    }

    fn next(&mut self) -> Option<TokenKind<'a>> {
        let t = self.peek()?;
        self.pos += 1;
        Some(t)
    }

    fn expect(&mut self, kind: TokenKind) {
        match self.peek().unwrap() {
            kind => {
                self.next();
            }
            _ => {
                panic!("unexpected token")
            }
        }
    }
    fn parse_value(&mut self) -> JsonNode {
        let t = self.peek().unwrap();

        match t {
            TokenKind::Number(st) => {
                self.next();
                JsonNode::Number(String::from(st))
            }

            TokenKind::Lbracket => {
                let mut v: Vec<JsonNode> = Vec::new();
                self.expect(TokenKind::Lbracket);
                loop {
                    let tt = self.peek().unwrap();
                    match tt {
                        TokenKind::Rbracket => break,
                        _ => {}
                    }

                    v.push(self.parse_value());
                    let ttt = self.peek().unwrap();
                    match ttt {
                        TokenKind::Rbracket => break,
                        TokenKind::Comma => {
                            self.expect(TokenKind::Comma);
                            continue;
                        }

                        _ => {
                            panic!("unexpected token in array: {}", format!("{:#?}", ttt))
                        }
                    }
                }
                self.expect(TokenKind::Rbracket);
                JsonNode::ArrayValues(v)
            }

            TokenKind::String(st) => {
                self.next();
                JsonNode::String(String::from(st))
            }

            TokenKind::Lbrace => self.parse_json(),

            _ => {
                panic!("{}", format!("right value not a value {:#?}", t))
            }
        }
    }

    pub fn parse_json(&mut self) -> JsonNode {
        self.expect(TokenKind::Lbrace);
        let mut v: Vec<(String, JsonNode)> = Vec::new();
        loop {
            if let Some(t) = self.peek() {
                match t {
                    TokenKind::Rbrace => break,
                    TokenKind::String(a) => {
                        self.expect(TokenKind::String(a));
                        let key = String::from(a);
                        self.expect(TokenKind::Colon);
                        let json_value = self.parse_value();
                        v.push((key, json_value));
                        match self.peek().unwrap() {
                            TokenKind::Rbrace => break,
                            TokenKind::Comma => self.expect(TokenKind::Comma),
                            _ => {
                                panic!("json syntax error")
                            }
                        }
                    }

                    b => {
                        panic!("unexpected token {:#?}", b)
                    }
                }
            } else {
                break;
            }
        }
        self.expect(TokenKind::Rbrace);
        JsonNode::JsonObject(v)
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::Lexer;

    use super::*;
    #[test]
    fn parse_json() {
        let mut lex = Lexer::new(
            "{
            \"array\": [1,2,3,4]
        }",
        );
        let mut p = Parser::new(Lexer::get_tokens(&mut lex));

        assert_eq!(
            p.parse_json(),
            JsonNode::JsonObject(vec![(
                String::from("name"),
                JsonNode::String(String::from("sebastian"))
            )])
        )
    }
}
