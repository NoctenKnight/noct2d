use super::ast::{Arg, PipeExpr, Program, Stage, Statement, ValueExpr};
use super::lexer::{tokenize, ParseError, Span, Token, TokenKind};

pub fn parse_program(input: &str) -> Result<Program, ParseError> {
    let tokens = tokenize(input)?;
    let mut parser = Parser { tokens, pos: 0 };
    parser.parse_program()
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn peek_n(&self, offset: usize) -> &Token {
        let idx = (self.pos + offset).min(self.tokens.len() - 1);
        &self.tokens[idx]
    }

    fn advance(&mut self) -> Token {
        let tok = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        tok
    }

    fn skip_separators(&mut self) {
        while matches!(
            self.peek().kind,
            TokenKind::Newline | TokenKind::Semi
        ) {
            self.advance();
        }
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek().kind, TokenKind::Newline) {
            self.advance();
        }
    }

    fn expect(&mut self, expected: &TokenKind, label: &str) -> Result<Token, ParseError> {
        let tok = self.peek().clone();
        if std::mem::discriminant(&tok.kind) == std::mem::discriminant(expected) {
            Ok(self.advance())
        } else {
            Err(ParseError {
                message: format!("expected {label}, found {:?}", tok.kind),
                span: tok.span,
            })
        }
    }

    fn parse_program(&mut self) -> Result<Program, ParseError> {
        let mut statements = Vec::new();
        self.skip_separators();
        while !matches!(self.peek().kind, TokenKind::Eof) {
            statements.push(self.parse_statement()?);
            if matches!(
                self.peek().kind,
                TokenKind::Newline | TokenKind::Semi | TokenKind::Eof
            ) {
                self.skip_separators();
            } else {
                let tok = self.peek();
                return Err(ParseError {
                    message: format!("unexpected token {:?} after statement", tok.kind),
                    span: tok.span,
                });
            }
        }
        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<Statement, ParseError> {
        let span = self.peek().span;
        if let TokenKind::Ident(name) = &self.peek().kind {
            if matches!(self.peek_n(1).kind, TokenKind::Eq) {
                let name = name.clone();
                self.advance(); // ident
                self.advance(); // =
                self.skip_newlines();
                let expr = self.parse_pipe_expr()?;
                return Ok(Statement::Assign { name, expr, span });
            }
        }
        let expr = self.parse_pipe_expr()?;
        Ok(Statement::Expr { expr, span })
    }

    fn parse_pipe_expr(&mut self) -> Result<PipeExpr, ParseError> {
        let mut stages = vec![self.parse_stage()?];
        loop {
            // Allow multi-line pipe chains:
            //   circle(40)
            //     | subtract(rect(20, 60))
            let mut look = 0;
            while matches!(self.peek_n(look).kind, TokenKind::Newline) {
                look += 1;
            }
            if matches!(self.peek_n(look).kind, TokenKind::Pipe) {
                for _ in 0..=look {
                    self.advance();
                }
                self.skip_newlines();
                stages.push(self.parse_stage()?);
            } else {
                break;
            }
        }
        Ok(PipeExpr { stages })
    }

    fn parse_stage(&mut self) -> Result<Stage, ParseError> {
        let tok = self.peek().clone();
        let name = match tok.kind {
            TokenKind::Ident(ref s) => {
                let s = s.clone();
                self.advance();
                s
            }
            _ => {
                return Err(ParseError {
                    message: format!("expected stage identifier, found {:?}", tok.kind),
                    span: tok.span,
                });
            }
        };

        if matches!(self.peek().kind, TokenKind::LParen) {
            let args = self.parse_arg_list()?;
            Ok(Stage::Call {
                name,
                args,
                span: tok.span,
            })
        } else {
            Ok(Stage::Ident {
                name,
                span: tok.span,
            })
        }
    }

    fn parse_arg_list(&mut self) -> Result<Vec<Arg>, ParseError> {
        self.expect(&TokenKind::LParen, "'('")?;
        self.skip_newlines();
        let mut args = Vec::new();
        while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
            args.push(self.parse_arg()?);
            self.skip_newlines();
            if matches!(self.peek().kind, TokenKind::Comma) {
                self.advance();
                self.skip_newlines();
            } else {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "')'")?;
        Ok(args)
    }

    fn parse_arg(&mut self) -> Result<Arg, ParseError> {
        let span = self.peek().span;
        if let TokenKind::Ident(name) = &self.peek().kind {
            if matches!(self.peek_n(1).kind, TokenKind::Eq) {
                let name = name.clone();
                self.advance(); // ident
                self.advance(); // =
                self.skip_newlines();
                let value = self.parse_value_expr()?;
                return Ok(Arg {
                    name: Some(name),
                    value,
                    span,
                });
            }
        }
        let value = self.parse_value_expr()?;
        Ok(Arg {
            name: None,
            value,
            span,
        })
    }

    fn parse_value_expr(&mut self) -> Result<ValueExpr, ParseError> {
        let tok = self.peek().clone();
        match tok.kind {
            TokenKind::Number(n) => {
                self.advance();
                Ok(ValueExpr::Number(n))
            }
            TokenKind::Minus => {
                self.advance();
                match self.peek().kind {
                    TokenKind::Number(n) => {
                        self.advance();
                        Ok(ValueExpr::Number(-n))
                    }
                    _ => Err(ParseError {
                        message: "expected number after '-'".into(),
                        span: tok.span,
                    }),
                }
            }
            TokenKind::Plus => {
                self.advance();
                match self.peek().kind {
                    TokenKind::Number(n) => {
                        self.advance();
                        Ok(ValueExpr::Number(n))
                    }
                    _ => Err(ParseError {
                        message: "expected number after '+'".into(),
                        span: tok.span,
                    }),
                }
            }
            TokenKind::String(s) => {
                self.advance();
                Ok(ValueExpr::String(s))
            }
            TokenKind::LParen => {
                self.advance();
                self.skip_newlines();
                let mut items = Vec::new();
                while !matches!(self.peek().kind, TokenKind::RParen | TokenKind::Eof) {
                    items.push(self.parse_value_expr()?);
                    self.skip_newlines();
                    if matches!(self.peek().kind, TokenKind::Comma) {
                        self.advance();
                        self.skip_newlines();
                    } else {
                        break;
                    }
                }
                self.expect(&TokenKind::RParen, "')'")?;
                Ok(ValueExpr::Tuple(items))
            }
            TokenKind::Ident(ref name) => {
                let name = name.clone();
                if matches!(self.peek_n(1).kind, TokenKind::LParen) {
                    let pipe = self.parse_pipe_expr()?;
                    Ok(ValueExpr::Pipe(pipe))
                } else if matches!(self.peek_n(1).kind, TokenKind::Dot) {
                    self.advance(); // object
                    self.advance(); // .
                    let field_tok = self.peek().clone();
                    if let TokenKind::Ident(field) = field_tok.kind {
                        self.advance();
                        Ok(ValueExpr::Member {
                            object: name,
                            field,
                        })
                    } else {
                        Err(ParseError {
                            message: "expected anchor name after '.'".into(),
                            span: field_tok.span,
                        })
                    }
                } else if matches!(self.peek_n(1).kind, TokenKind::Pipe) {
                    let pipe = self.parse_pipe_expr()?;
                    Ok(ValueExpr::Pipe(pipe))
                } else {
                    self.advance();
                    Ok(ValueExpr::Ident(name))
                }
            }
            _ => Err(ParseError {
                message: format!("expected value expression, found {:?}", tok.kind),
                span: Span {
                    line: tok.span.line,
                    col: tok.span.col,
                },
            }),
        }
    }
}
