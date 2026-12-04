#[derive(Debug, PartialEq)]
pub enum TokenKind {
    // Keywords
    Fn,
    Let,
    Var,
    If,
    Else,
    While,
    For,
    In,
    True,
    False,

    // Identifiers and values
    Identifier(String),
    Integer(i64),
    Float(f64),
    String(String),

    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    DotDot,
    Equal,
    EqualEqual,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,

    // Brackets and symbols
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Colon,
    Semicolon,
    Comma,

    // Special tokens
    Newline,
    EOF,
}

#[derive(Debug, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, PartialEq)]
pub struct LexerError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for LexerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at line {}, column {}",
            self.message, self.line, self.column
        )
    }
}

impl std::error::Error for LexerError {}

pub struct Lexer {
    source: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    // Create a new Lexer
    pub fn new(source: &str) -> Self {
        Self {
            source: source.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    // Look at the current character without advancing
    fn peek(&self) -> Option<char> {
        self.source.get(self.position).copied()
    }

    // Read the current character and advance
    fn advance(&mut self) -> Option<char> {
        let current = self.peek()?;

        self.position += 1;

        if current == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        Some(current)
    }

    // Skip spaces, tabs and carriage returns
    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.advance();
            } else {
                break;
            }
        }
    }

    // Read an integer or floating-point number
    fn read_number(&mut self) -> Result<TokenKind, LexerError> {
        let line = self.line;
        let column = self.column;
        let start = self.position;

        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                self.advance();
            } else {
                break;
            }
        }

        if self.peek() == Some('.')
            && self
                .source
                .get(self.position + 1)
                .is_some_and(|ch| ch.is_ascii_digit())
        {
            self.advance();

            while let Some(ch) = self.peek() {
                if ch.is_ascii_digit() {
                    self.advance();
                } else {
                    break;
                }
            }

            let number: String = self.source[start..self.position].iter().collect();

            let value = number
                .parse::<f64>()
                .map_err(|_| self.create_error(format!("Invalid float: {number}"), line, column))?;

            Ok(TokenKind::Float(value))
        } else {
            let number: String = self.source[start..self.position].iter().collect();

            let value = number.parse::<i64>().map_err(|_| {
                self.create_error(format!("Integer is out of range: {number}"), line, column)
            })?;

            Ok(TokenKind::Integer(value))
        }
    }

    // Read identifiers and keywords
    fn read_identifier(&mut self) -> TokenKind {
        let start = self.position;

        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || ch == '_' {
                self.advance();
            } else {
                break;
            }
        }

        let word: String = self.source[start..self.position].iter().collect();

        match word.as_str() {
            "true" => TokenKind::True,
            "false" => TokenKind::False,
            "fn" => TokenKind::Fn,
            "let" => TokenKind::Let,
            "var" => TokenKind::Var,
            "if" => TokenKind::If,
            "else" => TokenKind::Else,
            "while" => TokenKind::While,
            "for" => TokenKind::For,
            "in" => TokenKind::In,
            _ => TokenKind::Identifier(word),
        }
    }

    fn read_string(&mut self) -> Result<TokenKind, LexerError> {
        let line = self.line;
        let column = self.column;

        self.advance();

        let mut value = String::new();

        while let Some(ch) = self.peek() {
            if ch == '"' {
                self.advance();
                return Ok(TokenKind::String(value));
            }

            if ch == '\n' {
                return Err(self.create_error("Unterminated string".to_string(), line, column));
            }

            if ch == '\\' {
                self.advance();

                let escaped = self.advance().ok_or_else(|| {
                    self.create_error("Unterminated escape sequence".to_string(), line, column)
                })?;

                match escaped {
                    'n' => value.push('\n'),
                    't' => value.push('\t'),
                    '"' => value.push('"'),
                    '\\' => value.push('\\'),
                    _ => {
                        return Err(self.create_error(
                            format!("Unknown escape sequence: \\{}", escaped),
                            self.line,
                            self.column.saturating_sub(1),
                        ));
                    }
                }
            } else {
                value.push(ch);
                self.advance();
            }
        }

        Err(self.create_error("Unterminated string".to_string(), line, column))
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, LexerError> {
        let mut tokens = Vec::new();

        while let Some(ch) = self.peek() {
            let line = self.line;
            let column = self.column;

            match ch {
                '"' => {
                    let kind = self.read_string()?;

                    tokens.push(Token { kind, line, column });
                }

                ' ' | '\t' | '\r' => {
                    self.skip_whitespace();
                }

                '\n' => {
                    self.advance();

                    tokens.push(Token {
                        kind: TokenKind::Newline,
                        line,
                        column,
                    });
                }

                '0'..='9' => {
                    let kind = self.read_number()?;

                    tokens.push(Token { kind, line, column });
                }

                'a'..='z' | 'A'..='Z' | '_' => {
                    let kind = self.read_identifier();

                    tokens.push(Token { kind, line, column });
                }

                '+' | '-' | '*' | '/' | '=' | '!' | '<' | '>' | '&' | '|' | '(' | ')' | '{'
                | '}' | ':' | ';' | ',' | '.' => {
                    self.advance();

                    let kind = match ch {
                        '+' => TokenKind::Plus,
                        '-' => TokenKind::Minus,
                        '*' => TokenKind::Star,
                        '/' => TokenKind::Slash,

                        '.' => {
                            if self.peek() == Some('.') {
                                self.advance();
                                TokenKind::DotDot
                            } else {
                                return Err(self.create_error(
                                    "Unexpected character '.'".to_string(),
                                    line,
                                    column,
                                ));
                            }
                        }

                        '=' => {
                            if self.peek() == Some('=') {
                                self.advance();
                                TokenKind::EqualEqual
                            } else {
                                TokenKind::Equal
                            }
                        }

                        '!' => {
                            if self.peek() == Some('=') {
                                self.advance();
                                TokenKind::NotEqual
                            } else {
                                return Err(self.create_error(
                                    "Unexpected character '!'".to_string(),
                                    line,
                                    column,
                                ));
                            }
                        }

                        '<' => {
                            if self.peek() == Some('=') {
                                self.advance();
                                TokenKind::LessEqual
                            } else {
                                TokenKind::Less
                            }
                        }

                        '>' => {
                            if self.peek() == Some('=') {
                                self.advance();
                                TokenKind::GreaterEqual
                            } else {
                                TokenKind::Greater
                            }
                        }

                        '&' => {
                            if self.peek() == Some('&') {
                                self.advance();
                                TokenKind::And
                            } else {
                                return Err(self.create_error(
                                    "Unexpected character '&'".to_string(),
                                    line,
                                    column,
                                ));
                            }
                        }

                        '|' => {
                            if self.peek() == Some('|') {
                                self.advance();
                                TokenKind::Or
                            } else {
                                return Err(self.create_error(
                                    "Unexpected character '|'".to_string(),
                                    line,
                                    column,
                                ));
                            }
                        }

                        '(' => TokenKind::LeftParen,
                        ')' => TokenKind::RightParen,
                        '{' => TokenKind::LeftBrace,
                        '}' => TokenKind::RightBrace,
                        ':' => TokenKind::Colon,
                        ';' => TokenKind::Semicolon,
                        ',' => TokenKind::Comma,

                        _ => unreachable!(),
                    };

                    tokens.push(Token { kind, line, column });
                }

                _ => {
                    return Err(self.create_error(
                        format!("Unexpected character '{}'", ch),
                        line,
                        column,
                    ));
                }
            }
        }

        tokens.push(Token {
            kind: TokenKind::EOF,
            line: self.line,
            column: self.column,
        });

        Ok(tokens)
    }

    fn create_error(&self, message: String, line: usize, column: usize) -> LexerError {
        LexerError {
            message,
            line,
            column,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_keywords() {
        let mut lexer = Lexer::new("let var fn if else");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Let);
        assert_eq!(tokens[1].kind, TokenKind::Var);
        assert_eq!(tokens[2].kind, TokenKind::Fn);
        assert_eq!(tokens[3].kind, TokenKind::If);
        assert_eq!(tokens[4].kind, TokenKind::Else);
    }

    #[test]
    fn test_numbers() {
        let mut lexer = Lexer::new("123 45.6");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::Integer(123));
        assert_eq!(tokens[1].kind, TokenKind::Float(45.6));
    }

    #[test]
    fn test_strings() {
        let mut lexer = Lexer::new(r#""BREAK""#);
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::String("BREAK".to_string()));
    }

    #[test]
    fn test_invalid_character() {
        let mut lexer = Lexer::new("@");
        assert!(lexer.tokenize().is_err());
    }

    #[test]
    fn test_logical_operators() {
        let mut lexer = Lexer::new("true && false || true");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[1].kind, TokenKind::And);
        assert_eq!(tokens[3].kind, TokenKind::Or);
    }

    #[test]
    fn test_invalid_logical_operators() {
        let mut lexer = Lexer::new("&");
        assert!(lexer.tokenize().is_err());

        let mut lexer = Lexer::new("|");
        assert!(lexer.tokenize().is_err());
    }

    #[test]
    fn test_for_range_tokens() {
        let mut lexer = Lexer::new("for i in 0..10");
        let tokens = lexer.tokenize().unwrap();

        assert_eq!(tokens[0].kind, TokenKind::For);
        assert_eq!(tokens[1].kind, TokenKind::Identifier("i".to_string()));
        assert_eq!(tokens[2].kind, TokenKind::In);
        assert_eq!(tokens[3].kind, TokenKind::Integer(0));
        assert_eq!(tokens[4].kind, TokenKind::DotDot);
        assert_eq!(tokens[5].kind, TokenKind::Integer(10));
    }

    #[test]
    fn test_error_position_invalid_character() {
        let mut lexer = Lexer::new("let x = 10\n@");

        let error = lexer.tokenize().unwrap_err();

        assert_eq!(error.message, "Unexpected character '@'");
        assert_eq!(error.line, 2);
        assert_eq!(error.column, 1);
    }

    #[test]
    fn test_error_position_invalid_number() {
        let mut lexer = Lexer::new("let x = 999999999999999999999999");

        let error = lexer.tokenize().unwrap_err();

        assert_eq!(error.line, 1);
        assert_eq!(error.column, 9);
        assert!(error.message.contains("Integer is out of range"));
    }

    #[test]
    fn test_error_position_unterminated_string() {
        let mut lexer = Lexer::new("let text = \"BREAK");

        let error = lexer.tokenize().unwrap_err();

        assert_eq!(error.message, "Unterminated string");
        assert_eq!(error.line, 1);
        assert_eq!(error.column, 12);
    }
}
