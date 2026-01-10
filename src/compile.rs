use anyhow::{Context, Ok, Result, bail};

use crate::token::{Keyword, Symbol, Token};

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
        // $self.output.append(&mut current_token.to_xml());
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
            $self.token_list.remove(0);
            // $self.output.append(&mut current_token.0.to_xml());
            Ok(())
        }
    }};
}

macro_rules! name_process {
    ($self:expr) => {{
        let token = $self.token_list.remove(0);
        match token.0 {
            Token::Identifier(name) => Ok(name),
            _ => Err(anyhow::anyhow!(
                "トークンの形が違ってidentifier取り出せなかったよ {}行目 {:?}",
                token.1,
                token.0
            )),
        }
    }};
}

#[derive(Debug, Clone)]
enum VarType {
    Boolean,
    Int,
    Char,
    Class(String),
}

#[derive(Debug, Clone)]
enum ClassVarKind {
    Field,
    Static,
}

#[derive(Debug, Clone)]
enum SubroutineVarKind {
    Arg,
    Local,
}

#[derive(Debug)]
pub struct ClassVar {
    var_name: String,
    var_type: VarType,
    var_kind: ClassVarKind,
    var_number: usize,
}

#[derive(Debug)]
pub struct SubroutineVar {
    var_name: String,
    var_type: VarType,
    var_kind: SubroutineVarKind,
    var_number: usize,
}

#[derive(Debug)]
pub struct Compiler {
    token_list: Vec<(Token, usize)>,
    output: Vec<String>,
    class_name: String,
    class_var_table: Vec<ClassVar>,
    subroutine_var_table: Vec<SubroutineVar>,
    if_count: usize,
    while_count: usize,
}

impl Compiler {
    pub fn new(token_list: Vec<(Token, usize)>) -> Self {
        Compiler {
            token_list,
            output: vec![],
            class_name: String::new(),
            class_var_table: vec![],
            subroutine_var_table: vec![],
            if_count: 0,
            while_count: 0,
        }
    }

    fn write_line(&mut self, string: &str) {
        self.output.push(format!("{}\n", string));
    }

    fn subroutine_var_index(&self, var_name: &str) -> Option<usize> {
        for (idx, subroutine_var) in self.subroutine_var_table.iter().enumerate() {
            if subroutine_var.var_name.as_str() == var_name {
                return Some(idx);
            }
        }

        None
    }

    fn class_var_index(&self, var_name: &str) -> Option<usize> {
        for (idx, class_var) in self.class_var_table.iter().enumerate() {
            if class_var.var_name.as_str() == var_name {
                return Some(idx);
            }
        }

        None
    }

    fn field_var_count(&self) -> usize {
        self.class_var_table
            .iter()
            .filter(|&x| matches!(x.var_kind, ClassVarKind::Field))
            .count()
    }

    fn static_var_count(&self) -> usize {
        self.class_var_table
            .iter()
            .filter(|&x| matches!(x.var_kind, ClassVarKind::Static))
            .count()
    }

    fn arg_var_count(&self) -> usize {
        self.subroutine_var_table
            .iter()
            .filter(|&x| matches!(x.var_kind, SubroutineVarKind::Arg))
            .count()
    }

    fn local_var_count(&self) -> usize {
        self.subroutine_var_table
            .iter()
            .filter(|&x| matches!(x.var_kind, SubroutineVarKind::Local))
            .count()
    }

    fn resolve_var(&self, var_name: &str) -> Result<(&'static str, usize)> {
        if let Some(idx) = self.class_var_index(var_name) {
            let var_number = self.class_var_table[idx].var_number;
            match self.class_var_table[idx].var_kind {
                ClassVarKind::Field => Ok(("this", var_number)),
                ClassVarKind::Static => Ok(("static", var_number)),
            }
        } else if let Some(idx) = self.subroutine_var_index(var_name) {
            let var_number = self.subroutine_var_table[idx].var_number;
            match self.subroutine_var_table[idx].var_kind {
                SubroutineVarKind::Arg => Ok(("argument", var_number)),
                SubroutineVarKind::Local => Ok(("local", var_number)),
            }
        } else {
            bail!("変数名が見つからなかった")
        }
    }

