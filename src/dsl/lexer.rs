#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident(String),
    Number(f64),
    String(String),
    Pipe,      // |
    Eq,        // =
    LParen,    // (
    RParen,    // )
    Comma,     // ,
    Dot,       // .
    Plus,      // +
    Minus,     // -
    Newline,   // \n
    Semi,      // ;
    Eof,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "parse error at line {}, col {}: {}",
            self.span.line, self.span.col, self.message
        )
    }
}

impl std::error::Error for ParseError {}

pub fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut line = 1usize;
    let mut col = 1usize;

    while i < chars.len() {
        let ch = chars[i];
        let span = Span { line, col };

        match ch {
            ' ' | '\t' | '\r' => {
                i += 1;
                col += 1;
            }
            '\n' => {
                tokens.push(Token {
                    kind: TokenKind::Newline,
                    span,
                });
                i += 1;
                line += 1;
                col = 1;
            }
            ';' => {
                tokens.push(Token {
                    kind: TokenKind::Semi,
                    span,
                });
                i += 1;
                col += 1;
            }
            '/' if i + 1 < chars.len() && chars[i + 1] == '/' => {
                // Line comment
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                    col += 1;
                }
            }
            '|' => {
                tokens.push(Token {
                    kind: TokenKind::Pipe,
                    span,
                });
                i += 1;
                col += 1;
            }
            '=' => {
                tokens.push(Token {
                    kind: TokenKind::Eq,
                    span,
                });
                i += 1;
                col += 1;
            }
            '(' => {
                tokens.push(Token {
                    kind: TokenKind::LParen,
                    span,
                });
                i += 1;
                col += 1;
            }
            ')' => {
                tokens.push(Token {
                    kind: TokenKind::RParen,
                    span,
                });
                i += 1;
                col += 1;
            }
            ',' => {
                tokens.push(Token {
                    kind: TokenKind::Comma,
                    span,
                });
                i += 1;
                col += 1;
            }
            '.' => {
                tokens.push(Token {
                    kind: TokenKind::Dot,
                    span,
                });
                i += 1;
                col += 1;
            }
            '+' => {
                tokens.push(Token {
                    kind: TokenKind::Plus,
                    span,
                });
                i += 1;
                col += 1;
            }
            '-' => {
                tokens.push(Token {
                    kind: TokenKind::Minus,
                    span,
                });
                i += 1;
                col += 1;
            }
            '"' | '\'' => {
                let quote = ch;
                i += 1;
                col += 1;
                let mut s = String::new();
                let mut closed = false;
                while i < chars.len() {
                    let c = chars[i];
                    if c == '\\' && i + 1 < chars.len() {
                        let next = chars[i + 1];
                        let escaped = match next {
                            'n' => '\n',
                            't' => '\t',
                            '\\' => '\\',
                            '"' => '"',
                            '\'' => '\'',
                            other => other,
                        };
                        s.push(escaped);
                        i += 2;
                        col += 2;
                    } else if c == quote {
                        i += 1;
                        col += 1;
                        closed = true;
                        break;
                    } else if c == '\n' {
                        return Err(ParseError {
                            message: "unterminated string literal".into(),
                            span,
                        });
                    } else {
                        s.push(c);
                        i += 1;
                        col += 1;
                    }
                }
                if !closed {
                    return Err(ParseError {
                        message: "unterminated string literal".into(),
                        span,
                    });
                }
                tokens.push(Token {
                    kind: TokenKind::String(s),
                    span,
                });
            }
            c if c.is_ascii_digit() => {
                let start = i;
                let mut has_dot = false;
                while i < chars.len() {
                    let c2 = chars[i];
                    if c2.is_ascii_digit() {
                        i += 1;
                        col += 1;
                    } else if c2 == '.' && !has_dot && i + 1 < chars.len() && chars[i + 1].is_ascii_digit() {
                        has_dot = true;
                        i += 1;
                        col += 1;
                    } else {
                        break;
                    }
                }
                let raw: String = chars[start..i].iter().collect();
                let val: f64 = raw.parse().map_err(|_| ParseError {
                    message: format!("invalid number literal '{raw}'"),
                    span,
                })?;
                tokens.push(Token {
                    kind: TokenKind::Number(val),
                    span,
                });
            }
            c if c.is_ascii_alphabetic() || c == '_' => {
                let start = i;
                while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                    col += 1;
                }
                let ident: String = chars[start..i].iter().collect();
                tokens.push(Token {
                    kind: TokenKind::Ident(ident),
                    span,
                });
            }
            other => {
                return Err(ParseError {
                    message: format!("unexpected character '{other}'"),
                    span,
                });
            }
        }
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span { line, col },
    });
    Ok(tokens)
}
