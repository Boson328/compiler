mod compile;
mod parse;
mod token;

use anyhow::{Context, Result};

use std::error::Error;
use std::io::Write;
use std::path::PathBuf;
use std::{fs::File, io::Read};
use xmltree::Element;

use crate::compile::Compiler;
use crate::parse::Engine;
use crate::token::Tokenizer;

fn main() -> Result<()> {
    let path = std::env::args()
        .nth(1)
        .context("ファイル名いれてください")?;

    let mut string_file = String::new();
    let mut jack_file = File::open(&path)?;
    jack_file.read_to_string(&mut string_file)?;

    let mut tokenizer = Tokenizer::new(string_file);

    tokenizer.delete_comment();

    let mut word_list_list: Vec<Vec<String>> = vec![];
    for line in tokenizer.split_lines() {
        let line_word_list = tokenizer.to_word_list(line);
        word_list_list.push(line_word_list);
    }

    tokenizer.generate_token_list(&word_list_list);

    let mut parser = Engine::new(tokenizer.get_token_list());
    parser.compile_class()?;
    let mut compiler = Compiler::new(tokenizer.get_token_list());
    compiler.compile_class()?;

    // ファイル出力ダルすぎてやめた
    // println!("{}", compiler.get_output().join(""));

    let output = compiler.get_output().join("");
    let mut path = PathBuf::from(path);
    path.set_extension("vm");
    let mut vm_file = File::create(path)?;
    vm_file.write_all(output.as_bytes())?;

    Ok(())
}

pub fn format_xml(xml_str: &str, indent: &str) -> Result<String, Box<dyn Error>> {
    // XML文字列をパース
    let element = Element::parse(xml_str.as_bytes())?;

    // フォーマット設定
    let mut output = Vec::new();
    element.write_with_config(
        &mut output,
        xmltree::EmitterConfig::new()
            .perform_indent(true)
            .indent_string(indent.to_string())
            .write_document_declaration(false)
            .normalize_empty_elements(false), // 空要素を <tag></tag> 形式にする
    )?;

    // バイト配列を文字列に変換
    Ok(String::from_utf8(output)?)
}