    pub fn get_output(&self) -> Vec<String> {
        self.output.clone()
    }

    pub fn compile_class(&mut self) -> Result<()> {
        // 'class'
        process!(self, Token::Keyword(Keyword::Class))?;

        // className(identifier)
        if let Token::Identifier(class_name) = self.token_list.remove(0).0 {
            self.class_name = class_name;
        } else {
            bail!("classnameでお願い");
        }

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

        Ok(())
    }

    fn compile_class_var_dec(&mut self) -> Result<()> {
        let (var_kind, var_number) = match self.token_list.remove(0).0 {
            Token::Keyword(Keyword::Field) => (ClassVarKind::Field, self.field_var_count()),
            Token::Keyword(Keyword::Static) => (ClassVarKind::Static, self.static_var_count()),
            _ => bail!("field か staticで合ってくれ"),
        };

        // type
        let var_type = self.compile_type()?;

        // varName
        let var_name = name_process!(self)?;

        self.class_var_table.push(ClassVar {
            var_name,
            var_type: var_type.clone(),
            var_kind: var_kind.clone(),
            var_number,
        });

        // (',' varName)* ';'
        while try_process!(self, Token::Symbol(Symbol::SemiColon)).is_err() {
            process!(self, Token::Symbol(Symbol::Comma))?;
            let var_name = name_process!(self)?;

            let var_number = match var_kind {
                ClassVarKind::Field => self.field_var_count(),
                ClassVarKind::Static => self.static_var_count(),
            };

            self.class_var_table.push(ClassVar {
                var_name,
                var_type: var_type.clone(),
                var_kind: var_kind.clone(),
                var_number,
            });
        }

        Ok(())
    }

    fn compile_type(&mut self) -> Result<VarType> {
        // 'int' | 'char' | 'boolean' | className(identifier)
        match self.token_list.remove(0).0 {
            Token::Keyword(Keyword::Int) => Ok(VarType::Int),
            Token::Keyword(Keyword::Boolean) => Ok(VarType::Boolean),
            Token::Keyword(Keyword::Char) => Ok(VarType::Char),
            Token::Identifier(class_name) => Ok(VarType::Class(class_name)),
            _ => bail!("存在しない型を指定しているか型の指定がありません"),
        }
    }

    fn compile_subroutine_dec(&mut self) -> Result<()> {
        let mut subroutine_table: Vec<SubroutineVar> = vec![];

        let mut is_constructor = false;
        let mut is_method = false;

        // 'constructor' | 'function' | 'method'
        match self.token_list.remove(0).0 {
            Token::Keyword(Keyword::Function) => {}
            Token::Keyword(Keyword::Constructor) => is_constructor = true,
            Token::Keyword(Keyword::Method) => {
                subroutine_table.push(SubroutineVar {
                    var_name: "this".to_string(),
                    var_type: VarType::Class(self.class_name.clone()),
                    var_kind: SubroutineVarKind::Arg,
                    var_number: 0,
                });
                is_method = true;
            }
            _ => bail!("サブルーチンの種類をちゃんと書いてください"),
        }

        // ('void' | type)
        if try_process!(self, Token::Keyword(Keyword::Void)).is_err() {
            self.compile_type()?;
        }

        // subroutineName(identifier)
        let subroutine_name = match self.token_list.remove(0).0 {
            Token::Identifier(name) => name,
            _ => bail!("サブルーチン名が不正"),
        };

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        // parameterList
        while self.token_list[0].0 != Token::Symbol(Symbol::RightParen) {
            // type
            let var_type = self.compile_type()?;

            // varName(identifier)
            let var_name = name_process!(self)?;

            subroutine_table.push(SubroutineVar {
                var_name,
                var_type,
                var_kind: SubroutineVarKind::Arg,
                var_number: subroutine_table.len(),
            });

            // ','があるときは','を処理する
            if self.token_list[0].0 == Token::Symbol(Symbol::Comma) {
                process!(self, Token::Symbol(_))?;
            }
        }

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;

        // '{'
        process!(self, Token::Symbol(Symbol::LeftBrace))?;

        // compile_subroutine_var_decの前に設置する必要あり
        self.subroutine_var_table = subroutine_table;

        // subroutineBody
        // var_countは関数に必要なローカル変数の数を把握するために必要
        let local_var_count = self.compile_subroutine_var_dec()?;

        self.write_line(&format!(
            "function {}.{} {}",
            self.class_name, subroutine_name, local_var_count
        ));
        if is_method {
            self.write_line("push argument 0");
            self.write_line("pop pointer 0");
        }

        if is_constructor {
            let field_var_count = self.field_var_count();
            self.write_line(&format!("push constant {field_var_count}"));
            self.write_line("call Memory.alloc 1");
            self.write_line("pop pointer 0");
        }

        self.compile_subroutine_statements()?;

        // '}'

        process!(self, Token::Symbol(Symbol::RightBrace))?;

        Ok(())
    }

