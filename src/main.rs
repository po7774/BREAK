use break_lang::lexer::Lexer;
use break_lang::parser::Parser;
use break_lang::semantic::SemanticAnalyzer;

fn main() {
    let source = r#"
let a = 10 > 5
let b = 10 < 5
let c = 10 == 10
let d = 10 != 5
let e = 10 >= 10
let f = 5 <= 10
let active = true
let disabled = false
"#;

    let mut lexer = Lexer::new(source);

    let tokens = match lexer.tokenize() {
        Ok(tokens) => tokens,
        Err(error) => {
            eprintln!("Lexer error: {}", error);
            return;
        }
    };

    let mut parser = Parser::new(tokens);

    let program = match parser.parse_program() {
        Ok(program) => program,
        Err(error) => {
            eprintln!("Parser error: {}", error);
            return;
        }
    };

    let mut analyzer = SemanticAnalyzer::new();

    match analyzer.analyze_program(&program) {
        Ok(()) => {
            println!("=== BREAK ===");
            println!("Compilation successful!");
            println!();
            println!("=== AST ===");
            println!("{:#?}", program);
        }
        Err(error) => {
            eprintln!("Semantic error: {}", error);
        }
    }
}
