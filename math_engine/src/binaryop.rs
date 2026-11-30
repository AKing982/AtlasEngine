#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOp<T>{
    Addition,
    Subtraction,
    Multiplication,
    ModularAddition(T),
    ModularMultiplication(T),
    Composition,
}