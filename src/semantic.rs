use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub enum VariableType {
    Integer,
    Float,
    Boolean,
    String,
}

#[derive(Debug, Clone)]
struct VariableInfo {
    variable_type: VariableType,
    mutable: bool,
}

pub struct SemanticAnalyzer {
    scopes: Vec<HashMap<String, VariableInfo>>,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    fn declare_variable(
        &mut self,
        name: String,
        variable_type: VariableType,
        mutable: bool,
    ) -> Result<(), String> {
        let current_scope = self.scopes.last_mut().unwrap();

        if current_scope.contains_key(&name) {
            return Err(format!("Variable '{}' is already declared", name));
        }

        current_scope.insert(
            name,
            VariableInfo {
                variable_type,
                mutable,
            },
        );

        Ok(())
    }

    fn find_variable(&self, name: &str) -> Option<&VariableInfo> {
        self.scopes.iter().rev().find_map(|scope| scope.get(name))
    }

    fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn exit_scope(&mut self) {
        self.scopes.pop();
    }

    fn check_assignment(&self, name: &str) -> Result<(), String> {
        let variable = self
            .find_variable(name)
            .ok_or(format!("Variable '{}' is not declared", name))?;

        if !variable.mutable {
            return Err(format!("Cannot assign to immutable variable '{}'", name));
        }

        Ok(())
    }

    fn is_numeric_type(variable_type: &VariableType) -> bool {
        matches!(variable_type, VariableType::Integer | VariableType::Float)
    }

    fn infer_type(&self, expression: &crate::ast::Expression) -> Result<VariableType, String> {
        use crate::ast::{BinaryOperator, Expression};

        match expression {
            Expression::Integer(_) => Ok(VariableType::Integer),
            Expression::Float(_) => Ok(VariableType::Float),
            Expression::Boolean(_) => Ok(VariableType::Boolean),
            Expression::String(_) => Ok(VariableType::String),

            Expression::Identifier(name) => {
                let variable = self
                    .find_variable(name)
                    .ok_or(format!("Variable '{}' is not declared", name))?;

                Ok(variable.variable_type.clone())
            }

            Expression::Unary { operand, .. } => {
                let operand_type = self.infer_type(operand)?;

                match operand_type {
                    VariableType::Integer | VariableType::Float => Ok(operand_type),
                    _ => Err("Unary negation requires a numeric operand".to_string()),
                }
            }

            Expression::Binary {
                left,
                operator,
                right,
            } => {
                let left_type = self.infer_type(left)?;
                let right_type = self.infer_type(right)?;

                match operator {
                    BinaryOperator::And | BinaryOperator::Or => {
                        if left_type == VariableType::Boolean && right_type == VariableType::Boolean
                        {
                            Ok(VariableType::Boolean)
                        } else {
                            Err("Logical operators require Boolean operands".to_string())
                        }
                    }

                    BinaryOperator::Equal | BinaryOperator::NotEqual => {
                        match (&left_type, &right_type) {
                            (VariableType::Integer, VariableType::Integer)
                            | (VariableType::Float, VariableType::Float)
                            | (VariableType::Boolean, VariableType::Boolean)
                            | (VariableType::String, VariableType::String)
                            | (VariableType::Integer, VariableType::Float)
                            | (VariableType::Float, VariableType::Integer) => {
                                Ok(VariableType::Boolean)
                            }
                            _ => Err("Cannot compare values of different types".to_string()),
                        }
                    }

                    BinaryOperator::Less
                    | BinaryOperator::LessEqual
                    | BinaryOperator::Greater
                    | BinaryOperator::GreaterEqual => {
                        if Self::is_numeric_type(&left_type) && Self::is_numeric_type(&right_type) {
                            Ok(VariableType::Boolean)
                        } else {
                            Err("Ordering comparisons require numeric operands".to_string())
                        }
                    }

                    _ => match (&left_type, &right_type) {
                        (VariableType::Integer, VariableType::Integer) => Ok(VariableType::Integer),

                        (VariableType::Float, VariableType::Float)
                        | (VariableType::Integer, VariableType::Float)
                        | (VariableType::Float, VariableType::Integer) => Ok(VariableType::Float),

                        _ => Err("Arithmetic operators require numeric operands".to_string()),
                    },
                }
            }
        }
    }

