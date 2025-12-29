mod parse;
mod token;

use anyhow::{Context, Result};

use std::{fs::File, io::Read};

use crate::token::Tokenizer;

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .context("ファイル名いれてください")?;

    let mut string_file = String::new();
    let mut jack_file = File::open(path)?;
    jack_file.read_to_string(&mut string_file)?;

    let mut tokenizer = Tokenizer::new(string_file);

    tokenizer.delete_comment();

    let mut word_list: Vec<String> = vec![];
    for line in tokenizer.split_lines() {
        let mut line_word_list = tokenizer.to_word_list(line);
        word_list.append(&mut line_word_list);
    }

    tokenizer.generate_token_list(&word_list);

    println!("{:?}", tokenizer.get_token_list());

    Ok(())
}
