use break_lang::lexer::Lexer;
use break_lang::parser::Parser;
use break_lang::semantic::SemanticAnalyzer;

fn compile_source(source: &str) -> Result<(), String> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().map_err(|error| error.to_string())?;

    let mut parser = Parser::new(tokens);
    let program = parser.parse_program().map_err(|error| error.to_string())?;

    let mut analyzer = SemanticAnalyzer::new();
    analyzer.analyze_program(&program)?;

    Ok(())
}

#[test]
fn test_valid_program() {
    let source = r#"
        let x = 10
        let y = 20
        let result = x + y
    "#;

    assert!(compile_source(source).is_ok());
}

#[test]
fn test_boolean_program() {
    let source = r#"
        let active = true
        let result = active && false
    "#;

    assert!(compile_source(source).is_ok());
}

#[test]
fn test_if_statement() {
    let source = r#"
        let x = 10

        if x > 5 {
            let result = true
        }
    "#;

    assert!(compile_source(source).is_ok());
}

#[test]
fn test_while_statement() {
    let source = r#"
        var x = 0

        while x < 10 {
            x = x + 1
        }
    "#;

    assert!(compile_source(source).is_ok());
}

#[test]
fn test_for_statement() {
    let source = r#"
        for i in 0..10 {
            let result = i * 2
        }
    "#;

    assert!(compile_source(source).is_ok());
}

#[test]
fn test_invalid_variable_type() {
    let source = r#"
        let x = true + 10
    "#;

    assert!(compile_source(source).is_err());
}

#[test]
fn test_undeclared_variable() {
    let source = r#"
        let result = unknown + 10
    "#;

    assert!(compile_source(source).is_err());
}

#[test]
fn test_immutable_assignment() {
    let source = r#"
        let x = 10
        x = 20
    "#;

    assert!(compile_source(source).is_err());
}

#[test]
fn test_invalid_syntax() {
    let source = r#"
        let x =
    "#;

    assert!(compile_source(source).is_err());
}

#[test]
fn test_invalid_character() {
    let source = "let x = 10 @ 5";

    assert!(compile_source(source).is_err());
}
