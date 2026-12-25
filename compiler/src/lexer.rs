use crate::token::{Span, Token, TokenKind};

pub struct Lexer {
    file: String,
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
}

impl Lexer {
    pub fn new(file: &str, src: &str) -> Self {
        Self {
            file: file.to_string(),
            chars: src.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn span(&self, line: usize, col: usize) -> Span {
        Span {
            file: self.file.clone(),
            line,
            col,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        while let Some(ch) = self.peek() {
            let line = self.line;
            let col = self.col;

            match ch {
                ' ' | '\t' | '\r' => {
                    self.advance();
                }
                '\n' => {
                    self.advance();
                    tokens.push(Token {
                        kind: TokenKind::Newline,
                        span: self.span(line, col),
                    });
                }
                '/' if self.peek_next() == Some('/') => {
                    while let Some(c) = self.peek() {
                        if c == '\n' {
                            break;
                        }
                        self.advance();
                    }
                }
                '/' if self.peek_next() == Some('*') => {
                    self.advance();
                    self.advance();
                    let mut closed = false;
                    while let Some(c) = self.peek() {
                        if c == '*' && self.peek_next() == Some('/') {
                            self.advance();
                            self.advance();
                            closed = true;
                            break;
                        }
                        self.advance();
                    }
                    if !closed {
                        return Err(format!("{}:{}:{}: Unterminated block comment", self.file, line, col));
                    }
                }
                '"' => {
                    self.advance();
                    let mut s = String::new();
                    let mut closed = false;
                    while let Some(c) = self.advance() {
                        if c == '"' {
                            closed = true;
                            break;
                        } else if c == '\\' {
                            match self.advance() {
                                Some('n') => s.push('\n'),
                                Some('t') => s.push('\t'),
                                Some('r') => s.push('\r'),
                                Some('0') => s.push('\0'),
                                Some('\\') => s.push('\\'),
                                Some('"') => s.push('"'),
                                Some(other) => {
                                    return Err(format!(
                                        "{}:{}:{}: Unknown escape sequence '\\{}'",
                                        self.file, line, col, other
                                    ));
                                }
                                None => break,
                            }
                        } else {
                            s.push(c);
                        }
                    }
                    if !closed {
                        return Err(format!("{}:{}:{}: Unterminated string literal", self.file, line, col));
                    }
                    tokens.push(Token {
                        kind: TokenKind::Str(s),
                        span: self.span(line, col),
                    });
                }
                '\'' => {
                    self.advance();
                    let c = match self.advance() {
                        Some('\\') => match self.advance() {
                            Some('n') => '\n',
                            Some('t') => '\t',
                            Some('r') => '\r',
                            Some('0') => '\0',
                            Some('\\') => '\\',
                            Some('\'') => '\'',
                            Some(other) => {
                                return Err(format!("{}:{}:{}: Unknown char escape '\\{}'", self.file, line, col, other));
                            }
                            None => return Err(format!("{}:{}:{}: Unterminated char literal", self.file, line, col)),
                        },
                        Some(ch) => ch,
                        None => return Err(format!("{}:{}:{}: Unterminated char literal", self.file, line, col)),
                    };
                    if self.advance() != Some('\'') {
                        return Err(format!("{}:{}:{}: Expected closing single quote", self.file, line, col));
                    }
                    tokens.push(Token {
                        kind: TokenKind::Int(c as u32 as i64),
                        span: self.span(line, col),
                    });
                }
                '0' if matches!(self.peek_next(), Some('x') | Some('X')) => {
                    self.advance();
                    self.advance();
                    let mut hex = String::new();
                    while let Some(d) = self.peek() {
                        if d.is_ascii_hexdigit() {
                            hex.push(d);
                            self.advance();
                        } else if d == '_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    if hex.is_empty() {
                        return Err(format!("{}:{}:{}: Invalid hex literal", self.file, line, col));
                    }
                    let val = u64::from_str_radix(&hex, 16).map_err(|_| {
                        format!("{}:{}:{}: Hex literal overflow '0x{}'", self.file, line, col, hex)
                    })? as i64;
                    tokens.push(Token {
                        kind: TokenKind::Int(val),
                        span: self.span(line, col),
                    });
                }
                '0' if matches!(self.peek_next(), Some('b') | Some('B')) => {
                    self.advance();
                    self.advance();
                    let mut bin = String::new();
                    while let Some(d) = self.peek() {
                        if d == '0' || d == '1' {
                            bin.push(d);
                            self.advance();
                        } else if d == '_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    if bin.is_empty() {
                        return Err(format!("{}:{}:{}: Invalid binary literal", self.file, line, col));
                    }
                    let val = u64::from_str_radix(&bin, 2).map_err(|_| {
                        format!("{}:{}:{}: Binary literal overflow '0b{}'", self.file, line, col, bin)
                    })? as i64;
                    tokens.push(Token {
                        kind: TokenKind::Int(val),
                        span: self.span(line, col),
                    });
                }
                c if c.is_ascii_digit() => {
                    let mut num = String::new();
                    let mut is_float = false;
                    while let Some(d) = self.peek() {
                        if d.is_ascii_digit() {
                            num.push(d);
                            self.advance();
                        } else if d == '.' && self.peek_next().map_or(false, |n| n.is_ascii_digit()) && !is_float {
                            is_float = true;
                            num.push('.');
                            self.advance();
                        } else if d == '_' {
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let kind = if is_float {
                        let val: f64 = num.parse().map_err(|_| {
                            format!("{}:{}:{}: Invalid float literal '{}'", self.file, line, col, num)
                        })?;
                        TokenKind::Float(val)
                    } else {
                        let val: i64 = num.parse().map_err(|_| {
                            format!("{}:{}:{}: Invalid integer literal '{}'", self.file, line, col, num)
                        })?;
                        TokenKind::Int(val)
                    };
                    tokens.push(Token {
                        kind,
                        span: self.span(line, col),
                    });
                }
                c if c.is_ascii_alphabetic() || c == '_' => {
                    let mut ident = String::new();
                    while let Some(d) = self.peek() {
                        if d.is_ascii_alphanumeric() || d == '_' {
                            ident.push(d);
                            self.advance();
                        } else {
                            break;
                        }
                    }
                    let kind = match ident.as_str() {
                        "fn" => TokenKind::Fn,
                        "extern" => TokenKind::Extern,
                        "struct" => TokenKind::Struct,
                        "enum" => TokenKind::Enum,
                        "impl" => TokenKind::Impl,
                        "match" => TokenKind::Match,
                        "static" => TokenKind::Static,
                        "const" => TokenKind::Const,
                        "let" => TokenKind::Let,
                        "var" => TokenKind::Var,
                        "if" => TokenKind::If,
                        "else" => TokenKind::Else,
                        "while" => TokenKind::While,
                        "for" => TokenKind::For,
                        "in" => TokenKind::In,
                        "return" => TokenKind::Return,
                        "break" => TokenKind::Break,
                        "continue" => TokenKind::Continue,
                        "import" => TokenKind::Import,
                        "as" => TokenKind::As,
                        "mut" => TokenKind::Mut,
                        "true" => TokenKind::Bool(true),
                        "false" => TokenKind::Bool(false),
                        "null" => TokenKind::Null,
                        _ => TokenKind::Ident(ident),
                    };
                    tokens.push(Token {
                        kind,
                        span: self.span(line, col),
                    });
                }
                '@' => { self.advance(); tokens.push(Token { kind: TokenKind::At, span: self.span(line, col) }); }
                '(' => { self.advance(); tokens.push(Token { kind: TokenKind::LParen, span: self.span(line, col) }); }
                ')' => { self.advance(); tokens.push(Token { kind: TokenKind::RParen, span: self.span(line, col) }); }
                '{' => { self.advance(); tokens.push(Token { kind: TokenKind::LBrace, span: self.span(line, col) }); }
                '}' => { self.advance(); tokens.push(Token { kind: TokenKind::RBrace, span: self.span(line, col) }); }
                '[' => { self.advance(); tokens.push(Token { kind: TokenKind::LBracket, span: self.span(line, col) }); }
                ']' => { self.advance(); tokens.push(Token { kind: TokenKind::RBracket, span: self.span(line, col) }); }
                ',' => { self.advance(); tokens.push(Token { kind: TokenKind::Comma, span: self.span(line, col) }); }
                ':' => { self.advance(); tokens.push(Token { kind: TokenKind::Colon, span: self.span(line, col) }); }
                ';' => { self.advance(); tokens.push(Token { kind: TokenKind::Semi, span: self.span(line, col) }); }
                '~' => { self.advance(); tokens.push(Token { kind: TokenKind::Tilde, span: self.span(line, col) }); }
                '.' => {
                    self.advance();
                    if self.peek() == Some('.') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::DotDot, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Dot, span: self.span(line, col) });
                    }
                }
                '+' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::PlusEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Plus, span: self.span(line, col) });
                    }
                }
                '-' => {
                    self.advance();
                    if self.peek() == Some('>') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::Arrow, span: self.span(line, col) });
                    } else if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::MinusEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Minus, span: self.span(line, col) });
                    }
                }
                '*' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::StarEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Star, span: self.span(line, col) });
                    }
                }
                '/' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::SlashEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Slash, span: self.span(line, col) });
                    }
                }
                '%' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::PercentEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Percent, span: self.span(line, col) });
                    }
                }
                '=' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::EqEq, span: self.span(line, col) });
                    } else if self.peek() == Some('>') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::FatArrow, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Eq, span: self.span(line, col) });
                    }
                }
                '!' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::NotEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Bang, span: self.span(line, col) });
                    }
                }
                '<' => {
                    self.advance();
                    if self.peek() == Some('<') {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                            tokens.push(Token { kind: TokenKind::ShlEq, span: self.span(line, col) });
                        } else {
                            tokens.push(Token { kind: TokenKind::Shl, span: self.span(line, col) });
                        }
                    } else if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::LtEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Lt, span: self.span(line, col) });
                    }
                }
                '>' => {
                    self.advance();
                    if self.peek() == Some('>') {
                        self.advance();
                        if self.peek() == Some('=') {
                            self.advance();
                            tokens.push(Token { kind: TokenKind::ShrEq, span: self.span(line, col) });
                        } else {
                            tokens.push(Token { kind: TokenKind::Shr, span: self.span(line, col) });
                        }
                    } else if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::GtEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Gt, span: self.span(line, col) });
                    }
                }
                '&' => {
                    self.advance();
                    if self.peek() == Some('&') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::AndAnd, span: self.span(line, col) });
                    } else if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::AmpEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Amp, span: self.span(line, col) });
                    }
                }
                '|' => {
                    self.advance();
                    if self.peek() == Some('|') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::OrOr, span: self.span(line, col) });
                    } else if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::PipeEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Pipe, span: self.span(line, col) });
                    }
                }
                '^' => {
                    self.advance();
                    if self.peek() == Some('=') {
                        self.advance();
                        tokens.push(Token { kind: TokenKind::CaretEq, span: self.span(line, col) });
                    } else {
                        tokens.push(Token { kind: TokenKind::Caret, span: self.span(line, col) });
                    }
                }
                other => {
                    return Err(format!(
                        "{}:{}:{}: Unexpected character '{}'",
                        self.file, line, col, other
                    ));
                }
            }
        }

        tokens.push(Token {
            kind: TokenKind::Eof,
            span: self.span(self.line, self.col),
        });
        Ok(tokens)
    }
}