    // varDec*
    // ここでは全くWriteしない
    fn compile_subroutine_var_dec(&mut self) -> Result<u16> {
        let mut var_count = 0;

        while self.token_list[0].0 == Token::Keyword(Keyword::Var) {
            // 'var'
            process!(self, Token::Keyword(Keyword::Var))?;

            // type
            let var_type = self.compile_type()?;

            while self.token_list[0].0 != Token::Symbol(Symbol::SemiColon) {
                let var_name = name_process!(self)?;

                if self.token_list[0].0 == Token::Symbol(Symbol::Comma) {
                    process!(self, Token::Symbol(Symbol::Comma))?;
                }

                self.subroutine_var_table.push(SubroutineVar {
                    var_name,
                    var_type: var_type.clone(),
                    var_kind: SubroutineVarKind::Local,
                    var_number: self.local_var_count(),
                });

                var_count += 1;
            }

            // ';'
            process!(self, Token::Symbol(Symbol::SemiColon))?;
        }
        Ok(var_count)
    }

    fn compile_subroutine_statements(&mut self) -> Result<()> {
        // statements
        while self.token_list[0].0 != Token::Symbol(Symbol::RightBrace) {
            // statement
            self.compile_statement()?;
        }
        Ok(())
    }

    // '{' statements '}'
    fn compile_block_statements(&mut self) -> Result<()> {
        // '{'
        process!(self, Token::Symbol(Symbol::LeftBrace))?;

        // statements
        while self.token_list[0].0 != Token::Symbol(Symbol::RightBrace) {
            // statement
            self.compile_statement()?;
        }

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
        let mut is_arr = false;
        // 'let'
        process!(self, Token::Keyword(Keyword::Let))?;

        // varName(identifier)
        let var_name = name_process!(self)?;
        let (var_segment, var_number) = self.resolve_var(&var_name).context(format!(
            "at let statement\n {var_name}\n{:?}",
            self.class_var_table
        ))?;

        // ('[' expression ']')?
        // '['
        if try_process!(self, Token::Symbol(Symbol::LeftBracket)).is_ok() {
            is_arr = true;

            self.write_line(&format!("push {var_segment} {var_number}"));

            // expression
            self.compile_expression()?;

            self.write_line("add");

            // ']'
            process!(self, Token::Symbol(Symbol::RightBracket))?;
        }

        // '='
        process!(self, Token::Symbol(Symbol::Equal))?;

        // expression
        self.compile_expression()?;

        if is_arr {
            self.write_line("pop temp 0");
            self.write_line("pop pointer 1");
            self.write_line("push temp 0");
            self.write_line("pop that 0");
        } else {
            self.write_line(&format!("pop {var_segment} {var_number}"));
        }

        // ';'
        process!(self, Token::Symbol(Symbol::SemiColon))?;

        Ok(())
    }

