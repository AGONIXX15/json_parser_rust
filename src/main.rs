use json_parser::parse;
use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).expect("usage: parser <file>");

    let source = fs::read_to_string(path).unwrap();

    let ast = parse(&source);

    println!("{:#?}", ast);
}
