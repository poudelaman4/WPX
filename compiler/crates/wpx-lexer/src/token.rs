use wpx_ast::Span;
use crate::keyword::Keyword;

#[derive(Clone, Debug, PartialEq)]
pub enum TokenKind {
    Keyword(Keyword),
    Ident(String),
    Int(String),
    Str(String),
    RawPhp(String),
    Plus,
    Minus,
    Star,
    Slash,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    Eq,
    AndAnd,
    OrOr,
    Bang,
    Question,
    QuestionQuestion,
    Dot,
    Comma,
    Colon,
    FatArrow,
    LParen,
    RParen,
    LBracket,
    RBracket,
    LBrace,
    RBrace,
    Newline,
    Eof,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Trivia {
    Comment(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}
