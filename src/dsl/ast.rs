use super::lexer::Span;

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Assign {
        name: String,
        expr: PipeExpr,
        span: Span,
    },
    Expr {
        expr: PipeExpr,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct PipeExpr {
    pub stages: Vec<Stage>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    Call {
        name: String,
        args: Vec<Arg>,
        span: Span,
    },
    Ident {
        name: String,
        span: Span,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Arg {
    pub name: Option<String>,
    pub value: ValueExpr,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ValueExpr {
    Number(f64),
    String(String),
    Ident(String),
    Member { object: String, field: String },
    Tuple(Vec<ValueExpr>),
    Pipe(PipeExpr),
}
