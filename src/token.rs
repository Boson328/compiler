use std::{char, str::FromStr, sync::LazyLock, vec};

use anyhow::{Ok, Result, bail};
use regex::Regex;
use strum::{Display, EnumString};

#[derive(Debug, PartialEq, Eq, EnumString, Display, Clone)]
#[strum(serialize_all = "lowercase")]
pub enum Keyword {
    Class,
    Constructor,
    Function,
    Method,
    Field,
    Static,
    Var,
    Int,
    Char,
    Boolean,
    Void,
    True,
    False,
    Null,
    This,
    Let,
    Do,
    If,
    Else,
    While,
    Return,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Symbol {
    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Dot,
    Comma,
    SemiColon,
    Plus,
    Minus,
    Asterisk,
    Slash,
    Ampersand,
    Pipe,
    Lt,
    Gt,
    Equal,
    Tilde,
}

impl Symbol {
    pub fn is_symbol(c: char) -> bool {
        matches!(
            c,
            '{' | '}'
                | '('
                | ')'
                | '['
                | ']'
                | '.'
                | ','
                | ';'
                | '+'
                | '-'
                | '*'
                | '/'
                | '&'
                | '|'
                | '<'
                | '>'
                | '='
                | '~'
        )
    }

    pub fn from_char(c: char) -> Option<Self> {
        match c {
            '{' => Some(Symbol::LeftBrace),
            '}' => Some(Symbol::RightBrace),
            '(' => Some(Symbol::LeftParen),
            ')' => Some(Symbol::RightParen),
            '[' => Some(Symbol::LeftBracket),
            ']' => Some(Symbol::RightBracket),
            '.' => Some(Symbol::Dot),
            ',' => Some(Symbol::Comma),
            ';' => Some(Symbol::SemiColon),
            '+' => Some(Symbol::Plus),
            '-' => Some(Symbol::Minus),
            '*' => Some(Symbol::Asterisk),
            '/' => Some(Symbol::Slash),
            '&' => Some(Symbol::Ampersand),
            '|' => Some(Symbol::Pipe),
            '<' => Some(Symbol::Lt),
            '>' => Some(Symbol::Gt),
            '=' => Some(Symbol::Equal),
            '~' => Some(Symbol::Tilde),
            _ => None,
        }
    }

    pub fn to_char(&self) -> char {
        match self {
            Symbol::LeftBrace => '{',
            Symbol::RightBrace => '}',
            Symbol::LeftParen => '(',
            Symbol::RightParen => ')',
            Symbol::LeftBracket => '[',
            Symbol::RightBracket => ']',
            Symbol::Dot => '.',
            Symbol::Comma => ',',
            Symbol::SemiColon => ';',
            Symbol::Plus => '+',
            Symbol::Minus => '-',
            Symbol::Asterisk => '*',
            Symbol::Slash => '/',
            Symbol::Ampersand => '&',
            Symbol::Pipe => '|',
            Symbol::Lt => '<',
            Symbol::Gt => '>',
            Symbol::Equal => '=',
            Symbol::Tilde => '~',
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Token {
    Keyword(Keyword),
    Symbol(Symbol),
    Integer(u16),
    String(String),
    Identifier(String),
}

impl FromStr for Token {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
            let content = &s[1..s.len() - 1];
            return Ok(Token::String(content.to_string()));
        } else if let Result::Ok(keyword) = s.parse::<Keyword>() {
            return Ok(Token::Keyword(keyword));
        } else if let Result::Ok(int) = s.parse::<u16>() {
            return Ok(Token::Integer(int));
        } else if let Some(c) = s.chars().next()
            && let Some(symbol) = Symbol::from_char(c)
        {
            return Ok(Token::Symbol(symbol));
        } else if !s.is_empty() {
            return Ok(Token::Identifier(s.to_string()));
        }

        bail!("パース出来なかった")
    }
}

static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"//.*(?:\n|$)").unwrap());
static BLOCK_COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?s)/\*.*?\*/").unwrap());

pub struct Tokenizer {
    token_list: Vec<(Token, usize)>,
    input_string: String,
}

impl Tokenizer {
    pub fn new(string_file: String) -> Self {
        Tokenizer {
            token_list: vec![],
            input_string: string_file,
        }
    }

    pub fn delete_comment(&mut self) {
        let input = &self.input_string;
        let input = COMMENT_RE.replace_all(input, "\n");
        let input = BLOCK_COMMENT_RE.replace_all(&input, "\n");

        self.input_string = input.to_string();
    }

    pub fn split_lines(&self) -> Vec<String> {
        let splitted = self.input_string.lines();
        let splitted = splitted.map(|line| line.trim());
        let splitted = splitted.filter(|line| !line.is_empty());
        let splitted = splitted.map(|line| line.to_string());
        splitted.collect()
    }

    pub fn to_word_list(&self, line: String) -> Vec<String> {
        let mut word_list: Vec<String> = vec![];

        let mut current_word = String::new();
        let mut is_string = false;

        for c in line.chars() {
            if c == '"' {
                current_word.push(c);
                is_string = !is_string;
                continue;
            }
            if is_string {
                current_word.push(c);
                continue;
            }

            if c == ' ' {
                word_list.push(current_word);
                current_word = String::new();
                continue;
            }
            if Symbol::is_symbol(c) {
                word_list.push(current_word);
                current_word = String::new();

                word_list.push(c.to_string());
                continue;
            }

            current_word.push(c);
        }

        word_list.push(current_word);
        word_list.retain(|word| !word.is_empty());

        word_list
    }

    pub fn generate_token_list(&mut self, word_list_list: &[Vec<String>]) {
        for (line_number, word_list) in word_list_list.iter().enumerate() {
            for word in word_list {
                let token: Token = word.parse().unwrap();
                self.token_list.push((token, line_number));
            }
        }
    }

    pub fn get_token_list(&mut self) -> Vec<(Token, usize)> {
        self.token_list.clone()
    }
}
