use crate::ast::{BinaryOperator, Expression, Program, Statement, UnaryOperator};
use crate::lexer::{Token, TokenKind};

#[derive(Debug, PartialEq)]
pub struct ParserError {
    pub message: String,
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for ParserError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at line {}, column {}",
            self.message, self.line, self.column
        )
    }
}

impl std::error::Error for ParserError {}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    fn create_error(&self, message: String) -> ParserError {
        let token = self.peek();

        ParserError {
            message,
            line: token.map_or(1, |token| token.line),
            column: token.map_or(1, |token| token.column),
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn advance(&mut self) -> Option<&Token> {
        if self.position < self.tokens.len() {
            self.position += 1;
            self.tokens.get(self.position - 1)
        } else {
            None
        }
    }

    fn parse_expression(&mut self) -> Result<Expression, ParserError> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.parse_and()?;

        while self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::Or))
        {
            self.advance();

            let right = self.parse_and()?;

            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOperator::Or,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.parse_comparison()?;

        while self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::And))
        {
            self.advance();

            let right = self.parse_comparison()?;

            left = Expression::Binary {
                left: Box::new(left),
                operator: BinaryOperator::And,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_comparison(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.parse_addition()?;

        loop {
            let operator = match self.peek() {
                Some(token) if matches!(&token.kind, TokenKind::EqualEqual) => {
                    BinaryOperator::Equal
                }
                Some(token) if matches!(&token.kind, TokenKind::NotEqual) => {
                    BinaryOperator::NotEqual
                }
                Some(token) if matches!(&token.kind, TokenKind::Less) => BinaryOperator::Less,
                Some(token) if matches!(&token.kind, TokenKind::LessEqual) => {
                    BinaryOperator::LessEqual
                }
                Some(token) if matches!(&token.kind, TokenKind::Greater) => BinaryOperator::Greater,
                Some(token) if matches!(&token.kind, TokenKind::GreaterEqual) => {
                    BinaryOperator::GreaterEqual
                }
                _ => break,
            };

            self.advance();

            let right = self.parse_addition()?;

            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_addition(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.parse_multiplication()?;

        loop {
            let operator = match self.peek() {
                Some(token) if matches!(&token.kind, TokenKind::Plus) => BinaryOperator::Add,
                Some(token) if matches!(&token.kind, TokenKind::Minus) => BinaryOperator::Subtract,
                _ => break,
            };

            self.advance();

            let right = self.parse_multiplication()?;

            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_multiplication(&mut self) -> Result<Expression, ParserError> {
        let mut left = self.parse_unary()?;

        loop {
            let operator = match self.peek() {
                Some(token) if matches!(&token.kind, TokenKind::Star) => BinaryOperator::Multiply,
                Some(token) if matches!(&token.kind, TokenKind::Slash) => BinaryOperator::Divide,
                _ => break,
            };

            self.advance();

            let right = self.parse_unary()?;

            left = Expression::Binary {
                left: Box::new(left),
                operator,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expression, ParserError> {
        if self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::Minus))
        {
            self.advance();

            let operand = self.parse_unary()?;

            return Ok(Expression::Unary {
                operator: UnaryOperator::Negate,
                operand: Box::new(operand),
            });
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expression, ParserError> {
        let token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected expression".to_string()));
            }
        };

        match &token.kind {
            TokenKind::Integer(value) => Ok(Expression::Integer(*value)),
            TokenKind::Float(value) => Ok(Expression::Float(*value)),
            TokenKind::String(value) => Ok(Expression::String(value.clone())),
            TokenKind::Identifier(name) => Ok(Expression::Identifier(name.clone())),
            TokenKind::LeftParen => {
                let expression = self.parse_expression()?;

                let closing = match self.advance() {
                    Some(token) => token,
                    None => {
                        return Err(self.create_error("Expected ')'".to_string()));
                    }
                };

                if !matches!(&closing.kind, TokenKind::RightParen) {
                    return Err(ParserError {
                        message: "Expected ')' after expression".to_string(),
                        line: closing.line,
                        column: closing.column,
                    });
                }

                Ok(expression)
            }
            TokenKind::True => Ok(Expression::Boolean(true)),
            TokenKind::False => Ok(Expression::Boolean(false)),
            _ => Err(ParserError {
                message: format!("Unexpected token in expression: {:?}", token.kind),
                line: token.line,
                column: token.column,
            }),
        }
    }

    fn parse_variable_declaration(&mut self) -> Result<Statement, ParserError> {
        let declaration = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected variable declaration".to_string()));
            }
        };

        let mutable = matches!(&declaration.kind, TokenKind::Var);

        let name_token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected variable name".to_string()));
            }
        };

        let name = match &name_token.kind {
            TokenKind::Identifier(name) => name.clone(),
            _ => {
                return Err(self.create_error("Expected identifier".to_string()));
            }
        };

        let equal_token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected '='".to_string()));
            }
        };

        if !matches!(&equal_token.kind, TokenKind::Equal) {
            return Err(self.create_error("Expected '=' after variable name".to_string()));
        }

        let value = self.parse_expression()?;

        Ok(Statement::VariableDeclaration {
            name,
            mutable,
            value,
        })
    }

    fn parse_assignment(&mut self) -> Result<Statement, ParserError> {
        let name_token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected variable name".to_string()));
            }
        };

        let name = match &name_token.kind {
            TokenKind::Identifier(name) => name.clone(),
            _ => {
                return Err(self.create_error("Expected identifier".to_string()));
            }
        };

        let equal_token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected '='".to_string()));
            }
        };

        if !matches!(&equal_token.kind, TokenKind::Equal) {
            return Err(self.create_error("Expected '=' after variable name".to_string()));
        }

        let value = self.parse_expression()?;

        Ok(Statement::Assignment { name, value })
    }

    fn parse_block(&mut self) -> Result<Vec<Statement>, ParserError> {
        let opening = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected '{'".to_string()));
            }
        };

        if !matches!(&opening.kind, TokenKind::LeftBrace) {
            return Err(self.create_error("Expected '{' before block".to_string()));
        }

        let mut statements = Vec::new();

        loop {
            while self.peek().is_some_and(|token| {
                matches!(&token.kind, TokenKind::Newline | TokenKind::Semicolon)
            }) {
                self.advance();
            }

            if self
                .peek()
                .is_some_and(|token| matches!(&token.kind, TokenKind::RightBrace))
            {
                self.advance();
                return Ok(statements);
            }

            if self
                .peek()
                .is_none_or(|token| matches!(&token.kind, TokenKind::EOF))
            {
                return Err(self.create_error("Expected '}' to close block".to_string()));
            }

            statements.push(self.parse_statement()?);

            let valid_end = self.peek().is_some_and(|token| {
                matches!(
                    &token.kind,
                    TokenKind::Newline | TokenKind::Semicolon | TokenKind::RightBrace
                )
            });

            if !valid_end
                && !self
                    .peek()
                    .is_some_and(|token| matches!(&token.kind, TokenKind::EOF))
            {
                return Err(self.create_error("Expected end of statement inside block".to_string()));
            }
        }
    }

    fn parse_if_statement(&mut self) -> Result<Statement, ParserError> {
        self.advance();

        let condition = self.parse_expression()?;

        let then_branch = self.parse_block()?;

        let saved_position = self.position;

        while self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::Newline))
        {
            self.advance();
        }

        let else_branch = if self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::Else))
        {
            self.advance();
            Some(self.parse_block()?)
        } else {
            self.position = saved_position;
            None
        };

        Ok(Statement::If {
            condition,
            then_branch,
            else_branch,
        })
    }

    fn parse_while_statement(&mut self) -> Result<Statement, ParserError> {
        self.advance();

        let condition = self.parse_expression()?;

        let body = self.parse_block()?;

        Ok(Statement::While { condition, body })
    }

    fn parse_for_statement(&mut self) -> Result<Statement, ParserError> {
        self.advance();

        let variable_token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected loop variable".to_string()));
            }
        };

        let variable = match &variable_token.kind {
            TokenKind::Identifier(name) => name.clone(),
            _ => {
                return Err(self.create_error("Expected loop variable name".to_string()));
            }
        };

        let in_token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected 'in' after loop variable".to_string()));
            }
        };

        if !matches!(&in_token.kind, TokenKind::In) {
            return Err(self.create_error("Expected 'in' after loop variable".to_string()));
        }

        let start = self.parse_expression()?;

        let range_token = match self.advance() {
            Some(token) => token,
            None => {
                return Err(self.create_error("Expected '..' in for range".to_string()));
            }
        };

        if !matches!(&range_token.kind, TokenKind::DotDot) {
            return Err(self.create_error("Expected '..' in for range".to_string()));
        }

        let end = self.parse_expression()?;

        let body = self.parse_block()?;

        Ok(Statement::For {
            variable,
            start,
            end,
            body,
        })
    }

    fn parse_statement(&mut self) -> Result<Statement, ParserError> {
        if self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::Let | TokenKind::Var))
        {
            return self.parse_variable_declaration();
        }

        if self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::If))
        {
            return self.parse_if_statement();
        }

        if self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::While))
        {
            return self.parse_while_statement();
        }

        if self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::For))
        {
            return self.parse_for_statement();
        }

        if self
            .peek()
            .is_some_and(|token| matches!(&token.kind, TokenKind::Identifier(_)))
        {
            return self.parse_assignment();
        }

        Err(self.create_error("Unknown statement".to_string()))
    }

    pub fn parse_program(&mut self) -> Result<Program, ParserError> {
        let mut statements = Vec::new();

        loop {
            // Skip empty lines and semicolons
            while self.peek().is_some_and(|token| {
                matches!(&token.kind, TokenKind::Newline | TokenKind::Semicolon)
            }) {
                self.advance();
            }

            // End of program
            if self
                .peek()
                .is_some_and(|token| matches!(&token.kind, TokenKind::EOF))
            {
                break;
            }

            if self.peek().is_none() {
                break;
            }

            let statement = self.parse_statement()?;

            statements.push(statement);

            let valid_end = self.peek().map_or(true, |token| {
                matches!(
                    &token.kind,
                    TokenKind::Newline | TokenKind::Semicolon | TokenKind::EOF
                )
            });

            if !valid_end {
                return Err(self.create_error("Expected end of statement".to_string()));
            }
        }

        Ok(Program { statements })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn parse(source: &str) -> Program {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();

        let mut parser = Parser::new(tokens);
        parser.parse_program().unwrap()
    }

    fn parse_error(source: &str) -> ParserError {
        let mut lexer = Lexer::new(source);
        let tokens = lexer.tokenize().unwrap();

        let mut parser = Parser::new(tokens);
        parser.parse_program().unwrap_err()
    }

    #[test]
    fn test_comparison() {
        let program = parse("let result = 10 > 5");

        assert!(matches!(
            &program.statements[0],
            Statement::VariableDeclaration {
                value: Expression::Binary {
                    operator: BinaryOperator::Greater,
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn test_boolean() {
        let program = parse("let active = true");

        assert!(matches!(
            &program.statements[0],
            Statement::VariableDeclaration {
                value: Expression::Boolean(true),
                ..
            }
        ));
    }

    #[cfg(test)]
    mod if_tests {
        use super::*;
        use crate::lexer::Lexer;
        fn parse(source: &str) -> Program {
            let mut lexer = Lexer::new(source);
            let tokens = lexer.tokenize().unwrap();

            let mut parser = Parser::new(tokens);
            parser.parse_program().unwrap()
        }

        #[test]
        fn test_if_statement() {
            let program = parse("if 10 > 5 {\nlet active = true\n}");

            assert!(matches!(
                &program.statements[0],
                Statement::If {
                    condition: Expression::Binary {
                        operator: BinaryOperator::Greater,
                        ..
                    },
                    then_branch,
                    else_branch: None,
                } if then_branch.len() == 1
            ));
        }

        #[test]
        fn test_if_else_statement() {
            let program = parse("if 10 > 5 {\nlet active = true\n} else {\nlet active = false\n}");

            assert!(matches!(
                &program.statements[0],
                Statement::If {
                    else_branch: Some(branch),
                    ..
                } if branch.len() == 1
            ));
        }
    }

    #[test]
    fn test_assignment() {
        let program = parse("var counter = 10\ncounter = 20");

        assert!(matches!(
            &program.statements[1],
            Statement::Assignment {
                name,
                value: Expression::Integer(20),
            } if name == "counter"
        ));
    }

    #[test]
    fn test_logical_and() {
        let program = parse("let result = true && false");

        assert!(matches!(
            &program.statements[0],
            Statement::VariableDeclaration {
                value: Expression::Binary {
                    operator: BinaryOperator::And,
                    ..
                },
                ..
            }
        ));
    }

    #[test]
    fn test_logical_precedence() {
        let program = parse("let result = true || false && true");

        assert!(matches!(
            &program.statements[0],
            Statement::VariableDeclaration {
                value: Expression::Binary {
                    operator: BinaryOperator::Or,
                    right,
                    ..
                },
                ..
            } if matches!(
                right.as_ref(),
                Expression::Binary {
                    operator: BinaryOperator::And,
                    ..
                }
            )
        ));
    }

    #[test]
    fn test_while_statement() {
        let program = parse("while counter < 10 {\ncounter = counter + 1\n}");

        assert!(matches!(
            &program.statements[0],
            Statement::While {
                condition: Expression::Binary {
                    operator: BinaryOperator::Less,
                    ..
                },
                body,
            } if body.len() == 1
        ));
    }

    #[test]
    fn test_for_statement() {
        let program = parse("for i in 0..10 {\ncounter = counter + 1\n}");

        assert!(matches!(
            &program.statements[0],
            Statement::For {
                variable,
                start: Expression::Integer(0),
                end: Expression::Integer(10),
                body,
            } if variable == "i" && body.len() == 1
        ));
    }

    #[test]
    fn test_error_position_unexpected_token() {
        let error = parse_error("let x = )");

        assert_eq!(error.line, 1);
        assert_eq!(error.column, 9);
    }

    #[test]
    fn test_error_position_missing_closing_parenthesis() {
        let error = parse_error("let x = (1");

        assert_eq!(error.message, "Expected ')' after expression");
        assert_eq!(error.line, 1);
        assert_eq!(error.column, 11);
    }

    #[test]
    fn test_error_position_missing_expression() {
        let error = parse_error("let x = 1 +");

        assert_eq!(error.line, 1);
        assert_eq!(error.column, 12);
    }

    #[test]
    fn test_error_position_missing_closing_brace() {
        let error = parse_error("if true {\nlet x = 10");

        assert_eq!(error.message, "Expected '}' to close block");
        assert_eq!(error.line, 2);
        assert_eq!(error.column, 11);
    }
}
