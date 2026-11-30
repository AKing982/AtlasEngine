use std::arch::aarch64::float64x1x2_t;
use std::fmt::Debug;
use crate::vector::Vector;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    cols: usize,
    matrix: Vec<f64>,
}

impl Matrix {

    pub(crate) fn new(cols: usize, rows: usize, fill: f64) -> Self {
        Self {
            matrix: vec![fill; rows * cols],
            rows,
            cols,
        }
    }

    fn index(&self, row: usize, col: usize) -> usize {
        row * self.cols + col
    }

    pub fn components(&self) -> &[f64] {
        &self.matrix
    }

    pub fn from_rows(
        matrix: Vec<f64>,
        rows: usize,
        cols: usize,
    ) -> Result<Self, String> {
        if rows == 0 || cols == 0 {
            return Err("Matrix dimensions must be greater than zero".to_string());
        }

        if rows.checked_mul(cols) != Some(matrix.len()) {
            return Err("Matrix dimensions do not match element count".to_string());
        }

        Ok(Self {
            rows,
            cols,
            matrix,
        })
    }

    pub(crate) fn get(&self, row: usize, col: usize) -> f64 {
        assert!(row < self.rows && col < self.cols);
        self.matrix[self.index(row, col)]
    }

    pub fn rows(&self) -> usize
    {
        self.matrix.len()
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub(crate) fn size(&self) -> (usize, usize) {
        (self.rows, self.cols)
    }

    pub(crate) fn swap(&self, row: usize, col: usize, element: f64) -> Self {
        assert!(row < self.rows && col < self.cols);

        let mut modified = self.matrix.clone();
        modified[self.index(row, col)] = element;

        Self {
            matrix: modified,
            cols: self.cols,
            rows: self.rows,
        }
    }

    pub(crate) fn subtract(&self, other: &Self) -> Self {
        if self.size() != other.size(){
            panic!("Cannot perform matrix subtraction on matrices of different sizes");
        }

        let subtracted_data: Vec<f64> = self.matrix
            .iter()
            .zip(other.matrix.iter())
            .map(|(&a,&b)| a - b)
            .collect();
        Self {
            matrix: subtracted_data,
            rows: self.rows,
            cols: self.cols,
        }
    }

    pub(crate) fn add(&self, other: &Self) -> Self {
        if self.size() != other.size() {
            panic!("Cannot perform matrix addition on matrices of different sizes");
        }

        // sum each row component-wise
        let summed_rows: Vec<f64> = self.matrix
            .iter()
            .zip(other.matrix.iter())
            .map(|(&a, &b)| a + b)
            .collect();
        // reconstruct a new matrix with the new added components for each entry
        Self {
            matrix: summed_rows,
            rows: self.rows,
            cols: self.cols,
        }
    }

    pub(crate) fn trace(&self) -> f64 {
        if !self.is_square(){
            panic!("Cannot perform the trace on a non-square matrix");
        }
        (0..self.rows)
            .map(|i| self.matrix[i * self.cols + i] as f64)
            .sum()
    }

    pub(crate) fn diagonal(&self, is_left: bool) -> f64 {
        if !self.is_square() || self.rows < 2 {
            panic!("Cannot perform the diagonal on a non-square matrix");
        }
        (0..self.rows)
            .map(|i| {
                let col = if is_left {i} else {self.cols -i - 1};
                self.matrix[i * self.cols + col] as f64
            })
            .product()
    }

    pub(crate) fn determinant(&self) -> f64 {
        let rows = self.size().0;
        let cols = self.size().1;
        if rows != cols {
            panic!("Unable to perform determinant operation on non-square matrix");
        }
        if rows == 2 {
            let main_diagonal = self.diagonal(true);
            let anti_diagonal = self.diagonal(false);
            return main_diagonal - anti_diagonal;
        }
        else {
            //TODO: Write out code that uses the cofactor expansion for the general n x n case.

        }
        panic!("Determinant calculation only implemented for 2x2 matrices");
    }


    pub(crate) fn multiply(&self, other: &Self) -> Self {
        if self.cols != other.rows {
            panic!("Matrix multiplication not possible: left.cols ({}) != right.rows ({})",
            self.cols, other.rows);
        }
        let mut result: Vec<f64> = vec![0.0; self.rows * other.cols];
        for i in 0..self.rows {
            for j in 0..other.cols {
                let mut sum = 0.0;
                for k in 0..self.cols {
                    let a = self.matrix[i * self.cols + k];
                    let b = self.matrix[k * other.cols + j];
                    sum += a * b;
                }
                result[i * self.cols + j] = sum;
            }
        }
        Self {
            rows: self.rows,
            cols: other.cols,
            matrix: result,
        }
    }

    pub(crate) fn inverse(&self) -> Vec<f64> {
       if !self.is_square() {
           panic!("Unable to perform inversion of a non-square matrix");
       }
        if self.rows != 2 {
            panic!("Inverse only implemented for 2x2 matrices");
        }
        let determinant = self.determinant();
        if determinant == 0.0 {
            panic!("Determinant is zero. Matrix is singular");
        }
        let a = self.matrix[0] as f64;
        let b = self.matrix[1] as f64;
        let c = self.matrix[2] as f64;
        let d = self.matrix[3] as f64;
        vec![
            d / determinant,
            -b / determinant,
            -c / determinant,
            a / determinant,
        ]
    }

    pub(crate) fn eye(dim: usize) -> Self {
        if dim == 0 {
            panic!("The dimension must be greater than zero.");
        }
        let mut identity = vec![0.0; dim * dim];
        for i in 0..dim {
            identity[i * dim + i] = 1.0;
        }
        Self {
            rows: dim,
            cols: dim,
            matrix: identity,
        }
    }

    pub(crate) fn is_square(&self) -> bool {
        self.rows == self.cols
    }

    pub(crate) fn transpose(&self) -> Self {
        let mut result = vec![0.0; self.rows * self.cols];
        for i in 0..self.rows {
            for j in 0..self.cols {
                result[j * self.rows + i] =
                    self.matrix[i * self.cols + j];
            }
        }
        Self {
            rows: self.cols,
            cols: self.rows,
            matrix: result,
        }
    }
    
    pub(crate) fn print_size(&self) {
        println!("({}, {})", self.rows, self.cols);
    }

    pub(crate) fn print(&self) {
        print!("[");
        for i in 0..self.rows {
            print!("[");
            for j in 0..self.cols {
                print!("{}", self.matrix[i * self.cols + j]);
                if j < self.cols - 1 {
                    print!(", ");
                }
            }
            print!("]");
            if i < self.rows - 1 {
                println!(",");
            }
        }
        println!("]");
    }
}