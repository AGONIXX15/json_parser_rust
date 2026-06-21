mod lexer;
mod parser;
mod token;

mod ast;

use lexer::Lexer;
use parser::Parser;

pub fn parse(source: &str) -> ast::JsonNode {
    let mut lex = Lexer::new(source);
    let tokens = Lexer::get_tokens(&mut lex);
    let mut p = Parser::new(tokens);

    p.parse_json()
}
