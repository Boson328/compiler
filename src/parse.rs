use anyhow::{Ok, Result, bail};

use crate::token::{Keyword, Symbol, Token};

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
        let (current_token, line_number) = $self.token_list.remove(0);
        if !matches!(current_token, $pattern) {
            bail!(
                "間違い！！！！！！！\n{}行目\n{:?}",
                line_number,
                current_token
            )
        }
        $self.output.append(&mut current_token.to_xml());
        Ok(())
    }};
}

// processが通ったか通ってないかで条件分岐をしたいときのみ使う
// 処理は行うので注意！！！！
macro_rules! try_process {
    ($self:expr, $pattern:pat) => {{
        if !matches!($self.token_list[0].0, $pattern) {
            Err(anyhow::anyhow!("パターンマッチしませんでした"))
        } else {
            let current_token = $self.token_list.remove(0);
            $self.output.append(&mut current_token.0.to_xml());
            Ok(())
        }
    }};
}

pub struct Engine {
    token_list: Vec<(Token, usize)>,
    output: Vec<String>,
}

impl Engine {
    pub fn new(token_list: Vec<(Token, usize)>) -> Self {
        Engine {
            token_list: token_list,
            output: vec![],
        }
    }

    fn start_tag(&mut self, tag_name: &str) {
        self.output.push(format!("<{}>", tag_name));
    }

    fn end_tag(&mut self, tag_name: &str) {
        self.output.push(format!("</{}>", tag_name));
    }

    pub fn get_output(&self) -> Vec<String> {
        self.output.clone()
    }

    pub fn compile_class(&mut self) -> Result<()> {
        self.start_tag("class");
        // 'class'
        process!(self, Token::Keyword(Keyword::Class))?;

        // className(identifier)
        process!(self, Token::Identifier(_))?;

        // '{'
        process!(self, Token::Symbol(Symbol::LeftBrace))?;

        // classVarDec*
        while !matches!(
            self.token_list[0].0,
            Token::Keyword(Keyword::Constructor | Keyword::Function | Keyword::Method)
        ) {
            self.compile_class_var_dec()?;
        }

        while self.token_list[0].0 != Token::Symbol(Symbol::RightBrace) {
            self.compile_subroutine_dec()?;
        }

        process!(self, Token::Symbol(Symbol::RightBrace))?;

        self.end_tag("class");
        Ok(())
    }

    fn compile_class_var_dec(&mut self) -> Result<()> {
        self.start_tag("classVarDec");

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

        self.end_tag("classVarDec");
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
        self.start_tag("subroutineDec");
        // 'constructor' | 'function' | 'method'
        process!(
            self,
            Token::Keyword(Keyword::Constructor | Keyword::Function | Keyword::Method)
        )?;

        // ('void' | type)
        if try_process!(self, Token::Keyword(Keyword::Void)).is_err() {
            self.compile_type()?;
        }

        // subroutineName(identifier)
        process!(self, Token::Identifier(_))?;

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        self.start_tag("parameterList");

        // parameterList
        while self.token_list[0].0 != Token::Symbol(Symbol::RightParen) {
            // type
            self.compile_type()?;

            // varName(identifier)
            process!(self, Token::Identifier(_))?;

            // ','があるときは','を処理する
            if self.token_list[0].0 == Token::Symbol(Symbol::Comma) {
                process!(self, Token::Symbol(_))?;
            }
        }
        self.end_tag("parameterList");

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;
        // subroutineBody
        self.compile_subroutine_body()?;

        self.end_tag("subroutineDec");
        Ok(())
    }

