use crate::ast_expr::AstExpr;
use crate::ast_stmt::AstStmt;
use crate::complex::Complex;
use crate::environment::Environment;
use crate::literal::Literal;
use crate::matrix::Matrix;
use crate::runtime_error::RuntimeError;
use crate::token::Token;
use crate::token_type::TokenType;
use crate::value::Value;
use crate::vector::Vector;

pub struct Interpreter{
    variable_map: Environment
}

impl Interpreter {

    pub fn new() -> Self {
        Self {
            variable_map: Environment::new(),
        }
    }

    pub fn evaluate(&mut self, expr: &AstExpr) -> Result<Value, RuntimeError>{
        match expr {
            AstExpr::Literal {value} => {
                match value {
                    Literal::Number(n) => Ok(Value::Number(*n)),
                    Literal::String(s) => Ok(Value::String(s.clone())),
                    Literal::Boolean(b) => Ok(Value::Boolean(*b)),
                    Literal::Nil() => Ok(Value::Nil),
                    Literal::Complex(n) => Ok(Value::Complex(n.clone()))
                }
            }
            AstExpr::Grouping {expression} => {
                self.evaluate(expression)
            }
            AstExpr::Unary {operator, right} => {
                let right = self.evaluate(right)?;
                match operator.token_type {
                    TokenType::Minus => {
                        self.check_number_operand(operator, &right)?;
                        if let Value::Number(number) = right {
                            Ok(Value::Number(-number))
                        }else{
                            unreachable!()
                        }
                    }
                    _ => todo!(),
                }
            }
            AstExpr::Binary {left, operator, right} => {
                let left = self.evaluate(left)?;
                let right = self.evaluate(right)?;
                match operator.token_type {
                    TokenType::Minus => {
                        self.check_number_operands(operator, &left, &right);
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right) {
                            Ok(Value::Number(*left_num - *right_num))
                        } else if let (Value::Complex(left_complex), Value::Complex(right_complex)) = (&left, &right) {
                            Ok(Value::Complex(left_complex.subtract(right_complex)))
                        } else if let (Value::Vector(left_vector), Value::Vector(right_vector)) = (&left, &right) {
                            Ok(Value::Vector(left_vector.difference(right_vector)))
                        } else if let (Value::Matrix(left_matrix), Value::Matrix(right_matrix)) = (&left, &right) {
                            Ok(Value::Matrix(left_matrix.subtract(right_matrix)))
                        }
                        else{
                            Err(RuntimeError::new(
                                operator,
                                "Operands must be two numbers or two complex numbers",
                            ))
                        }
                    }
                    TokenType::Slash => {
                        self.check_number_operands(operator, &left, &right)?;;
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right){
                            Ok(Value::Number(*left_num / *right_num))
                        }else{
                            unreachable!()
                        }
                    },
                    TokenType::Star => {
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right) {
                            Ok(Value::Number(*left_num * *right_num))
                        }else if let (Value::Complex(left_complex), Value::Complex(right_complex)) = (&left, &right){
                            Ok(Value::Complex(left_complex.multiply(right_complex)))
                        }else if let (Value::Vector(left_vector), Value::Number(right_scalar)) = (&left, &right){
                            Ok(Value::Vector(left_vector.scalar_multiply(*right_scalar)))
                        }else if let (Value::Number(left_num), Value::Vector(right_vector)) = (&left, &right){
                            Ok(Value::Vector(right_vector.scalar_multiply(*left_num)))
                        }else if let (Value::Matrix(left_matrix), Value::Matrix(right_matrix)) = (&left, &right){
                            Ok(Value::Matrix(left_matrix.multiply(right_matrix)))
                        }
                        else{
                            Err(RuntimeError::new(
                                operator,
                                "Operands must be two numbers or two complex numbers",
                            ))
                        }
                    }
                    TokenType::Plus => {
                        match (&left, &right) {
                            (Value::Number(left_num), Value::Number(right_num)) => {
                                Ok(Value::Number(left_num + right_num))
                            }
                            (Value::String(left_str), Value::String(right_str)) => {
                                Ok(Value::String(left_str.clone() + right_str))
                            }
                            (Value::Complex(left_complex), Value::Complex(right_complex)) => {
                                Ok(Value::Complex(Complex::add(left_complex, right_complex)))
                            }
                            (Value::Vector(left_vec), Value::Vector(right_vec)) => {
                                Ok(Value::Vector(Vector::add(left_vec, right_vec)))
                            }
                            (Value::Matrix(left_matrix), Value::Matrix(right_matrix)) => {
                                Ok(Value::Matrix(Matrix::add(left_matrix, right_matrix)))
                            }
                            _ => {
                                todo!()
                            }
                        }
                    }
                    TokenType::Caret => {
                        self.check_number_operands(operator, &left, &right);
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right) {
                            Ok(Value::Number(left_num.powf(*right_num)))
                        }
                        else{
                            unreachable!()
                        }
                    }
                    TokenType::Greater => {
                        self.check_number_operands(operator, &left, &right);
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right) {
                            Ok(Value::Boolean(*left_num > *right_num))
                        } else {
                            unreachable!()
                        }
                    }
                    TokenType::GreaterEqual => {
                        self.check_number_operands(operator, &left, &right);
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right) {
                            Ok(Value::Boolean(*left_num >= *right_num))
                        } else {
                            unreachable!()
                        }
                    }
                    TokenType::Less => {
                        self.check_number_operands(operator, &left, &right);
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right) {
                            Ok(Value::Boolean(*left_num < *right_num))
                        } else {
                            unreachable!()
                        }
                    }
                    TokenType::LessEqual => {
                        self.check_number_operands(operator, &left, &right);
                        if let (Value::Number(left_num), Value::Number(right_num)) = (&left, &right) {
                            Ok(Value::Boolean(*left_num <= *right_num))
                        } else {
                            unreachable!()
                        }
                    }
                    TokenType::BangEqual => {
                        Ok(Value::Boolean(!self.is_equal(&left, &right)))
                    }
                    TokenType::EqualEqual => {
                        Ok(Value::Boolean(self.is_equal(&left, &right)))
                    }
                    _ => {
                        Ok(Value::Nil)
                    }
                }
            }
            AstExpr::Variable {name} => {
                let name_str: &str = &name.lexeme;
                let value = self.variable_map
                    .get(name_str)
                    .ok_or(RuntimeError::new(
                        name,
                        "Undefined variable",
                    ))?;
                Ok(value.clone())
            }
            AstExpr::Function {name} => {
                Err(RuntimeError::new(
                    name,
                    "Built in function must be called",
                ))
            }
            AstExpr::Call {callee, arguments} => {
                match callee.as_ref(){
                    AstExpr::Function {name} => {
                        match name.token_type {
                            TokenType::Exp => {
                                let argument = self.evaluate_number(&arguments[0], name)?;
                                Ok(Value::Number(argument.exp()))
                            }
                            TokenType::Sin => {
                                let argument = self.evaluate_number(&arguments[0], name)?;
                                Ok(Value::Number(argument.sin()))
                            }
                            TokenType::Cos => {
                                let argument = self.evaluate_number(&arguments[0], name)?;
                                Ok(Value::Number(argument.cos()))
                            }
                            TokenType::Tan => {
                                let argument = self.evaluate_number(&arguments[0], name)?;
                                Ok(Value::Number(argument.tan()))
                            }
                            TokenType::Ln => {
                                let argument = self.evaluate_number(&arguments[0], name)?;
                                Ok(Value::Number(argument.ln()))
                            }
                            TokenType::Log => {
                                let argument = self.evaluate_number(&arguments[0], name)?;
                                Ok(Value::Number(argument.log10()))
                            }
                            TokenType::Sqrt => {
                                let argument = self.evaluate_number(&arguments[0], name)?;
                                Ok(Value::Number(argument.sqrt()))
                            }
                            TokenType::Limit => {
                                if arguments.len() != 3 {
                                    return Err(RuntimeError::new(
                                        name,
                                        "Expected three arguments",
                                    ));
                                }

                                // Keep the expression as an AST.
                                let arg_expr = &arguments[0];

                                // Extract the variable name.
                                let variable_name = match &arguments[1] {
                                    AstExpr::Variable { name } => name.lexeme.clone(),
                                    _ => {
                                        return Err(RuntimeError::new(
                                            name,
                                            "Second argument must be a variable",
                                        ));
                                    }
                                };

                                // Evaluate the approach value.
                                let arg_lim = self.evaluate(&arguments[2])?;
                                // Save the previous value.
                                let previous_var = self.variable_map.get(&variable_name).cloned();
                                // Temporarily define the variable.
                                self.variable_map.define(variable_name.clone(), arg_lim);
                                // Evaluate the expression.
                                let result = self.evaluate(arg_expr);
                                // Restore the environment.
                                match previous_var {
                                    Some(value) => {
                                        self.variable_map.assign(&variable_name, value);
                                    }
                                    None => {
                                        self.variable_map.remove(&variable_name);
                                    }
                                }
                                result
                            }
                            TokenType::Conjugate => {
                                if arguments.len() != 1 {
                                    return Err(RuntimeError::new(
                                        name,
                                        "Expected one argument",
                                    ));
                                }
                                let argument = self.evaluate(&arguments[0])?;
                                match argument {
                                    Value::Complex(c) => {
                                        Ok(Value::Complex(c.conjugate()))
                                    }
                                    _ => {
                                        Err(RuntimeError::new(
                                            name,
                                            "Argument must be a complex number",
                                        ))
                                    }
                                }
                            }
                            TokenType::Complex => {
                                if arguments.len() != 2 {
                                    return Err(RuntimeError::new(
                                        name,
                                        "expected two arguments",
                                    ));
                                }
                                let arg1 = self.evaluate(&arguments[0])?;
                                let arg2 = self.evaluate(&arguments[1])?;
                                let arg1_val = match arg1 {
                                    Value::Number(n) => n,
                                    _ => {
                                        return Err(RuntimeError::new(
                                            name,
                                            "First argument must be a number",
                                        ));
                                    }
                                };
                                let arg2_val = match arg2 {
                                    Value::Number(n) => n,
                                    _ => {
                                        return Err(RuntimeError::new(
                                            name,
                                            "First argument must be a number",
                                        ));
                                    }
                                };
                                Ok(Value::Complex(Complex::new(arg1_val, arg2_val)))
                            }
                            TokenType::Vector => {
                                if arguments.len() < 2 {
                                    return Err(RuntimeError::new(name,
                                    "Expected minimum 2 arguments"))
                                }
                                let mut components: Vec<f64> = Vec::new();
                                for i in 0..arguments.len(){
                                    let value = self.evaluate(&arguments[i])?;
                                    let number = match value {
                                        Value::Number(n) => n,
                                        _ => {
                                            return Err(RuntimeError::new(
                                                name,
                                                "Vector components must be numbers",
                                            ));
                                        }
                                    };
                                    components.push(number);
                                }
                                Ok(Value::Vector(Vector::new(components)))
                            }
                            TokenType::Matrix => {
                                if arguments.is_empty() {
                                    return Err(RuntimeError::new(
                                        name,
                                        "Expected at least one matrix row",
                                    ));
                                }

                                let rows = arguments.len();
                                let mut cols = 0;
                                let mut matrix: Vec<f64> = Vec::new();

                                for argument in arguments.iter() {
                                    match argument {
                                        AstExpr::List { elements } => {
                                            if elements.is_empty() {
                                                return Err(RuntimeError::new(
                                                    name,
                                                    "Matrix rows cannot be empty",
                                                ));
                                            }

                                            if cols == 0 {
                                                cols = elements.len();
                                            } else if cols != elements.len() {
                                                return Err(RuntimeError::new(
                                                    name,
                                                    "Matrix rows must have equal lengths",
                                                ));
                                            }

                                            for element in elements.iter() {
                                                let value = self.evaluate(element)?;

                                                let number: f64 = match value {
                                                    Value::Number(n)
                                                    if n.is_finite()
                                                        && n >= 0.0
                                                        && n.fract() == 0.0
                                                        && n < 2.0_f64.powi(usize::BITS as i32) =>
                                                        {
                                                            n as usize as f64
                                                        }
                                                    _ => {
                                                        return Err(RuntimeError::new(
                                                            name,
                                                            "Matrix components must be nonnegative integers within usize range",
                                                        ));
                                                    }
                                                };

                                                matrix.push(number);
                                            }
                                        }
                                        _ => {
                                            return Err(RuntimeError::new(
                                                name,
                                                "Matrix arguments must be lists",
                                            ));
                                        }
                                    }
                                }

                                let result = Matrix::from_rows(matrix, rows, cols)
                                    .map_err(|message| RuntimeError::new(name, &message))?;

                                Ok(Value::Matrix(result))
                            }
                            TokenType::Norm => {
                                if arguments.len() != 1 {
                                    return Err(RuntimeError::new(
                                        name,
                                        "Expected one vector argument",
                                    ))
                                }
                                let argument = self.evaluate(&arguments[0])?;
                                let vector = match argument {
                                    Value::Vector(v) => v,
                                    _ => {
                                        return Err(RuntimeError::new(
                                            name,
                                            "Norm result must be a number",
                                        ));
                                    }
                                };
                                Ok(Value::Number(vector.norm()))
                            }
                            TokenType::Dimension => {
                                if arguments.len() != 1 {
                                    return Err(RuntimeError::new(
                                        name,
                                        "Expected exactly one argument",
                                    ));
                                }

                                let arg1 = self.evaluate(&arguments[0])?;

                                match arg1 {
                                    Value::Vector(v) => {
                                        Ok(Value::Number(v.dimension() as f64))
                                    }

                                    Value::Matrix(m) => {
                                        let (rows, cols) = m.size();

                                        Ok(Value::Vector(Vector::new(vec![
                                            rows as f64,
                                            cols as f64,
                                        ])))
                                    }

                                    _ => {
                                        Err(RuntimeError::new(
                                            name,
                                            "Dimension argument must be a vector or matrix",
                                        ))
                                    }
                                }
                            }
                            TokenType::DotProduct => {
                                if arguments.len() != 2 {
                                    return Err(RuntimeError::new(
                                        name,
                                        "Expected two vector arguments",
                                    ));
                                }
                                let left = self.evaluate(&arguments[0])?;
                                let right = self.evaluate(&arguments[1])?;
                                let (v1, v2) = match (left, right){
                                    (Value::Vector(v1), Value::Vector(v2)) => {
                                        (v1, v2)
                                    }
                                    _ => {
                                        return Err(RuntimeError::new(
                                            name,
                                            "Both arguments must be vectors",
                                        ));
                                    }
                                };
                                if v1.dimension() != v2.dimension() {
                                    return Err(RuntimeError::new(
                                        name,
                                        "Vector dimensions do not match",
                                    ));
                                }
                                Ok(Value::Number(v1.dot(&v2)))
                            }
                            _ => {
                                Err(RuntimeError::new(
                                    name,
                                    "Unknown built-in function",
                                ))
                            }
                        }
                    }
                    _ => {
                        unreachable!()
                    }
                }
            }
            AstExpr::Assign {name, value} => {
                let name_str: &str = name.lexeme.as_str();
                let val = self.evaluate(value)?;
                let assigned = self.variable_map.assign(name_str, val.clone());
                if assigned {
                    Ok(val)
                }else {
                    Err(RuntimeError::new(name,
                    "Unable to assign variable to value"))
                }
            }
            _ => {
                unreachable!()
            }
        }
    }

    pub(crate) fn interpret(&mut self, statement: &AstStmt) {
        match statement {
            AstStmt::Expression { expression } => {
                match self.evaluate(expression) {
                    Ok(value) => println!("{}", self.stringify(&value)),
                    Err(error) => eprintln!("{:?}", error),
                }
            }

            AstStmt::Var { name, initializer } => {
                let value = match initializer {
                    Some(expression) => self.evaluate(expression),
                    None => Ok(Value::Nil),
                };

                match value {
                    Ok(value) => {
                        self.variable_map.define(name.lexeme.to_string(), value);
                    }
                    Err(error) => {
                        eprintln!("{:?}", error);
                    }
                }
            }
        }
    }

    fn stringify(&self, value: &Value) -> String {
        match value {
            Value::Nil => String::from("nil"),
            Value::Boolean(b) => b.to_string(),
            Value::Integer(n) => n.to_string(),
            Value::Number(n) => {
                let mut text = n.to_string();
                if text.ends_with(".0") {
                    text.truncate(text.len() - 2);
                }

                text
            }
            Value::Complex(c) => {
                let real = c.real();
                let imaginary = c.imaginary();
                if imaginary < 0.0 {
                    format!("{} - {}i", real, imaginary.abs())
                }else{
                    format!("{} + {}i", real, imaginary)
                }
            }
            Value::String(s) => s.clone(),
            Value::Vector(c) => {
                let components = c.components()
                    .iter()
                    .map(|value| value.to_string())
                    .collect::<Vec<String>>()
                    .join(", ");
                format!("({})", components)
            }
            Value::Matrix(m) => {
                let rows = m.rows();
                let cols = m.cols();

                let mut builder = String::from("[");
                for i in 0..rows {
                    builder.push('[');
                    for j in 0..cols {
                        builder.push_str(&m.get(i, j).to_string());

                        if j < cols - 1 {
                            builder.push_str(", ");
                        }
                    }
                    builder.push(']');

                    if i < rows - 1 {
                        builder.push_str(",\n ");
                    }
                }

                builder.push(']');
                builder
            }
        }
    }

    fn check_number_operand(&self, operator: &Token, operand: &Value) -> Result<(), RuntimeError>{
        if matches!(operand, Value::Number(_)){
            return Ok(())
        }
        Err(RuntimeError::new(
            operator,
            "Operand must be a number.",
        ))
    }

    fn check_number_operands(&self, operator: &Token, operand1: &Value, operand2: &Value) -> Result<(), RuntimeError>{
        if matches!(operand1, Value::Number(_)) && matches!(operand2, Value::Number(_)){
            return Ok(())
        }
        Err(RuntimeError::new(
            operator,
            "Operands must be numbers.",
        ))
    }

    fn evaluate_number(&mut self, expr: &AstExpr, name: &Token) -> Result<f64, RuntimeError> {
        match self.evaluate(expr)? {
            Value::Number(n) => Ok(n),
            _ => Err(RuntimeError::new(
                name,
                "Argument must be a number",
            )),
        }
    }

    fn is_equal(&self, a: &Value, b: &Value) -> bool {
        a == b
    }
}