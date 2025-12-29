use std::result;

use anyhow::{Ok, Result, bail};

use crate::token::{Keyword, Symbol, Token};

struct Engine {
    token_list: Vec<Token>,
    output: Vec<String>,
}

impl Token {
    fn to_xml(self) -> Vec<String> {
        match self {
            Token::Keyword(keyword) => {
                vec![
                    "<keyword>".to_string(),
                    keyword.to_string(),
                    "</keyword>".to_string(),
                ]
            }
            Token::Integer(int) => {
                vec![
                    "<integerConstant>".to_string(),
                    int.to_string(),
                    "</integerConstant>".to_string(),
                ]
            }
            Token::Symbol(symbol) => {
                vec![
                    "<symbol>".to_string(),
                    symbol.to_char().to_string(),
                    "</symbol>".to_string(),
                ]
            }
            Token::String(string) => {
                vec![
                    "<stringConstant>".to_string(),
                    string,
                    "</stringConstant>".to_string(),
                ]
            }
            Token::Identifier(identifier) => {
                vec![
                    "<identifier>".to_string(),
                    identifier,
                    "</identifier>".to_string(),
                ]
            }
        }
    }
}

macro_rules! process {
    ($self:expr, $pattern:pat) => {{
        let current_token = $self.token_list.pop().unwrap();
        if !matches!(current_token, $pattern) {
            bail!("間違い！！！！！！！")
        }
        $self.output.append(&mut current_token.to_xml());
        Ok(())
    }};
}

macro_rules! try_process {
    ($self:expr, $pattern:pat) => {{
        if !matches!($self.token_list[0], $pattern) {
            bail!("通らなかったっぽい")
        }
        let current_token = $self.token_list.pop().unwrap();
        $self.output.append(&mut current_token.to_xml());
        Ok(())
    }};
}

impl Engine {
    fn new(token_list: Vec<Token>) -> Self {
        Engine {
            token_list: token_list,
            output: vec![],
        }
    }

    fn compile_class(&mut self) -> Result<()> {
        // 'class'
        process!(self, Token::Keyword(Keyword::Class))?;

        // className(identifier)
        process!(self, Token::Identifier(_))?;

        // '{'
        process!(self, Token::Symbol(Symbol::LeftBrace))?;

        // classVarDec*
        while !matches!(
            self.token_list[0],
            Token::Keyword(Keyword::Constructor | Keyword::Function | Keyword::Method)
        ) {
            self.compile_class_var_dec()?;
        }

        // subroutineDec* '}'
        while try_process!(self, Token::Symbol(Symbol::RightBrace)).is_err() {}

        Ok(())
    }

    fn compile_class_var_dec(&mut self) -> Result<()> {
        // ('field' | 'static')
        process!(self, Token::Keyword(Keyword::Field | Keyword::Static))?;

        // type
        self.compile_type()?;

        // varName
        process!(self, Token::Identifier(_))?;

        // (',' varName)* ';'
        while try_process!(self, Token::Symbol(Symbol::SemiColon)).is_err() {
            process!(self, Token::Symbol(Symbol::Comma))?;
            process!(self, Token::Identifier(_))?;
        }

        Ok(())
    }

    fn compile_type(&mut self) -> Result<()> {
        // 'int' | 'char' | 'boolean' | className(identifier)
        process!(
            self,
            Token::Keyword(Keyword::Int | Keyword::Boolean | Keyword::Char) | Token::Identifier(_)
        )?;

        Ok(())
    }

    fn compile_subroutine_dec(&mut self) -> Result<()> {
        // 'constructor' | 'function' | 'method'
        process!(
            self,
            Token::Keyword(Keyword::Constructor | Keyword::Function | Keyword::Method)
        )?;

        Ok(())
    }
}