    fn compile_if_statement(&mut self) -> Result<()> {
        // 'if'
        process!(self, Token::Keyword(Keyword::If))?;

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        let class_name = self.class_name.clone();

        let if_count = self.if_count;
        self.if_count += 1;

        // expression
        self.compile_expression()?; // +1

        self.write_line(&format!("if-goto IF_TRUE{class_name}{if_count}")); // -1
        self.write_line(&format!("goto IF_FALSE{class_name}{if_count}"));
        self.write_line(&format!("label IF_TRUE{class_name}{if_count}"));

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;

        // '{' statements '}'
        self.compile_block_statements()?;

        self.write_line(&format!("goto IF_LEFT{class_name}{if_count}"));

        self.write_line(&format!("label IF_FALSE{class_name}{if_count}"));
        // 'else' ?
        if try_process!(self, Token::Keyword(Keyword::Else)).is_ok() {
            // '{' statements '}'
            self.compile_block_statements()?;
        }

        self.write_line(&format!("label IF_LEFT{class_name}{if_count}"));

        Ok(())
    }

    fn compile_while_statement(&mut self) -> Result<()> {
        let class_name = self.class_name.clone();
        let while_count = self.while_count;
        self.while_count += 1;

        // 'while'
        process!(self, Token::Keyword(Keyword::While))?;

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        self.write_line(&format!("label WHILE_EXP{class_name}{while_count}"));

        // expression
        self.compile_expression()?; // +1

        self.write_line("not");

        self.write_line(&format!("if-goto WHILE_END{class_name}{while_count}")); // -1

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;

        // '{' statements '}'
        self.compile_block_statements()?;

        self.write_line(&format!("goto WHILE_EXP{class_name}{while_count}"));

        self.write_line(&format!("label WHILE_END{class_name}{while_count}"));

        Ok(())
    }

    fn compile_do_statement(&mut self) -> Result<()> {
        // 'do'
        process!(self, Token::Keyword(Keyword::Do))?;

        // let name = name_process!(self).context("at do")?;
        // subroutineCall
        // self.compile_subroutine_call(name)?;
        self.compile_expression()?;

        self.write_line("pop temp 0");

        // ';'
        process!(self, Token::Symbol(Symbol::SemiColon))?;

        Ok(())
    }

    fn compile_return_statement(&mut self) -> Result<()> {
        // 'return'
        process!(self, Token::Keyword(Keyword::Return))?;

        // ';' | expression ';'
        if try_process!(self, Token::Symbol(Symbol::SemiColon)).is_ok() {
            self.write_line("push constant 0");
        } else {
            self.compile_expression()?;
            process!(self, Token::Symbol(Symbol::SemiColon))?;
        }

        self.write_line("return");

        Ok(())
    }

    fn compile_expression(&mut self) -> Result<()> {
        // term
        self.compile_term()?;

        // op
        while self.is_op() {
            let op = self.op_to_instruction()?;
            // term
            self.compile_term()?;

            self.write_line(op);
        }

        Ok(())
    }