    fn analyze_statement(&mut self, statement: &crate::ast::Statement) -> Result<(), String> {
        use crate::ast::Statement;

        match statement {
            Statement::VariableDeclaration {
                name,
                mutable,
                value,
            } => {
                let variable_type = self.infer_type(value)?;

                self.declare_variable(name.clone(), variable_type, *mutable)?;
            }

            Statement::Assignment { name, value } => {
                self.check_assignment(name)?;

                let assigned_type = self.infer_type(value)?;
                let variable = self
                    .find_variable(name)
                    .ok_or(format!("Variable '{}' is not declared", name))?;

                if variable.variable_type != assigned_type {
                    return Err(format!("Type mismatch when assigning to '{}'", name));
                }
            }

            Statement::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let condition_type = self.infer_type(condition)?;

                if condition_type != VariableType::Boolean {
                    return Err("If condition must be Boolean".to_string());
                }

                self.enter_scope();

                let then_result: Result<(), String> = (|| {
                    for statement in then_branch {
                        self.analyze_statement(statement)?;
                    }
                    Ok(())
                })();

                self.exit_scope();
                then_result?;

                if let Some(branch) = else_branch {
                    self.enter_scope();

                    let else_result: Result<(), String> = (|| {
                        for statement in branch {
                            self.analyze_statement(statement)?;
                        }
                        Ok(())
                    })();

                    self.exit_scope();
                    else_result?;
                }
            }

            Statement::While { condition, body } => {
                let condition_type = self.infer_type(condition)?;

                if condition_type != VariableType::Boolean {
                    return Err("While condition must be Boolean".to_string());
                }

                self.enter_scope();

                let body_result: Result<(), String> = (|| {
                    for statement in body {
                        self.analyze_statement(statement)?;
                    }
                    Ok(())
                })();

                self.exit_scope();
                body_result?;
            }

            Statement::For {
                variable,
                start,
                end,
                body,
            } => {
                let start_type = self.infer_type(start)?;
                let end_type = self.infer_type(end)?;

                if start_type != VariableType::Integer || end_type != VariableType::Integer {
                    return Err("For range bounds must be Integer".to_string());
                }

                self.enter_scope();

                let body_result: Result<(), String> = (|| {
                    self.declare_variable(variable.clone(), VariableType::Integer, false)?;

                    for statement in body {
                        self.analyze_statement(statement)?;
                    }

                    Ok(())
                })();

                self.exit_scope();
                body_result?;
            }
        }