    fn compile_subroutine_body(&mut self) -> Result<()> {
        self.start_tag("subroutineBody");
        // '{'
        process!(self, Token::Symbol(Symbol::LeftBrace))?;

        // varDec*
        // varDecは展開してここに書く
        while self.token_list[0].0 == Token::Keyword(Keyword::Var) {
            self.start_tag("varDec");

            // 'var'
            process!(self, Token::Keyword(Keyword::Var))?;

            // type
            self.compile_type()?;

            // varName(identifier)
            process!(self, Token::Identifier(_))?;

            // (',' varName)* ';'
            // ';'
            while try_process!(self, Token::Symbol(Symbol::SemiColon)).is_err() {
                // ','
                process!(self, Token::Symbol(Symbol::Comma))?;
                // varName(identifier)
                process!(self, Token::Identifier(_))?;
            }
            self.end_tag("varDec");
        }

        // statements
        self.start_tag("statements");
        while self.token_list[0].0 != Token::Symbol(Symbol::RightBrace) {
            // statement
            self.compile_statement()?;
        }
        self.end_tag("statements");

        // '}'
        process!(self, Token::Symbol(Symbol::RightBrace))?;

        self.end_tag("subroutineBody");
        Ok(())
    }

    // '{' statements '}'
    fn compile_block_statements(&mut self) -> Result<()> {
        // '{'
        process!(self, Token::Symbol(Symbol::LeftBrace))?;
        self.start_tag("statements");

        while self.token_list[0].0 != Token::Symbol(Symbol::RightBrace) {
            // statement
            self.compile_statement()?;
        }

        self.end_tag("statements");
        // '}'
        process!(self, Token::Symbol(Symbol::RightBrace))?;

        Ok(())
    }

    fn compile_statement(&mut self) -> Result<()> {
        match self.token_list[0].0 {
            Token::Keyword(Keyword::Let) => self.compile_let_statement()?,
            Token::Keyword(Keyword::If) => self.compile_if_statement()?,
            Token::Keyword(Keyword::While) => self.compile_while_statement()?,
            Token::Keyword(Keyword::Do) => self.compile_do_statement()?,
            Token::Keyword(Keyword::Return) => self.compile_return_statement()?,
            _ => bail!("THIS IS NOT STATEMENTTTTTTTTT"),
        }

        Ok(())
    }

    fn compile_let_statement(&mut self) -> Result<()> {
        self.start_tag("letStatement");
        // 'let'
        process!(self, Token::Keyword(Keyword::Let))?;

        // varName(identifier)
        process!(self, Token::Identifier(_))?;

        // ('[' expression ']')?
        // '['
        if try_process!(self, Token::Symbol(Symbol::LeftBracket)).is_ok() {
            // expression
            self.compile_expression()?;

            // ']'
            process!(self, Token::Symbol(Symbol::RightBracket))?;
        }

        // '='
        process!(self, Token::Symbol(Symbol::Equal))?;

        // expression
        self.compile_expression()?;

        // ';'
        process!(self, Token::Symbol(Symbol::SemiColon))?;

        self.end_tag("letStatement");
        Ok(())
    }

    fn compile_if_statement(&mut self) -> Result<()> {
        self.start_tag("ifStatement");
        // 'if'
        process!(self, Token::Keyword(Keyword::If))?;

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        // expression
        self.compile_expression()?;

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;

        // '{' statements '}'
        self.compile_block_statements()?;

        // 'else' ?
        if try_process!(self, Token::Keyword(Keyword::Else)).is_ok() {
            // '{' statements '}'
            self.compile_block_statements()?;
        }

        self.end_tag("ifStatement");
        Ok(())
    }

    fn compile_while_statement(&mut self) -> Result<()> {
        self.start_tag("whileStatement");
        // 'while'
        process!(self, Token::Keyword(Keyword::While))?;

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        // expression
        self.compile_expression()?;

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;

        // '{' statements '}'
        self.compile_block_statements()?;

        self.end_tag("whileStatement");
        Ok(())
    }

    fn compile_do_statement(&mut self) -> Result<()> {
        self.start_tag("doStatement");
        // 'do'
        process!(self, Token::Keyword(Keyword::Do))?;

        // subroutineCall
        self.compile_subroutine_call()?;

        // ';'
        process!(self, Token::Symbol(Symbol::SemiColon))?;

        self.end_tag("doStatement");
        Ok(())
    }

