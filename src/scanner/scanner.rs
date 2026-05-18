use crate::tokens::Token;
use crate::tokens::TokenEnum;

#[derive(Debug)]
pub struct Scanner {
    // extracted tokens from source [v, a, r , n, a, m,e, =, ",...]
    tokens: Vec<Token>,
    // source is the raw line content `var name = "John Doe"`
    source: String,
}

impl Scanner {
    pub fn scan_tokens(&self) -> Vec<Token> {
        // TODO: Identify tokens by self.source string.
        let token = Token::new(TokenEnum::VARIABLE, String::from("var"), 3);

        return vec![token];
    }

    pub fn new(source: String) -> Self {
        Self {
            tokens: Vec::new(),
            source,
        }
    }
}
