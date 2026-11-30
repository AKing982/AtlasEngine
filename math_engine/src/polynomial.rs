use std::intrinsics::cosf16;

#[derive(Debug, Clone, PartialEq)]
pub struct Polynomial {
    coefficients: Vec<f64>
}

impl Polynomial {
    pub fn new(coefficients: Vec<f64>) -> Self {
        Self { coefficients }
    }

    pub fn evaluate(&self, x: f64) -> f64 {

    }

    pub fn solve(&self) -> Option<Vec<Complex>> {
        todo!()
    }

    pub fn solve_linear(&self) -> Option<Vec<Complex>>
    {
        if self.degree() != Some(1){
            return None;
        }
        let b = self.coefficients[0];
        let a = self.coefficients[1];
        let sol = -b / a;
        Some(vec![Complex::new(sol, 0)])
    }

    pub fn solve_quadratic(&self) -> Option<Vec<Complex>> {
        let solution: Vec<Complex> = Vec::new();
        if self.degree != Some(2){
            return None;
        }
        let coefficients: Vec<f64> = self.coefficients;
        let c = coefficients[0];
        let b = coefficients[1];
        let a = coefficients[2];
        let discriminant = Self::discriminant(a, b, c);
        if discriminant < 0.0 {
            let real = -b / (2.0 * a);
            let imaginary = (-discriminant).sqrt() / (2.0 * a);
            Some(vec![Complex::new(real, imaginary),
                      Complex::new(real, -imaginary)
            ])
        }else {
            let positive = (-b + (discriminant).sqrt()) / 2.0 * a;
            let negative = (-b - (discriminant).sqrt()) / 2.0 * a;
            Some(vec![
                Complex::new(positive, 0),
                Complex::new(negative, 0)
            ])
        }
    }

    pub fn discriminant(a: f64, b: f64, c: f64) -> Option<f64> {
        if a == 0.0 {
            None
        }
        Some(b.powi(2) - 4.0 * a * c)
    }

    pub fn derivative(&self) -> Self {
        if self.coefficients.len() <= 1{
            return Self::new(vec![0.0]);
        }
        let coefficients: Vec<f64> = self.coefficients
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, &x)| i as f64 * x)
        .collect();
        Self::new(coefficients)
    }

    pub fn antiderivative(&self, constant: f64) -> Self {
        let mut coefficients = vec![constant];
        coefficients.extend(self.coefficients
            .iter()
            .enumerate()
            .map(|(i, &x)| x / (i + 1) as f64)
            .collect());
        Self::new(coefficients)
    }

    pub fn factor(&self) -> Option<Vec<Self>> {

    }

    pub fn degree(&self) -> Option<usize> {
        self.coefficients.iter().rposition(|&x| x != 0.0)
    }

    pub fn add(&self, other: &Self) -> Self {
        let poly = self.coefficients
            .iter()
            .zip(other.coefficients.iter())
            .map(|(&x, &y)| x + y)
        .collect();
        Polynomial::new(poly)
    }

    pub fn subtract(&self, other: &Self) -> Self {
        let poly = self.coefficients
            .iter()
            .zip(other.coefficients.iter())
            .map(|(&x, &y)| x - y)
        .collect();
        Polynomial::new(poly)
    }

    pub fn multiply(&self, other: &Self) -> Self {
        if self.coefficients.is_empty() || other.coefficients.is_empty() {
            return Self::new(vec![0.0]);
        }
        let size = self.coefficients.len() + other.coefficients.len() - 1;
        let mut coefficients = vec![0.0; size];
        for (i, &a) in self.coefficients.iter().enumerate() {
            for (j, &b) in other.coefficients.iter().enumerate() {
                coefficients[i + j] += a * b;
            }
        }
        Self::new(coefficients)
    }

    pub fn divide(&self, other: &Self) -> Self {

    }

    pub fn compose(&self, other: &Self) -> Self {
        let mut result = Self::new(vec![0.0]);
        for &coefficient in self.coefficients.iter().rev(){
            result = result.multiply(other)
                .add(&Self::new(vec![coefficient]));
        }
        result
    }

    pub fn print(&self) -> String {
        if self.degree() == 1 {
            return "p(x) = " + self.coefficients[0].to_string();
        }else if self.degree() == 2 {
            return "p(x) = " + self.coefficients[1].to_string() + "x" + self.coefficients[0].to_string();
        }else if self.degree() == 3 {
            return "p(x) = " + self.coefficients[2] + "x^2" + self.coefficients[1] + "x" + self.coefficients[0].to_string();
        }else if self.degree() == 4 {
            return "p(x) = " + self.coefficients[3] + "x^3" + self.coefficients[2] + "x^2" + self.coefficients[1] + "x" + self.coefficients[0].to_string();
        }
    }
}