    fn compile_return_statement(&mut self) -> Result<()> {
        self.start_tag("returnStatement");
        // 'return'
        process!(self, Token::Keyword(Keyword::Return))?;

        // ';' | expression ';'
        if try_process!(self, Token::Symbol(Symbol::SemiColon)).is_err() {
            self.compile_expression()?;
            process!(self, Token::Symbol(Symbol::SemiColon))?;
        }

        self.end_tag("returnStatement");
        Ok(())
    }

    fn compile_expression(&mut self) -> Result<()> {
        self.start_tag("expression");
        // term
        self.compile_term()?;

        // op
        while self.try_compile_op().is_ok() {
            // term
            self.compile_term()?;
        }

        self.end_tag("expression");
        Ok(())
    }

    fn compile_term(&mut self) -> Result<()> {
        self.start_tag("term");
        match self.token_list[0].0 {
            // integerConstant
            Token::Integer(_) => process!(self, Token::Integer(_))?,
            // stringConstant
            Token::String(_) => process!(self, Token::String(_))?,
            // 'true' | 'false' | 'null' | 'this'
            Token::Keyword(Keyword::True | Keyword::False | Keyword::Null | Keyword::This) => {
                process!(self, Token::Keyword(_))?;
            }
            // ('-' | '~') term
            Token::Symbol(Symbol::Minus | Symbol::Tilde) => {
                // '-' | '~'
                process!(self, Token::Symbol(_))?;
                // term
                self.compile_term()?;
            }
            Token::Symbol(Symbol::LeftParen) => {
                process!(self, Token::Symbol(Symbol::LeftParen))?;
                self.compile_expression()?;
                process!(self, Token::Symbol(Symbol::RightParen))?;
            }
            // varName ('[' expression ']')? | subroutineCall
            Token::Identifier(_) => {
                if self.token_list[1].0 == Token::Symbol(Symbol::LeftParen)
                    || self.token_list[1].0 == Token::Symbol(Symbol::Dot)
                {
                    // subroutineCall
                    self.compile_subroutine_call()?;
                } else {
                    // varNameの場合

                    // varName(identifier)
                    process!(self, Token::Identifier(_))?;

                    // '['
                    if try_process!(self, Token::Symbol(Symbol::LeftBracket)).is_ok() {
                        // expression
                        self.compile_expression()?;
                        // ']'
                        process!(self, Token::Symbol(Symbol::RightBracket))?;
                    }
                }
            }
            _ => bail!(
                "termじゃない\n{}行目\n{:?}",
                self.token_list[0].1,
                self.token_list[0].0
            ),
        }

        self.end_tag("term");
        Ok(())
    }

    fn try_compile_op(&mut self) -> Result<()> {
        try_process!(
            self,
            Token::Symbol(
                Symbol::Plus
                    | Symbol::Minus
                    | Symbol::Asterisk
                    | Symbol::Slash
                    | Symbol::Ampersand
                    | Symbol::Pipe
                    | Symbol::Lt
                    | Symbol::Gt
                    | Symbol::Equal
            )
        )
    }

    fn compile_subroutine_call(&mut self) -> Result<()> {
        // subroutineName | (className | varName)
        process!(self, Token::Identifier(_))?;

        // (.subroutineName)?
        if self.token_list[0].0 == Token::Symbol(Symbol::Dot) {
            process!(self, Token::Symbol(Symbol::Dot))?;
            // subroutineName
            process!(self, Token::Identifier(_))?;
        }

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        self.start_tag("expressionList");

        // expression

        if self.token_list[0].0 != Token::Symbol(Symbol::RightParen) {
            self.compile_expression()?;

            while self.token_list[0].0 != Token::Symbol(Symbol::RightParen) {
                // ','
                process!(self, Token::Symbol(Symbol::Comma))?;
                // expression
                self.compile_expression()?;
            }
        }

        self.end_tag("expressionList");

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;

        Ok(())
    }
}
