#[derive(Debug)]
pub enum TokenEnum {
    // keywords
    VARIABLE,
    FUNCTION,
    END,
    RETURN,
    PRINTLN,
    // string identifier
    DoubleQuote,
    // general
    EOF,
}

#[derive(Debug)]
pub struct Token {
    token_type: TokenEnum,
    lexeme: String,
    line: i32,
    // I dont the correct type for this `literal`
    // literal: ,
}

impl Token {
    pub fn new(token_type: TokenEnum, lexeme: String, line: i32) -> Self {
        Self {
            token_type,
            lexeme,
            line,
        }
    }
}
