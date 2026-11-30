use crate::matrix::Matrix;
use crate::token_type::TokenType::Plus;
use crate::vector::Vector;

#[derive(Debug, Clone, PartialEq)]
pub struct MetricTensor {
    matrix: Matrix,
}

impl MetricTensor {

    pub fn new(matrix: Matrix) -> Self {
        MetricTensor { matrix }
    }

    pub fn dimension(&self) -> usize {
        todo!()
    }

    pub fn components(&self) -> &Matrix {
        todo!()
    }

    pub fn is_symmetric(&self) -> Option<bool> {
        None
    }

    pub fn is_nondegenerate(&self) -> Option<bool> {
        None
    }

    pub fn inner_product(&self, u: &Vector, v: &Vector) -> f64 {
        0.0
    }


}