    fn compile_term(&mut self) -> Result<()> {
        match self.token_list.remove(0).0 {
            Token::Integer(number) => {
                self.write_line(&format!("push constant {}", number));
            }

            Token::String(string) => {
                let length = string.chars().count();

                // String.new(length)
                self.write_line(&format!("push constant {}", length));
                self.write_line("call String.new 1");
                for char in string.chars() {
                    // 先頭に新しく作られたstringがある（第0引数）
                    // String.appendChar(char)
                    self.write_line(&format!("push constant {}", char as u16));
                    self.write_line("call String.appendChar 2");
                }
            }

            Token::Keyword(Keyword::True) => {
                self.write_line("push constant 0");
                self.write_line("not");
            }

            Token::Keyword(Keyword::False) => {
                self.write_line("push constant 0");
            }

            Token::Keyword(Keyword::Null) => {
                self.write_line("push constant 0");
            }

            Token::Keyword(Keyword::This) => {
                self.write_line("push pointer 0");
            }

            Token::Symbol(Symbol::Minus) => {
                // term
                self.compile_term()?;
                // '-'
                self.write_line("neg");
            }

            Token::Symbol(Symbol::Tilde) => {
                // term
                self.compile_term()?;
                // '~'
                self.write_line("not");
            }

            Token::Symbol(Symbol::LeftParen) => {
                self.compile_expression()?;
                process!(self, Token::Symbol(Symbol::RightParen))?;
            }

            // varName ('[' expression ']')? | subroutineCall
            Token::Identifier(identifier) => {
                if self.token_list[0].0 == Token::Symbol(Symbol::LeftParen)
                    || self.token_list[0].0 == Token::Symbol(Symbol::Dot)
                {
                    // subroutineCall
                    self.compile_subroutine_call(identifier)?;
                } else {
                    // varNameの場合

                    // varName(identifier)
                    let var_name = identifier;

                    let (var_segment, var_number) =
                        self.resolve_var(&var_name).context(format!(
                            "at identifier {var_name}\n{:?}\n{:?}",
                            self.subroutine_var_table, self.class_var_table
                        ))?;

                    self.write_line(&format!("push {} {}", var_segment, var_number));

                    // '['
                    if try_process!(self, Token::Symbol(Symbol::LeftBracket)).is_ok() {
                        // expression
                        self.compile_expression()?;
                        self.write_line("add");
                        self.write_line("pop pointer 1");
                        self.write_line("push that 0");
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

        Ok(())
    }

    fn is_op(&mut self) -> bool {
        matches!(
            self.token_list[0].0,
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

    fn op_to_instruction(&mut self) -> Result<&'static str> {
        match self.token_list.remove(0).0 {
            Token::Symbol(x) => match x {
                Symbol::Plus => Ok("add"),
                Symbol::Minus => Ok("sub"),
                Symbol::Asterisk => Ok("call Math.multiply 2"),
                Symbol::Slash => Ok("call Math.divide 2"),
                Symbol::Ampersand => Ok("and"),
                Symbol::Pipe => Ok("or"),
                Symbol::Lt => Ok("lt"),
                Symbol::Gt => Ok("gt"),
                Symbol::Equal => Ok("eq"),
                _ => bail!("違う演算子である可能性が高い"),
            },
            _ => bail!("演算子じゃない"),
        }
    }

    fn compile_subroutine_call(&mut self, first_name: String) -> Result<()> {
        let mut is_method = false;
        // ちょっとずるいけど、初期値これにしとく
        let mut method_vm_segment = "pointer";
        let mut method_vm_number = 0;
        // className
        let (class_name, subroutine_name) = if self.token_list[0].0 == Token::Symbol(Symbol::Dot) {
            // (className | varName).subroutineName
            process!(self, Token::Symbol(Symbol::Dot)).context("at subroutine_call")?;
            let subroutine_name = name_process!(self)?;

            let class_name = if let Some(idx) = self.class_var_index(&first_name) {
                let kind = &self.class_var_table[idx].var_type;
                if let VarType::Class(var_class_name) = kind {
                    (method_vm_segment, method_vm_number) = self.resolve_var(&first_name)?;
                    is_method = true;
                    var_class_name.clone()
                } else {
                    bail!("クラス型じゃない")
                }
            } else if let Some(idx) = self.subroutine_var_index(&first_name) {
                let kind = &self.subroutine_var_table[idx].var_type;
                if let VarType::Class(var_class_name) = kind {
                    (method_vm_segment, method_vm_number) = self.resolve_var(&first_name)?;
                    is_method = true;
                    var_class_name.clone()
                } else {
                    bail!("クラス型じゃない")
                }
            } else {
                first_name
            };

            (class_name, subroutine_name)
        } else {
            // (this.) subroutineName
            is_method = true;

            (self.class_name.clone(), first_name)
        };

        // '('
        process!(self, Token::Symbol(Symbol::LeftParen))?;

        let mut arg_count = 0;

        if is_method {
            arg_count = 1;

            self.write_line(&format!("push {method_vm_segment} {method_vm_number}"));
        }

        while self.token_list[0].0 != Token::Symbol(Symbol::RightParen) {
            // expression
            self.compile_expression()?;
            arg_count += 1;

            if self.token_list[0].0 == Token::Symbol(Symbol::Comma) {
                // ','
                process!(self, Token::Symbol(Symbol::Comma))?;
            }
        }

        // ')'
        process!(self, Token::Symbol(Symbol::RightParen))?;

        // call className.subroutineName args
        self.write_line(&format!(
            "call {}.{} {}",
            class_name, subroutine_name, arg_count
        ));

        Ok(())
    }
}
