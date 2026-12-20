//! Complex scalar arithmetic without external dependencies.

use std::ops::{Add, Div, Mul, Neg, Sub};

/// A complex number stored as two `f64` parts.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Complex {
    /// Real part.
    pub re: f64,
    /// Imaginary part.
    pub im: f64,
}

impl Complex {
    /// Creates a complex number.
    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// The imaginary unit.
    pub const I: Self = Self { re: 0.0, im: 1.0 };

    /// True when the imaginary part is zero.
    pub fn is_real(&self) -> bool {
        self.im == 0.0
    }

    /// True when both parts are finite.
    pub fn is_finite(&self) -> bool {
        self.re.is_finite() && self.im.is_finite()
    }

    /// Absolute value (modulus).
    pub fn abs(self) -> f64 {
        self.re.hypot(self.im)
    }

    /// Argument (phase angle) in radians.
    pub fn arg(self) -> f64 {
        self.im.atan2(self.re)
    }

    /// Complex conjugate.
    pub fn conj(self) -> Self {
        Self {
            re: self.re,
            im: -self.im,
        }
    }

    /// Euclidean division by a scalar magnitude, zero-safe.
    pub fn scale(self, factor: f64) -> Self {
        Self {
            re: self.re * factor,
            im: self.im * factor,
        }
    }

    /// Multiplicative inverse, `None` for zero.
    pub fn inv(self) -> Option<Self> {
        let m = self.re * self.re + self.im * self.im;
        if m == 0.0 || !m.is_finite() {
            return None;
        }
        Some(Self {
            re: self.re / m,
            im: -self.im / m,
        })
    }

    /// Complex exponential.
    pub fn exp(self) -> Self {
        let e = self.re.exp();
        Self {
            re: e * self.im.cos(),
            im: e * self.im.sin(),
        }
    }

    /// Principal square root.
    pub fn sqrt(self) -> Self {
        if self == Self::default() {
            return self;
        }
        let m = self.abs().sqrt();
        let a = self.arg() / 2.0;
        Self {
            re: m * a.cos(),
            im: m * a.sin(),
        }
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            re: self.re + rhs.re,
            im: self.im + rhs.im,
        }
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            re: self.re - rhs.re,
            im: self.im - rhs.im,
        }
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self {
            re: self.re * rhs.re - self.im * rhs.im,
            im: self.re * rhs.im + self.im * rhs.re,
        }
    }
}

impl Div for Complex {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        let denom = rhs.re * rhs.re + rhs.im * rhs.im;
        if denom == 0.0 || !denom.is_finite() {
            return Self {
                re: f64::NAN,
                im: f64::NAN,
            };
        }
        Self {
            re: (self.re * rhs.re + self.im * rhs.im) / denom,
            im: (self.im * rhs.re - self.re * rhs.im) / denom,
        }
    }
}

impl Neg for Complex {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            re: -self.re,
            im: -self.im,
        }
    }
}

impl From<f64> for Complex {
    fn from(re: f64) -> Self {
        Self { re, im: 0.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_arithmetic() {
        let a = Complex::new(1.0, 2.0);
        let b = Complex::new(3.0, -1.0);
        assert_eq!(a + b, Complex::new(4.0, 1.0));
        assert_eq!(a - b, Complex::new(-2.0, 3.0));
        assert_eq!(a * b, Complex::new(5.0, 5.0));
        let q = a / b;
        assert!((q - Complex::new(0.1, 0.7)).abs().abs() < 1e-12);
    }

    #[test]
    fn inverse_and_specials() {
        assert_eq!(Complex::I.inv(), Some(Complex::new(0.0, -1.0)));
        assert_eq!(Complex::new(0.0, 0.0).inv(), None);
        let e = Complex::new(0.0, std::f64::consts::PI).exp();
        assert!((e - Complex::new(-1.0, 0.0)).abs().abs() < 1e-12);
        assert!((Complex::new(-1.0, 0.0).sqrt() - Complex::I).abs().abs() < 1e-12);
    }
}