        Ok(())
    }

    pub fn analyze_program(&mut self, program: &crate::ast::Program) -> Result<(), String> {
        for statement in &program.statements {
            self.analyze_statement(statement)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{Expression, Program, Statement};

    #[test]
    fn test_immutable_assignment() {
        let program = Program {
            statements: vec![
                Statement::VariableDeclaration {
                    name: "x".to_string(),
                    mutable: false,
                    value: Expression::Integer(10),
                },
                Statement::Assignment {
                    name: "x".to_string(),
                    value: Expression::Integer(20),
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_mutable_assignment() {
        let program = Program {
            statements: vec![
                Statement::VariableDeclaration {
                    name: "x".to_string(),
                    mutable: true,
                    value: Expression::Integer(10),
                },
                Statement::Assignment {
                    name: "x".to_string(),
                    value: Expression::Integer(20),
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());
    }

    #[test]
    fn test_type_mismatch() {
        let program = Program {
            statements: vec![
                Statement::VariableDeclaration {
                    name: "x".to_string(),
                    mutable: true,
                    value: Expression::Integer(10),
                },
                Statement::Assignment {
                    name: "x".to_string(),
                    value: Expression::String("hello".to_string()),
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_undeclared_variable() {
        let program = Program {
            statements: vec![Statement::Assignment {
                name: "x".to_string(),
                value: Expression::Integer(10),
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_variable_scope() {
        let program = Program {
            statements: vec![
                Statement::If {
                    condition: Expression::Boolean(true),
                    then_branch: vec![Statement::VariableDeclaration {
                        name: "secret".to_string(),
                        mutable: true,
                        value: Expression::Integer(42),
                    }],
                    else_branch: None,
                },
                Statement::Assignment {
                    name: "secret".to_string(),
                    value: Expression::Integer(10),
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_outer_variable_access() {
        let program = Program {
            statements: vec![
                Statement::VariableDeclaration {
                    name: "counter".to_string(),
                    mutable: true,
                    value: Expression::Integer(10),
                },
                Statement::If {
                    condition: Expression::Boolean(true),
                    then_branch: vec![Statement::Assignment {
                        name: "counter".to_string(),
                        value: Expression::Integer(20),
                    }],
                    else_branch: None,
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());
    }

    #[test]
    fn test_if_else_scope_isolation() {
        let program = Program {
            statements: vec![Statement::If {
                condition: Expression::Boolean(true),
                then_branch: vec![Statement::VariableDeclaration {
                    name: "secret".to_string(),
                    mutable: true,
                    value: Expression::Integer(42),
                }],
                else_branch: Some(vec![Statement::Assignment {
                    name: "secret".to_string(),
                    value: Expression::Integer(10),
                }]),
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_unary_negation_number() {
        let program = Program {
            statements: vec![Statement::VariableDeclaration {
                name: "value".to_string(),
                mutable: false,
                value: Expression::Unary {
                    operator: crate::ast::UnaryOperator::Negate,
                    operand: Box::new(Expression::Integer(42)),
                },
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());
    }

    #[test]
    fn test_unary_negation_boolean() {
        let program = Program {
            statements: vec![Statement::VariableDeclaration {
                name: "value".to_string(),
                mutable: false,
                value: Expression::Unary {
                    operator: crate::ast::UnaryOperator::Negate,
                    operand: Box::new(Expression::Boolean(true)),
                },
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_boolean_arithmetic_rejected() {
        let program = Program {
            statements: vec![Statement::VariableDeclaration {
                name: "value".to_string(),
                mutable: false,
                value: Expression::Binary {
                    left: Box::new(Expression::Boolean(true)),
                    operator: crate::ast::BinaryOperator::Add,
                    right: Box::new(Expression::Boolean(false)),
                },
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_integer_arithmetic_allowed() {
        let program = Program {
            statements: vec![Statement::VariableDeclaration {
                name: "value".to_string(),
                mutable: false,
                value: Expression::Binary {
                    left: Box::new(Expression::Integer(10)),
                    operator: crate::ast::BinaryOperator::Add,
                    right: Box::new(Expression::Integer(20)),
                },
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());
    }

    #[test]
    fn test_comparison_different_types_rejected() {
        let program = Program {
            statements: vec![Statement::VariableDeclaration {
                name: "result".to_string(),
                mutable: false,
                value: Expression::Binary {
                    left: Box::new(Expression::Integer(10)),
                    operator: crate::ast::BinaryOperator::Equal,
                    right: Box::new(Expression::String("hello".to_string())),
                },
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_numeric_comparison_allowed() {
        let program = Program {
            statements: vec![Statement::VariableDeclaration {
                name: "result".to_string(),
                mutable: false,
                value: Expression::Binary {
                    left: Box::new(Expression::Integer(10)),
                    operator: crate::ast::BinaryOperator::Less,
                    right: Box::new(Expression::Integer(20)),
                },
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());
    }

    #[test]
    fn test_mixed_numeric_arithmetic() {
        let program = Program {
            statements: vec![Statement::VariableDeclaration {
                name: "result".to_string(),
                mutable: false,
                value: Expression::Binary {
                    left: Box::new(Expression::Integer(10)),
                    operator: crate::ast::BinaryOperator::Add,
                    right: Box::new(Expression::Float(5.5)),
                },
            }],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());

        assert_eq!(
            analyzer.infer_type(&crate::ast::Expression::Binary {
                left: Box::new(crate::ast::Expression::Integer(10)),
                operator: crate::ast::BinaryOperator::Add,
                right: Box::new(crate::ast::Expression::Float(5.5)),
            }),
            Ok(VariableType::Float)
        );
    }

    #[test]
    fn test_mixed_numeric_comparison() {
        let expression = Expression::Binary {
            left: Box::new(Expression::Integer(10)),
            operator: crate::ast::BinaryOperator::Less,
            right: Box::new(Expression::Float(5.5)),
        };

        let analyzer = SemanticAnalyzer::new();

        assert_eq!(analyzer.infer_type(&expression), Ok(VariableType::Boolean));
    }

    #[test]
    fn test_mixed_numeric_equality() {
        let expression = Expression::Binary {
            left: Box::new(Expression::Integer(10)),
            operator: crate::ast::BinaryOperator::Equal,
            right: Box::new(Expression::Float(10.0)),
        };

        let analyzer = SemanticAnalyzer::new();

        assert_eq!(analyzer.infer_type(&expression), Ok(VariableType::Boolean));
    }

    #[test]
    fn test_logical_and_allowed() {
        let expression = Expression::Binary {
            left: Box::new(Expression::Boolean(true)),
            operator: crate::ast::BinaryOperator::And,
            right: Box::new(Expression::Boolean(false)),
        };

        let analyzer = SemanticAnalyzer::new();

        assert_eq!(analyzer.infer_type(&expression), Ok(VariableType::Boolean));
    }

    #[test]
    fn test_logical_or_allowed() {
        let expression = Expression::Binary {
            left: Box::new(Expression::Boolean(true)),
            operator: crate::ast::BinaryOperator::Or,
            right: Box::new(Expression::Boolean(false)),
        };

        let analyzer = SemanticAnalyzer::new();

        assert_eq!(analyzer.infer_type(&expression), Ok(VariableType::Boolean));
    }

    #[test]
    fn test_logical_operator_rejects_non_boolean() {
        let expression = Expression::Binary {
            left: Box::new(Expression::Integer(10)),
            operator: crate::ast::BinaryOperator::And,
            right: Box::new(Expression::Boolean(true)),
        };

        let analyzer = SemanticAnalyzer::new();

        assert!(analyzer.infer_type(&expression).is_err());
    }

    #[cfg(test)]
    mod while_tests {
        use super::*;
        use crate::ast::{Expression, Program, Statement};

        #[test]
        fn test_while_boolean_condition_allowed() {
            let program = Program {
                statements: vec![Statement::While {
                    condition: Expression::Boolean(true),
                    body: vec![],
                }],
            };

            let mut analyzer = SemanticAnalyzer::new();

            assert!(analyzer.analyze_program(&program).is_ok());
        }

        #[test]
        fn test_while_non_boolean_condition_rejected() {
            let program = Program {
                statements: vec![Statement::While {
                    condition: Expression::Integer(10),
                    body: vec![],
                }],
            };

            let mut analyzer = SemanticAnalyzer::new();

            assert!(analyzer.analyze_program(&program).is_err());
        }

        #[test]
        fn test_while_scope_isolation() {
            let program = Program {
                statements: vec![
                    Statement::While {
                        condition: Expression::Boolean(true),
                        body: vec![Statement::VariableDeclaration {
                            name: "inner".to_string(),
                            mutable: false,
                            value: Expression::Integer(10),
                        }],
                    },
                    Statement::VariableDeclaration {
                        name: "outer".to_string(),
                        mutable: false,
                        value: Expression::Identifier("inner".to_string()),
                    },
                ],
            };

            let mut analyzer = SemanticAnalyzer::new();

            assert!(analyzer.analyze_program(&program).is_err());
        }
    }

    #[test]
    fn test_while_outer_variable_access() {
        let program = Program {
            statements: vec![
                Statement::VariableDeclaration {
                    name: "counter".to_string(),
                    mutable: true,
                    value: Expression::Integer(0),
                },
                Statement::While {
                    condition: Expression::Boolean(true),
                    body: vec![Statement::Assignment {
                        name: "counter".to_string(),
                        value: Expression::Integer(10),
                    }],
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());
    }

    #[cfg(test)]
    mod for_tests {
        use super::*;
        use crate::ast::{Expression, Program, Statement};

        #[test]
        fn test_for_integer_range_allowed() {
            let program = Program {
                statements: vec![Statement::For {
                    variable: "i".to_string(),
                    start: Expression::Integer(0),
                    end: Expression::Integer(10),
                    body: vec![],
                }],
            };

            let mut analyzer = SemanticAnalyzer::new();

            assert!(analyzer.analyze_program(&program).is_ok());
        }

        #[test]
        fn test_for_float_range_rejected() {
            let program = Program {
                statements: vec![Statement::For {
                    variable: "i".to_string(),
                    start: Expression::Integer(0),
                    end: Expression::Float(10.5),
                    body: vec![],
                }],
            };

            let mut analyzer = SemanticAnalyzer::new();

            assert!(analyzer.analyze_program(&program).is_err());
        }

        #[test]
        fn test_for_scope_isolation() {
            let program = Program {
                statements: vec![
                    Statement::For {
                        variable: "i".to_string(),
                        start: Expression::Integer(0),
                        end: Expression::Integer(10),
                        body: vec![],
                    },
                    Statement::VariableDeclaration {
                        name: "result".to_string(),
                        mutable: false,
                        value: Expression::Identifier("i".to_string()),
                    },
                ],
            };

            let mut analyzer = SemanticAnalyzer::new();

            assert!(analyzer.analyze_program(&program).is_err());
        }
    }

    #[test]
    fn test_duplicate_variable_declaration_rejected() {
        let program = Program {
            statements: vec![
                Statement::VariableDeclaration {
                    name: "age".to_string(),
                    mutable: false,
                    value: Expression::Integer(14),
                },
                Statement::VariableDeclaration {
                    name: "age".to_string(),
                    mutable: false,
                    value: Expression::Integer(15),
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_err());
    }

    #[test]
    fn test_nested_variable_shadowing_allowed() {
        let program = Program {
            statements: vec![
                Statement::VariableDeclaration {
                    name: "age".to_string(),
                    mutable: false,
                    value: Expression::Integer(14),
                },
                Statement::If {
                    condition: Expression::Boolean(true),
                    then_branch: vec![Statement::VariableDeclaration {
                        name: "age".to_string(),
                        mutable: false,
                        value: Expression::Integer(15),
                    }],
                    else_branch: None,
                },
            ],
        };

        let mut analyzer = SemanticAnalyzer::new();

        assert!(analyzer.analyze_program(&program).is_ok());
    }
}
