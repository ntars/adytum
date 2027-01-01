//! Dense decompositions: LU, Householder QR, Cholesky, Jacobi SVD,
//! Hermitian Jacobi eig, Hessenberg + shifted QR general eig, plus the
//! MATLAB-style function surface built on them.

use adytum_core::{AdytumError, Complex, Value, rt_error};

use crate::{Mat, from_mat, to_mat, tol_for};

fn nan_error(op: &str, msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:InvalidArgument", format!("{op}: {}", msg.into()))
}

// ---------------------------------------------------------------------------
// LU with partial pivoting
// ---------------------------------------------------------------------------

pub(crate) struct Lu {
    pub lu: Mat,
    /// Row permutation: row `i` of `P*A` is row `perm[i]` of `A`.
    pub perm: Vec<usize>,
    pub swaps_odd: bool,
}

pub(crate) fn lu_factor(a: &Mat) -> Lu {
    let n = a.rows;
    let mut lu = a.clone();
    let mut perm: Vec<usize> = (0..n).collect();
    let mut swaps_odd = false;
    for k in 0..n {
        let mut p = k;
        let mut best = lu.get(k, k).abs();
        for i in (k + 1)..n {
            let v = lu.get(i, k).abs();
            if v > best {
                best = v;
                p = i;
            }
        }
        if p != k {
            for j in 0..n {
                let tmp = lu.get(k, j);
                lu.set(k, j, lu.get(p, j));
                lu.set(p, j, tmp);
            }
            perm.swap(k, p);
            swaps_odd = !swaps_odd;
        }
        let pivot = lu.get(k, k);
        if pivot.abs() < f64::MIN_POSITIVE {
            continue;
        }
        for i in (k + 1)..n {
            let m = lu.get(i, k) / pivot;
            lu.set(i, k, m);
            for j in (k + 1)..n {
                let v = lu.get(i, j) - m * lu.get(k, j);
                lu.set(i, j, v);
            }
        }
    }
    Lu {
        lu,
        perm,
        swaps_odd,
    }
}

fn lu_singular_check(lu: &Lu) -> Result<(), AdytumError> {
    let n = lu.lu.rows;
    let mut scale = 0.0f64;
    for j in 0..n {
        scale = scale.max(lu.lu.get(j, j).abs());
    }
    let tol = tol_for(scale.max(1.0), n) * 10.0;
    for i in 0..n {
        if lu.lu.get(i, i).abs() <= tol {
            return Err(rt_error(
                "Adytum:SingularMatrix",
                "matrix is singular to working precision",
            ));
        }
    }
    Ok(())
}

/// Solves `A x = b` given its LU factors; `b` has one column.
pub(crate) fn lu_solve_vec(lu: &Lu, b: &[Complex]) -> Result<Vec<Complex>, AdytumError> {
    lu_singular_check(lu)?;
    let n = lu.lu.rows;
    let mut y: Vec<Complex> = (0..n).map(|i| b[lu.perm[i]]).collect();
    for i in 0..n {
        for k in 0..i {
            y[i] = y[i] - lu.lu.get(i, k) * y[k];
        }
    }
    for i in (0..n).rev() {
        let mut acc = y[i];
        for k in (i + 1)..n {
            acc = acc - lu.lu.get(i, k) * y[k];
        }
        let pivot = lu.lu.get(i, i);
        if pivot.abs() == 0.0 {
            return Err(rt_error("Adytum:SingularMatrix", "matrix is singular"));
        }
        y[i] = acc / pivot;
    }
    Ok(y)
}

fn lu_solve_mat(lu: &Lu, b: &Mat) -> Result<Mat, AdytumError> {
    let n = lu.lu.rows;
    let mut out = Mat::zeros(n, b.cols);
    for c in 0..b.cols {
        let rhs: Vec<Complex> = (0..n).map(|r| b.get(r, c)).collect();
        let sol = lu_solve_vec(lu, &rhs)?;
        for r in 0..n {
            out.set(r, c, sol[r]);
        }
    }
    Ok(out)
}

fn lu_parts(lu: &Lu) -> (Mat, Mat, Mat) {
    let n = lu.lu.rows;
    let mut l = Mat::identity(n);
    let mut u = Mat::zeros(n, n);
    for i in 0..n {
        for j in 0..n {
            if i > j {
                l.set(i, j, lu.lu.get(i, j));
            } else {
                u.set(i, j, lu.lu.get(i, j));
            }
        }
    }
    let mut p = Mat::zeros(n, n);
    for (i, &row) in lu.perm.iter().enumerate() {
        p.set(i, row, Complex::new(1.0, 0.0));
    }
    (l, u, p)
}

/// Packs `L` and `U` into one matrix (MATLAB one-output `lu`).
fn lu_packed(lu: &Lu) -> Mat {
    lu.lu.clone()
}

// ---------------------------------------------------------------------------
// Householder QR
// ---------------------------------------------------------------------------

struct Qr {
    q: Mat,
    r: Mat,
}

fn qr_factor(a: &Mat) -> Qr {
    let m = a.rows;
    let n = a.cols;
    let mut r = a.clone();
    let mut q = Mat::identity(m);
    let k_max = m.min(n);
    for k in 0..k_max {
        let mut norm2 = 0.0;
        for i in k..m {
            norm2 += r.get(i, k).abs().powi(2);
        }
        let norm = norm2.sqrt();
        if norm == 0.0 {
            continue;
        }
        let x0 = r.get(k, k);
        let phase = if x0.abs() == 0.0 {
            Complex::new(1.0, 0.0)
        } else {
            x0.scale(1.0 / x0.abs())
        };
        let alpha = phase.scale(-norm);
        let mut v: Vec<Complex> = (k..m).map(|i| r.get(i, k)).collect();
        v[0] = v[0] - alpha;
        let vnorm2: f64 = v.iter().map(|z| z.abs().powi(2)).sum();
        if vnorm2 == 0.0 {
            continue;
        }
        // Apply H = I - 2 v v^H / (v^H v) from the left to R.
        for j in k..n {
            let mut dot = Complex::default();
            for (idx, i) in (k..m).enumerate() {
                dot = dot + v[idx].conj() * r.get(i, j);
            }
            let factor = dot.scale(2.0 / vnorm2);
            for (idx, i) in (k..m).enumerate() {
                let v_ = r.get(i, j) - v[idx] * factor;
                r.set(i, j, v_);
            }
        }
        // Q = Q H (apply from the right to columns k..m).
        for i in 0..m {
            let mut dot = Complex::default();
            for (idx, j) in (k..m).enumerate() {
                dot = dot + q.get(i, j) * v[idx];
            }
            let factor = dot.scale(2.0 / vnorm2);
            for (idx, j) in (k..m).enumerate() {
                let v_ = q.get(i, j) - factor * v[idx].conj();
                q.set(i, j, v_);
            }
        }
    }
    // Clean below-diagonal noise.
    for j in 0..n {
        for i in (j + 1)..m {
            r.set(i, j, Complex::default());
        }
    }
    Qr { q, r }
}

/// Least squares for `m > n` via QR.
fn lstsq_qr(a: &Mat, b: &Mat) -> Result<Mat, AdytumError> {
    if a.rows < a.cols {
        return Err(rt_error(
            "Adytum:Unsupported",
            "underdetermined systems land in a later milestone",
        ));
    }
    let qr = qr_factor(a);
    // x = R \ (Q^H b) using the top n×n block.
    let qh = qr.q.ctranspose();
    let c = mat_mul(&qh, b);
    let n = a.cols;
    let r = &qr.r;
    let mut scale = 0.0f64;
    for j in 0..n {
        scale = scale.max(r.get(j, j).abs());
    }
    let tol = tol_for(scale.max(1.0), n) * 10.0;
    for j in 0..n {
        if r.get(j, j).abs() <= tol {
            return Err(rt_error("Adytum:RankDeficient", "matrix is rank deficient"));
        }
    }
    let mut x = Mat::zeros(n, b.cols);
    for col in 0..b.cols {
        for i in (0..n).rev() {
            let mut acc = c.get(i, col);
            for k in (i + 1)..n {
                acc = acc - r.get(i, k) * x.get(k, col);
            }
            x.set(i, col, acc / r.get(i, i));
        }
    }
    Ok(x)
}

pub(crate) fn mat_mul(a: &Mat, b: &Mat) -> Mat {
    let mut out = Mat::zeros(a.rows, b.cols);
    for j in 0..b.cols {
        for k in 0..a.cols {
            let bkj = b.get(k, j);
            if bkj == Complex::default() {
                continue;
            }
            for i in 0..a.rows {
                let v = out.get(i, j) + a.get(i, k) * bkj;
                out.set(i, j, v);
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Cholesky
// ---------------------------------------------------------------------------

fn chol_lower(a: &Mat) -> Result<Mat, AdytumError> {
    if !a.is_square() {
        return Err(nan_error("chol", "matrix must be square"));
    }
    let n = a.rows;
    let mut l = Mat::zeros(n, n);
    for i in 0..n {
        for j in 0..=i {
            let mut sum = a.get(i, j);
            for k in 0..j {
                sum = sum - l.get(i, k) * l.get(j, k).conj();
            }
            if i == j {
                if sum.re <= 0.0 || !sum.is_finite() {
                    return Err(rt_error(
                        "Adytum:CholeskyNotPD",
                        "matrix must be positive definite",
                    ));
                }
                l.set(i, j, Complex::new(sum.re.sqrt(), 0.0));
            } else {
                l.set(i, j, sum / l.get(j, j));
            }
        }
    }
    Ok(l)
}

// ---------------------------------------------------------------------------
// Jacobi Hermitian eig (2x2 Givens-like unitary rotations)
// ---------------------------------------------------------------------------

/// Returns the unitary 2x2 `W` that diagonalizes `[[a, g],[conj(g), b]]`
/// (column eigenvector order: first column for the larger eigenvalue).
fn hermitian_2x2(a: f64, b: f64, g: Complex) -> Mat {
    let g_abs = g.abs();
    let mut w = Mat::identity(2);
    if g_abs == 0.0 {
        if b > a {
            // swap columns so the larger eigenvalue comes first
            w.set(0, 0, Complex::default());
            w.set(1, 0, Complex::new(1.0, 0.0));
            w.set(0, 1, Complex::new(1.0, 0.0));
            w.set(1, 1, Complex::default());
        }
        return w;
    }
    let diff = (a - b) / 2.0;
    let root = (diff * diff + g_abs * g_abs).sqrt();
    // Eigenvector for lambda_max: (g, lambda - a) normalized. Compute
    // lambda - a in a cancellation-free form when a >= b.
    let lambda_minus_a = if diff >= 0.0 {
        (g_abs * g_abs) / (root + diff)
    } else {
        root - diff
    };
    let u = g;
    let v = Complex::new(lambda_minus_a, 0.0);
    let norm = (u.abs().powi(2) + v.abs().powi(2)).sqrt();
    let (u, v) = if norm == 0.0 {
        (Complex::new(1.0, 0.0), Complex::default())
    } else {
        (u.scale(1.0 / norm), v.scale(1.0 / norm))
    };
    // Orthogonal second eigenvector: (-conj(v), conj(u)).
    w.set(0, 0, u);
    w.set(1, 0, v);
    w.set(0, 1, -v.conj());
    w.set(1, 1, u.conj());
    w
}

/// Rotates columns p,q of `m` by `w` (m ← m·W on that 2-column block).
fn apply_col_rotation(m: &mut Mat, p: usize, q: usize, w: &Mat) {
    let w00 = w.get(0, 0);
    let w10 = w.get(1, 0);
    let w01 = w.get(0, 1);
    let w11 = w.get(1, 1);
    for r in 0..m.rows {
        let xp = m.get(r, p);
        let xq = m.get(r, q);
        m.set(r, p, xp * w00 + xq * w10);
        m.set(r, q, xp * w01 + xq * w11);
    }
}

/// Applies `W^H` from the left to rows p,q of an `n×n` matrix.
fn apply_row_rotation(m: &mut Mat, p: usize, q: usize, w: &Mat) {
    let w00 = w.get(0, 0).conj();
    let w10 = w.get(1, 0).conj();
    let w01 = w.get(0, 1).conj();
    let w11 = w.get(1, 1).conj();
    for c in 0..m.cols {
        let xp = m.get(p, c);
        let xq = m.get(q, c);
        m.set(p, c, xp * w00 + xq * w10);
        m.set(q, c, xp * w01 + xq * w11);
    }
}

/// Jacobi eigendecomposition for Hermitian matrices.
pub(crate) fn eig_hermitian(a: &Mat) -> (Vec<f64>, Mat) {
    let n = a.rows;
    let mut h = a.clone();
    let mut v = Mat::identity(n);
    let max_sweeps = 100;
    for _ in 0..max_sweeps {
        let mut off = 0.0f64;
        let mut diag = 0.0f64;
        for i in 0..n {
            diag = diag.max(h.get(i, i).abs());
            for j in (i + 1)..n {
                off = off.max(h.get(i, j).abs());
            }
        }
        if off <= f64::EPSILON * diag.max(1.0) * (n as f64) {
            break;
        }
        for p in 0..n {
            for q in (p + 1)..n {
                let g = h.get(p, q);
                if g.abs() <= f64::EPSILON * diag.max(1.0) {
                    continue;
                }
                let w = hermitian_2x2(h.get(p, p).re, h.get(q, q).re, g);
                apply_row_rotation(&mut h, p, q, &w);
                apply_col_rotation(&mut h, p, q, &w);
                apply_col_rotation(&mut v, p, q, &w);
                // Re-symmetrize tiny noise.
                let fixed = h.get(q, p).conj();
                h.set(p, q, fixed);
            }
        }
    }
    let eigvals: Vec<f64> = (0..n).map(|i| h.get(i, i).re).collect();
    (eigvals, v)
}

/// True when the matrix is Hermitian within tolerance.
fn is_hermitian(a: &Mat) -> bool {
    if !a.is_square() {
        return false;
    }
    let n = a.rows;
    let mut scale = 1.0f64;
    for &z in &a.data {
        scale = scale.max(z.abs());
    }
    for i in 0..n {
        for j in (i + 1)..n {
            if (a.get(i, j) - a.get(j, i).conj()).abs() > 1e-12 * scale {
                return false;
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// One-sided Jacobi SVD (complex)
// ---------------------------------------------------------------------------

/// Economy SVD: `A = U * diag(S) * V^H`, U: m×k, V: n×k, k = min(m, n),
/// singular values descending.
pub(crate) fn svd_economy(a: &Mat) -> (Mat, Vec<f64>, Mat) {
    let (m, n) = (a.rows, a.cols);
    if m < n {
        // Compute SVD of A^H and swap roles.
        let (u_h, s, v_h) = svd_economy(&a.ctranspose());
        // A^H = u_h S v_h^H => A = v_h S u_h^H
        return (v_h, s, u_h);
    }
    let mut b = a.clone();
    let mut v = Mat::identity(n);
    for _ in 0..60 {
        let mut max_off = 0.0f64;
        for p in 0..n {
            for q in (p + 1)..n {
                let mut alpha = 0.0f64;
                let mut beta = 0.0f64;
                let mut gamma = Complex::default();
                for r in 0..m {
                    let bp = b.get(r, p);
                    let bq = b.get(r, q);
                    alpha += bp.abs().powi(2);
                    beta += bq.abs().powi(2);
                    gamma = gamma + bp.conj() * bq;
                }
                if gamma.abs() > 1e-14 * (alpha * beta).sqrt().max(1e-300) {
                    max_off = max_off.max(gamma.abs());
                    let w = hermitian_2x2(alpha, beta, gamma);
                    apply_col_rotation(&mut b, p, q, &w);
                    apply_col_rotation(&mut v, p, q, &w);
                }
            }
        }
        if max_off == 0.0 {
            break;
        }
    }
    let mut norms: Vec<f64> = (0..n)
        .map(|c| {
            (0..m)
                .map(|r| b.get(r, c).abs().powi(2))
                .sum::<f64>()
                .sqrt()
        })
        .collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| {
        norms[j]
            .partial_cmp(&norms[i])
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let s: Vec<f64> = order.iter().map(|&i| norms[i]).collect();
    let mut u = Mat::zeros(m, n);
    let mut v_sorted = Mat::zeros(n, n);
    let scale = s.first().copied().unwrap_or(1.0).max(1.0);
    for (new_c, &old_c) in order.iter().enumerate() {
        for r in 0..n {
            v_sorted.set(r, new_c, v.get(r, old_c));
        }
        let sigma = norms[old_c];
        if sigma > f64::EPSILON * scale * (m.max(n) as f64) {
            for r in 0..m {
                u.set(r, new_c, b.get(r, old_c) / Complex::new(sigma, 0.0));
            }
        }
    }
    let _ = &mut norms;
    (u, s, v_sorted)
}

// ---------------------------------------------------------------------------
// General (non-Hermitian) eigen: Hessenberg + shifted QR + inverse iteration
// ---------------------------------------------------------------------------

fn hessenberg(a: &Mat) -> Mat {
    let n = a.rows;
    let mut h = a.clone();
    for k in 0..n.saturating_sub(2) {
        // Householder on column k below row k+1.
        let mut norm2 = 0.0;
        for i in (k + 1)..n {
            norm2 += h.get(i, k).abs().powi(2);
        }
        let norm = norm2.sqrt();
        if norm == 0.0 {
            continue;
        }
        let x0 = h.get(k + 1, k);
        let phase = if x0.abs() == 0.0 {
            Complex::new(1.0, 0.0)
        } else {
            x0.scale(1.0 / x0.abs())
        };
        let alpha = phase.scale(-norm);
        let mut v: Vec<Complex> = (k + 1..n).map(|i| h.get(i, k)).collect();
        v[0] = v[0] - alpha;
        let vnorm2: f64 = v.iter().map(|z| z.abs().powi(2)).sum();
        if vnorm2 == 0.0 {
            continue;
        }
        // H ← H - 2 v (v^H H)/(v^H v)  (rows k+1..n)
        for j in 0..n {
            let mut dot = Complex::default();
            for (idx, i) in (k + 1..n).enumerate() {
                dot = dot + v[idx].conj() * h.get(i, j);
            }
            let f = dot.scale(2.0 / vnorm2);
            for (idx, i) in (k + 1..n).enumerate() {
                let val = h.get(i, j) - v[idx] * f;
                h.set(i, j, val);
            }
        }
        // H ← H - 2 (H v) v^H / (v^H v) (columns k+1..n)
        for i in 0..n {
            let mut dot = Complex::default();
            for (idx, j) in (k + 1..n).enumerate() {
                dot = dot + h.get(i, j) * v[idx];
            }
            let f = dot.scale(2.0 / vnorm2);
            for (idx, j) in (k + 1..n).enumerate() {
                let val = h.get(i, j) - f * v[idx].conj();
                h.set(i, j, val);
            }
        }
    }
    for j in 0..n {
        for i in (j + 2)..n {
            h.set(i, j, Complex::default());
        }
    }
    h
}

fn numerical_failure(msg: impl Into<String>) -> AdytumError {
    rt_error("Adytum:NumericalFailure", msg)
}

/// Parlett-Reinsch diagonal similarity balancing (powers of two, <= 5 sweeps).
fn balance(a: &Mat) -> Mat {
    let n = a.rows;
    let mut m = a.clone();
    if n == 0 {
        return m;
    }
    for _ in 0..5 {
        let mut changed = false;
        for i in 0..n {
            let mut r = 0.0f64;
            let mut c = 0.0f64;
            for j in 0..n {
                if j != i {
                    r += m.get(i, j).abs();
                    c += m.get(j, i).abs();
                }
            }
            if r == 0.0 || c == 0.0 || !r.is_finite() || !c.is_finite() {
                continue;
            }
            let k = (0.5 * (r / c).log2()).round();
            if k == 0.0 || !k.is_finite() {
                continue;
            }
            let f = 2f64.powi(k as i32);
            if !f.is_finite() || f == 0.0 {
                continue;
            }
            for j in 0..n {
                let v = m.get(i, j).scale(1.0 / f);
                m.set(i, j, v);
            }
            for j in 0..n {
                let v = m.get(j, i).scale(f);
                m.set(j, i, v);
            }
            changed = true;
        }
        if !changed {
            break;
        }
    }
    m
}

/// Givens rotation coefficients (c real, s complex) with
/// `[[c, s], [-conj(s), c]] * [a; b] = [r; 0]`.
fn givens_cs(a: Complex, b: Complex) -> (f64, Complex) {
    let bb = b.abs();
    if bb == 0.0 {
        return (1.0, Complex::default());
    }
    let aa = a.abs();
    let r = aa.hypot(bb);
    if aa == 0.0 {
        return (0.0, b.conj().scale(1.0 / bb));
    }
    let alpha = a.scale(1.0 / aa);
    (aa / r, alpha * b.conj().scale(1.0 / r))
}

/// Wilkinson shift: eigenvalue of the trailing 2x2 closest to `d`.
fn wilkinson_shift(a: Complex, b: Complex, c: Complex, d: Complex) -> Complex {
    if c.abs() == 0.0 {
        return d;
    }
    let half = (a + d).scale(0.5);
    let det = a * d - b * c;
    let disc = (half * half - det).sqrt();
    let l1 = half + disc;
    let l2 = half - disc;
    if (l1 - d).abs() <= (l2 - d).abs() {
        l1
    } else {
        l2
    }
}

/// One shifted QR step on the Hessenberg block `0..hi` (Givens chasing).
fn qr_step_complex(h: &mut Mat, hi: usize, mu: Complex) {
    if hi < 2 {
        return;
    }
    let n = h.cols;
    let mut lo = hi - 1;
    while lo > 0 && h.get(lo, lo - 1).abs() > 0.0 {
        lo -= 1;
    }
    let mut x = h.get(lo, lo) - mu;
    let mut y = h.get(lo + 1, lo);
    for k in lo..(hi - 1) {
        let (c, s) = givens_cs(x, y);
        let cc = Complex::new(c, 0.0);
        for j in 0..n {
            let a = h.get(k, j);
            let b = h.get(k + 1, j);
            h.set(k, j, cc * a + s * b);
            h.set(k + 1, j, -(s.conj() * a) + cc * b);
        }
        for i in 0..n {
            let a = h.get(i, k);
            let b = h.get(i, k + 1);
            h.set(i, k, cc * a + s.conj() * b);
            h.set(i, k + 1, -s * a + cc * b);
        }
        if k + 2 < hi {
            x = h.get(k + 1, k);
            y = h.get(k + 2, k);
        }
    }
    for j in lo..hi {
        for i in (j + 2)..hi {
            h.set(i, j, Complex::default());
        }
    }
}

/// Shifted QR iteration on a Hessenberg matrix; at most `max_per_eig` steps
/// per eigenvalue before failing with `Adytum:NumericalFailure`.
fn eig_qr_iter(h0: &Mat, max_per_eig: usize) -> Result<Vec<Complex>, AdytumError> {
    let n = h0.rows;
    if n == 0 {
        return Ok(Vec::new());
    }
    if n == 1 {
        return Ok(vec![h0.get(0, 0)]);
    }
    if max_per_eig == 0 {
        return Err(numerical_failure(format!(
            "eig: QR iteration budget is zero (hi = {n})"
        )));
    }
    let mut h = h0.clone();
    let fro = h.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
    let budget = max_per_eig * n;
    let mut iter = 0usize;
    let mut since_defl = 0usize;
    let mut hi = n;
    let mut eigs: Vec<Complex> = Vec::with_capacity(n);
    while hi > 0 {
        if hi == 1 {
            eigs.push(h.get(0, 0));
            break;
        }
        // Deflation scan from the bottom of the active block.
        let mut deflated = false;
        let mut j = hi - 1;
        while j >= 1 {
            let sub = h.get(j, j - 1).abs();
            let dd = h.get(j, j).abs() + h.get(j - 1, j - 1).abs();
            let thresh = if dd == 0.0 {
                f64::EPSILON * fro / (hi.max(1) as f64)
            } else {
                f64::EPSILON * dd
            };
            if sub <= thresh {
                h.set(j, j - 1, Complex::default());
                if j == hi - 1 {
                    eigs.push(h.get(hi - 1, hi - 1));
                    hi -= 1;
                    deflated = true;
                }
                break;
            }
            j -= 1;
        }
        if deflated {
            since_defl = 0;
            continue;
        }
        if iter >= budget {
            return Err(numerical_failure(format!(
                "eig: QR iteration did not converge: remaining block hi = {hi}, subdiagonal = {:.3e}, budget = {budget}",
                h.get(hi - 1, hi - 2).abs()
            )));
        }
        let a = h.get(hi - 2, hi - 2);
        let b = h.get(hi - 2, hi - 1);
        let c = h.get(hi - 1, hi - 2);
        let d = h.get(hi - 1, hi - 1);
        let mu = if since_defl > 0 && since_defl % 10 == 0 {
            d + Complex::new(0.75 * c.abs(), 0.0)
        } else {
            wilkinson_shift(a, b, c, d)
        };
        qr_step_complex(&mut h, hi, mu);
        iter += 1;
        since_defl += 1;
    }
    if eigs.len() != n {
        return Err(numerical_failure(format!(
            "eig: only {} of {n} eigenvalues converged",
            eigs.len()
        )));
    }
    Ok(eigs)
}

fn eig_general_values(a: &Mat) -> Result<Vec<Complex>, AdytumError> {
    let n = a.rows;
    if n == 0 {
        return Ok(Vec::new());
    }
    if n == 1 {
        return Ok(vec![a.get(0, 0)]);
    }
    if n == 2 {
        let a11 = a.get(0, 0);
        let a12 = a.get(0, 1);
        let a21 = a.get(1, 0);
        let a22 = a.get(1, 1);
        let half = (a11 + a22).scale(0.5);
        let det = a11 * a22 - a12 * a21;
        let disc = (half * half - det).sqrt();
        return Ok(vec![half + disc, half - disc]);
    }
    let b = balance(a);
    let h = hessenberg(&b);
    eig_qr_iter(&h, 60)
}

fn vec_norm2(x: &[Complex]) -> f64 {
    x.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt()
}

fn normalize_vec(x: &mut [Complex]) {
    let nrm = vec_norm2(x);
    if nrm > 0.0 {
        for z in x.iter_mut() {
            *z = z.scale(1.0 / nrm);
        }
    }
}

fn eig_general_vectors(a: &Mat, values: &[Complex]) -> Result<Mat, AdytumError> {
    let n = a.rows;
    let mut v = Mat::zeros(n, n);
    if n == 0 {
        return Ok(v);
    }
    let fro = a.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
    let fro_safe = fro.max(1.0);
    for (k, &lambda) in values.iter().enumerate() {
        let bound = 1e-9 * (fro + lambda.abs());
        let mut lam = lambda;
        let mut accepted: Option<Vec<Complex>> = None;
        for attempt in 0..3 {
            let shift = if attempt < 2 {
                lam
            } else {
                lam + Complex::new(f64::EPSILON.sqrt() * fro_safe, 0.0)
            };
            let mut m = Mat::zeros(n, n);
            for c in 0..n {
                for r in 0..n {
                    let d = if r == c { shift } else { Complex::default() };
                    m.set(r, c, a.get(r, c) - d);
                }
            }
            let lu = lu_factor(&m);
            let mut dscale = 0.0f64;
            for i in 0..n {
                dscale = dscale.max(lu.lu.get(i, i).abs());
            }
            let tol = f64::EPSILON * (n.max(1) as f64) * dscale.max(1.0) * 10.0;
            let mut singular = false;
            for i in 0..n {
                if lu.lu.get(i, i).abs() <= tol {
                    singular = true;
                    break;
                }
            }
            let mut x: Vec<Complex>;
            if singular {
                let (_u, sv, vv) = svd_economy(&m);
                let idx = sv.len().saturating_sub(1);
                x = (0..n).map(|r| vv.get(r, idx)).collect();
                normalize_vec(&mut x);
            } else {
                x = (0..n)
                    .map(|i| Complex::new(1.0 + 0.01 * i as f64, 0.0))
                    .collect();
                normalize_vec(&mut x);
                for _it in 0..50 {
                    let prev = x.clone();
                    let Ok(y) = lu_solve_vec(&lu, &x) else { break };
                    if y.iter().any(|z| !z.is_finite()) {
                        break;
                    }
                    let nrm = vec_norm2(&y);
                    if nrm == 0.0 || !nrm.is_finite() {
                        break;
                    }
                    x = y.iter().map(|z| z.scale(1.0 / nrm)).collect();
                    let mut dot = Complex::default();
                    for i in 0..n {
                        dot = dot + x[i].conj() * prev[i];
                    }
                    if 1.0 - dot.abs() < 1e-14 {
                        break;
                    }
                }
            }
            // Residual ||A x - lambda x||_2 (against the original lambda).
            let mut res2 = 0.0f64;
            for r in 0..n {
                let mut acc = Complex::default();
                for c in 0..n {
                    acc = acc + a.get(r, c) * x[c];
                }
                let d = acc - lambda * x[r];
                res2 += d.abs().powi(2);
            }
            if res2.sqrt() <= bound {
                accepted = Some(x);
                break;
            }
            // Rayleigh quotient correction for the next attempt.
            let mut ray = Complex::default();
            for r in 0..n {
                let mut acc = Complex::default();
                for c in 0..n {
                    acc = acc + a.get(r, c) * x[c];
                }
                ray = ray + x[r].conj() * acc;
            }
            lam = ray;
        }
        let Some(x) = accepted else {
            return Err(numerical_failure(format!(
                "eig: no eigenvector converged for λ = {:.6}{:+.6}i (residual bound {:.3e})",
                lambda.re, lambda.im, bound
            )));
        };
        for r in 0..n {
            v.set(r, k, x[r]);
        }
    }
    Ok(v)
}

// ---------------------------------------------------------------------------
// Public Value-level API
// ---------------------------------------------------------------------------

/// Linear-algebra builtin `inv`.
pub fn inv(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "inv: matrix must be square",
        ));
    }
    let lu = lu_factor(&m);
    let id = Mat::identity(m.rows);
    // MATLAB warns "Matrix is singular to working precision" and returns
    // Inf/NaN entries instead of raising an error.
    Ok(from_mat(lu_solve_mat_relaxed(&lu, &id)?))
}

/// Linear-algebra builtin `det`.
pub fn det(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "det: matrix must be square",
        ));
    }
    let n = m.rows;
    if n == 0 {
        return Ok(Value::scalar(1.0));
    }
    let mut real_input = true;
    let mut non_finite = false;
    for r in 0..n {
        for c in 0..n {
            let z = m.get(r, c);
            if z.im != 0.0 {
                real_input = false;
            }
            if !z.re.is_finite() || !z.im.is_finite() {
                non_finite = true;
            }
        }
    }
    if non_finite && n <= 8 {
        // Determinant of a matrix with NaN/Inf entries via cofactor expansion,
        // matching MATLAB's IEEE arithmetic instead of LU pivot divisions.
        fn det_expand(m: &Mat, row: usize, cols: &[usize]) -> Complex {
            if cols.is_empty() {
                return Complex::new(1.0, 0.0);
            }
            if cols.len() == 1 {
                return m.get(row, cols[0]);
            }
            let mut acc = Complex::new(0.0, 0.0);
            for (i, &c) in cols.iter().enumerate() {
                let mut sub = cols.to_vec();
                sub.remove(i);
                let term = m.get(row, c) * det_expand(m, row + 1, &sub);
                if i % 2 == 0 {
                    acc = acc + term;
                } else {
                    acc = acc - term;
                }
            }
            acc
        }
        let cols: Vec<usize> = (0..n).collect();
        let d = det_expand(&m, 0, &cols);
        if real_input {
            return Ok(Value::scalar(d.re));
        }
        return Ok(if d.im == 0.0 {
            Value::scalar(d.re)
        } else {
            Value::complex_scalar(d)
        });
    }
    let lu = lu_factor(&m);
    let mut d = Complex::new(1.0, 0.0);
    for i in 0..n {
        d = d * lu.lu.get(i, i);
    }
    if lu.swaps_odd {
        d = -d;
    }
    if real_input {
        return Ok(Value::scalar(d.re));
    }
    // Tiny imaginary noise on a real determinant becomes real.
    if d.im.abs() <= 1e-14 * d.re.abs().max(1.0) {
        d.im = 0.0;
    }
    Ok(if d.im == 0.0 {
        Value::scalar(d.re)
    } else {
        Value::complex_scalar(d)
    })
}

/// Linear-algebra builtin `rank`.
pub fn rank(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    let (_, s, _) = svd_economy(&m);
    let max_s = s.first().copied().unwrap_or(0.0);
    let tol = tol_for(max_s, m.rows.max(m.cols));
    let r = s.iter().filter(|&&x| x > tol).count();
    Ok(Value::scalar(r as f64))
}

/// Linear-algebra builtin `pinv`.
pub fn pinv(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    let (u, s, v) = svd_economy(&m);
    let max_s = s.first().copied().unwrap_or(0.0);
    let tol = tol_for(max_s, m.rows.max(m.cols));
    let k = s.len();
    let mut inv_s = vec![0.0; k];
    for i in 0..k {
        if s[i] > tol {
            inv_s[i] = 1.0 / s[i];
        }
    }
    // pinv = V * diag(inv_s) * U^H
    let nh = u.ctranspose();
    let mut diag_times = Mat::zeros(k, m.rows);
    for i in 0..k {
        for c in 0..m.rows {
            diag_times.set(i, c, nh.get(i, c).scale(inv_s[i]));
        }
    }
    let pinv = mat_mul(&v, &diag_times);
    Ok(from_mat(pinv))
}

/// Linear-algebra builtin `null_space`.
pub fn null_space(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    let n = m.cols;
    if m.rows < n {
        // Null space from full QR of A^H (n×n).
        let qr = qr_factor(&m.ctranspose());
        let mut basis = Mat::zeros(n, n - m.rows);
        for c in 0..(n - m.rows) {
            for r in 0..n {
                basis.set(r, c, qr.q.get(r, m.rows + c));
            }
        }
        return Ok(from_mat(basis));
    }
    let (_, s, v) = svd_economy(&m);
    let max_s = s.first().copied().unwrap_or(0.0);
    let tol = tol_for(max_s, m.rows.max(n));
    let r = s.iter().filter(|&&x| x > tol).count();
    let mut basis = Mat::zeros(n, n.saturating_sub(r));
    for c in 0..(n - r) {
        for row in 0..n {
            basis.set(row, c, v.get(row, r + c));
        }
    }
    Ok(from_mat(basis))
}

/// Linear-algebra builtin `orth`.
pub fn orth(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    let (u, s, _) = svd_economy(&m);
    let max_s = s.first().copied().unwrap_or(0.0);
    let tol = tol_for(max_s, m.rows.max(m.cols));
    let r = s.iter().filter(|&&x| x > tol).count();
    let mut out = Mat::zeros(m.rows, r);
    for c in 0..r {
        for row in 0..m.rows {
            out.set(row, c, u.get(row, c));
        }
    }
    Ok(from_mat(out))
}

/// Linear-algebra builtin `lu`.
pub fn lu(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    lu_with(a, nout, false)
}

/// `lu` with the MATLAB `'vector'` option returning permutation indices.
pub fn lu_with(a: &Value, nout: usize, vector: bool) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "lu: matrix must be square",
        ));
    }
    let lu = lu_factor(&m);
    if nout <= 1 {
        return Ok(vec![from_mat(lu_packed(&lu))]);
    }
    let (l, u, p) = lu_parts(&lu);
    if nout == 2 {
        // MATLAB's two-output form returns L already permuted so that L*U = A.
        let n = l.rows;
        let mut l2 = Mat::zeros(n, n);
        for (i, &row) in lu.perm.iter().enumerate() {
            for j in 0..n {
                l2.set(row, j, l.get(i, j));
            }
        }
        Ok(vec![from_mat(l2), from_mat(u)])
    } else if vector {
        let n = lu.perm.len();
        let mut pv = Mat::zeros(n, 1);
        for (i, &row) in lu.perm.iter().enumerate() {
            pv.set(i, 0, Complex::new((row + 1) as f64, 0.0));
        }
        Ok(vec![from_mat(l), from_mat(u), from_mat(pv)])
    } else {
        Ok(vec![from_mat(l), from_mat(u), from_mat(p)])
    }
}

/// Linear-algebra builtin `qr` (full decomposition).
pub fn qr(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    qr_with(a, nout, false, false)
}

/// Column-pivoted Householder QR: A*P = Q*R with permutation matrix P.
fn qr_pivoted(a: &Mat) -> (Mat, Mat, Vec<usize>) {
    let m = a.rows;
    let n = a.cols;
    let mut r = a.clone();
    let mut q = Mat::identity(m);
    let mut perm: Vec<usize> = (0..n).collect();
    let k_max = m.min(n);
    for k in 0..k_max {
        // Choose the remaining column with the largest trailing norm.
        let mut best = k;
        let mut best_norm = -1.0f64;
        for j in k..n {
            let mut s = 0.0;
            for i in k..m {
                s += r.get(i, j).abs().powi(2);
            }
            if s > best_norm {
                best_norm = s;
                best = j;
            }
        }
        if best != k {
            for i in 0..m {
                let tmp = r.get(i, k);
                r.set(i, k, r.get(i, best));
                r.set(i, best, tmp);
            }
            perm.swap(k, best);
        }
        let mut norm2 = 0.0;
        for i in k..m {
            norm2 += r.get(i, k).abs().powi(2);
        }
        let norm = norm2.sqrt();
        if norm == 0.0 {
            continue;
        }
        let x0 = r.get(k, k);
        let phase = if x0.abs() == 0.0 {
            Complex::new(1.0, 0.0)
        } else {
            x0.scale(1.0 / x0.abs())
        };
        let alpha = phase.scale(-norm);
        let mut v: Vec<Complex> = (k..m).map(|i| r.get(i, k)).collect();
        v[0] = v[0] - alpha;
        let vnorm2: f64 = v.iter().map(|z| z.abs().powi(2)).sum();
        if vnorm2 == 0.0 {
            continue;
        }
        for j in k..n {
            let mut dot = Complex::default();
            for (idx, i) in (k..m).enumerate() {
                dot = dot + v[idx].conj() * r.get(i, j);
            }
            let factor = dot.scale(2.0 / vnorm2);
            for (idx, i) in (k..m).enumerate() {
                let nv = r.get(i, j) - v[idx] * factor;
                r.set(i, j, nv);
            }
        }
        for i in 0..m {
            let mut dot = Complex::default();
            for (idx, j) in (k..m).enumerate() {
                dot = dot + q.get(i, j) * v[idx];
            }
            let factor = dot.scale(2.0 / vnorm2);
            for (idx, j) in (k..m).enumerate() {
                let nv = q.get(i, j) - factor * v[idx].conj();
                q.set(i, j, nv);
            }
        }
    }
    for j in 0..n {
        for i in (j + 1)..m {
            r.set(i, j, Complex::default());
        }
    }
    (q, r, perm)
}

fn mat_slice(m: &Mat, rows: usize, cols: usize) -> Mat {
    let mut out = Mat::zeros(rows, cols);
    for c in 0..cols.min(m.cols) {
        for r in 0..rows.min(m.rows) {
            out.set(r, c, m.get(r, c));
        }
    }
    out
}

/// Linear-algebra builtin `qr` with economy flag and optional 3rd permutation.
pub fn qr_with(
    a: &Value,
    nout: usize,
    econ: bool,
    vector: bool,
) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    let (rows, cols) = (m.rows, m.cols);
    let (q, r, perm) = if nout >= 3 {
        qr_pivoted(&m)
    } else {
        let qr = qr_factor(&m);
        (qr.q, qr.r, Vec::new())
    };
    let k = rows.min(cols);
    let q_out = if econ { mat_slice(&q, rows, k) } else { q };
    let r_out = if econ { mat_slice(&r, k, cols) } else { r };
    match nout {
        0 | 1 => Ok(vec![from_mat(r_out)]),
        2 => Ok(vec![from_mat(q_out), from_mat(r_out)]),
        _ => {
            let p_out = if vector {
                let data: Vec<Complex> = perm
                    .iter()
                    .map(|&idx| Complex::new((idx + 1) as f64, 0.0))
                    .collect();
                let n = data.len();
                from_mat(Mat {
                    rows: n,
                    cols: 1,
                    data,
                })
            } else {
                let mut p = Mat::zeros(cols, cols);
                for (col, &row) in perm.iter().enumerate() {
                    p.set(row, col, Complex::new(1.0, 0.0));
                }
                from_mat(p)
            };
            Ok(vec![from_mat(q_out), from_mat(r_out), p_out])
        }
    }
}

/// Linear-algebra builtin `chol` (upper triangular by default).
pub fn chol(a: &Value) -> Result<Value, AdytumError> {
    chol_with(a, false)
}

/// Cholesky factorization with lower/upper selection, returning `(R, p)`
/// where `p` is 0 for a positive definite matrix and otherwise the 1-based
/// index of the leading minor that fails (MATLAB `[R,p] = chol(A)`).
pub fn chol_with_p(a: &Value, lower: bool) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(nan_error("chol", "matrix must be square"));
    }
    let n = m.rows;
    let mut l = Mat::zeros(n, n);
    for i in 0..n {
        for j in 0..=i {
            let mut sum = m.get(i, j);
            for k in 0..j {
                sum = sum - l.get(i, k) * l.get(j, k).conj();
            }
            if i == j {
                if sum.re <= 0.0 || !sum.is_finite() {
                    // Failure at leading minor of order i+1: return the
                    // factor of the preceding leading submatrix and p.
                    let mut sub = Mat::zeros(i, i);
                    for r in 0..i {
                        for c in 0..i {
                            sub.set(r, c, m.get(r, c));
                        }
                    }
                    let lsub = chol_lower(&sub).unwrap_or_else(|_| Mat::zeros(i, i));
                    let r = if lower { lsub } else { lsub.ctranspose() };
                    return Ok(vec![from_mat(r), Value::scalar((i + 1) as f64)]);
                }
                l.set(i, j, Complex::new(sum.re.sqrt(), 0.0));
            } else {
                l.set(i, j, sum / l.get(j, j));
            }
        }
    }
    let r = if lower { l } else { l.ctranspose() };
    Ok(vec![from_mat(r), Value::scalar(0.0)])
}

/// Cholesky factorization with lower/upper selection.
pub fn chol_with(a: &Value, lower: bool) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    let l = chol_lower(&m)?;
    if lower {
        Ok(from_mat(l))
    } else {
        Ok(from_mat(l.ctranspose()))
    }
}

/// Linear-algebra builtin `eig`.
pub fn eig(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    if nout > 2 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "eig: at most two outputs ([V, D]) are supported",
        ));
    }
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "eig: matrix must be square",
        ));
    }
    let n = m.rows;
    let all_real_in = m.data.iter().all(|z| z.im == 0.0);
    if is_hermitian(&m) {
        let (mut vals, vecs) = eig_hermitian(&m);
        if nout >= 2 {
            let mut d = Mat::zeros(n, n);
            for i in 0..n {
                d.set(i, i, Complex::new(vals[i], 0.0));
            }
            return Ok(vec![from_mat(vecs), from_mat(d)]);
        }
        let data: Vec<Complex> = vals.drain(..).map(|x| Complex::new(x, 0.0)).collect();
        return Ok(vec![crate::vec_to_col(data)]);
    }
    let mut values = eig_general_values(&m)?;
    if all_real_in {
        for z in values.iter_mut() {
            if z.im.abs() <= 1e-14 * z.re.abs().max(1.0) {
                z.im = 0.0;
            }
        }
    }
    if nout >= 2 {
        let vecs = eig_general_vectors(&m, &values)?;
        let mut d = Mat::zeros(n, n);
        for i in 0..n {
            d.set(i, i, values[i]);
        }
        return Ok(vec![from_mat(vecs), from_mat(d)]);
    }
    Ok(vec![crate::vec_to_col(std::mem::take(&mut values))])
}

/// Generalized eigenvalues: `eig(A, B)` solves A*V = B*V*D (B nonsingular).
pub fn eig_generalized(a: &Value, b: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    let am = to_mat(a)?;
    let bm = to_mat(b)?;
    if !am.is_square() || !bm.is_square() || am.rows != bm.rows {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "eig: A and B must be square matrices of the same size",
        ));
    }
    let c = if bm.rows == 1 && bm.get(0, 0) != Complex::new(0.0, 0.0) {
        let scale = Complex::new(1.0, 0.0) / bm.get(0, 0);
        let mut out = Mat::zeros(am.rows, am.cols);
        for i in 0..am.data.len() {
            out.data[i] = am.data[i] * scale;
        }
        out
    } else {
        let lu = lu_factor(&bm);
        lu_solve_mat(&lu, &am)?
    };
    eig(&from_mat(c), nout)
}

fn hessenberg_with_q(a: &Mat) -> (Mat, Mat) {
    let n = a.rows;
    let mut h = a.clone();
    let mut q = Mat::identity(n);
    for k in 0..n.saturating_sub(2) {
        let mut norm2 = 0.0;
        for i in (k + 1)..n {
            norm2 += h.get(i, k).abs().powi(2);
        }
        let norm = norm2.sqrt();
        if norm == 0.0 {
            continue;
        }
        let x0 = h.get(k + 1, k);
        let phase = if x0.abs() == 0.0 {
            Complex::new(1.0, 0.0)
        } else {
            x0.scale(1.0 / x0.abs())
        };
        let alpha = phase.scale(-norm);
        let mut v: Vec<Complex> = (k + 1..n).map(|i| h.get(i, k)).collect();
        v[0] = v[0] - alpha;
        let vnorm2: f64 = v.iter().map(|z| z.abs().powi(2)).sum();
        if vnorm2 == 0.0 {
            continue;
        }
        for j in 0..n {
            let mut dot = Complex::default();
            for (idx, i) in (k + 1..n).enumerate() {
                dot = dot + v[idx].conj() * h.get(i, j);
            }
            let f = dot.scale(2.0 / vnorm2);
            for (idx, i) in (k + 1..n).enumerate() {
                let val = h.get(i, j) - v[idx] * f;
                h.set(i, j, val);
            }
        }
        for i in 0..n {
            let mut dot = Complex::default();
            for (idx, j) in (k + 1..n).enumerate() {
                dot = dot + h.get(i, j) * v[idx];
            }
            let f = dot.scale(2.0 / vnorm2);
            for (idx, j) in (k + 1..n).enumerate() {
                let val = h.get(i, j) - f * v[idx].conj();
                h.set(i, j, val);
            }
        }
        // Q = Q * M (right apply Householder on columns k+1..n).
        for i in 0..n {
            let mut dot = Complex::default();
            for (idx, j) in (k + 1..n).enumerate() {
                dot = dot + q.get(i, j) * v[idx];
            }
            let f = dot.scale(2.0 / vnorm2);
            for (idx, j) in (k + 1..n).enumerate() {
                let val = q.get(i, j) - f * v[idx].conj();
                q.set(i, j, val);
            }
        }
    }
    for j in 0..n {
        for i in (j + 2)..n {
            h.set(i, j, Complex::default());
        }
    }
    (q, h)
}

/// Linear-algebra builtin `hess`: `[P,H] = hess(A)` with P'*A*P = H.
pub fn hess(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "hess: matrix must be square",
        ));
    }
    let (q, h) = hessenberg_with_q(&m);
    if nout >= 2 {
        Ok(vec![from_mat(q), from_mat(h)])
    } else {
        Ok(vec![from_mat(h)])
    }
}

/// Reduces an isolated real 2×2 block to upper triangular form when its
/// eigenvalues are real; complex-conjugate pairs stay as a 2×2 block.
fn reduce_real_2x2(h: &mut Mat, u: &mut Mat, l: usize) {
    let a = h.get(l, l).re;
    let b = h.get(l, l + 1).re;
    let c = h.get(l + 1, l).re;
    let d = h.get(l + 1, l + 1).re;
    let disc = (a - d) * (a - d) + 4.0 * b * c;
    if disc < 0.0 || c.abs() <= 1e-15 {
        return;
    }
    let tr = a + d;
    let l1 = (tr + disc.sqrt()) * 0.5;
    let mut v0 = b;
    let mut v1 = l1 - a;
    let nrm = (v0 * v0 + v1 * v1).sqrt();
    if nrm < 1e-15 {
        v0 = 1.0;
        v1 = 0.0;
    } else {
        v0 /= nrm;
        v1 /= nrm;
    }
    let g00 = v0;
    let g10 = v1;
    let g01 = -v1;
    let g11 = v0;
    let z = Complex::default;
    for j in 0..h.cols {
        let r0 = h.get(l, j);
        let r1 = h.get(l + 1, j);
        h.set(l, j, r0.scale(g00) + r1.scale(g10));
        h.set(l + 1, j, r0.scale(g01) + r1.scale(g11));
    }
    for i in 0..h.rows {
        let c0 = h.get(i, l);
        let c1 = h.get(i, l + 1);
        h.set(i, l, c0.scale(g00) + c1.scale(g10));
        h.set(i, l + 1, c0.scale(g01) + c1.scale(g11));
    }
    for i in 0..u.rows {
        let c0 = u.get(i, l);
        let c1 = u.get(i, l + 1);
        u.set(i, l, c0.scale(g00) + c1.scale(g10));
        u.set(i, l + 1, c0.scale(g01) + c1.scale(g11));
    }
    h.set(l + 1, l, Complex::default());
    let _ = z;
}

/// Real Schur decomposition A = U*T*U^T with U orthogonal real and T upper
/// quasi-triangular (2×2 blocks for complex conjugate eigenvalue pairs).
fn real_schur_matrix(a: &Mat) -> (Mat, Mat) {
    let n = a.rows;
    if n == 0 {
        return (Mat::zeros(0, 0), Mat::zeros(0, 0));
    }
    if n == 1 {
        return (Mat::identity(1), a.clone());
    }
    let (mut u, mut h) = hessenberg_with_q(a);
    let mut hi = n;
    let max_iter = 200 * n + 200;
    let mut iter = 0usize;
    while hi > 1 {
        let sub = h.get(hi - 1, hi - 2).re.abs();
        let dd = h.get(hi - 1, hi - 1).re.abs() + h.get(hi - 2, hi - 2).re.abs();
        if sub <= 1e-14 * dd.max(1e-14) {
            h.set(hi - 1, hi - 2, Complex::default());
            hi -= 1;
            continue;
        }
        // Find the top of the unreduced bottom block.
        let mut l = hi - 1;
        while l > 0 {
            let s = h.get(l, l - 1).re.abs();
            let d = h.get(l, l).re.abs() + h.get(l - 1, l - 1).re.abs();
            if s <= 1e-14 * d.max(1e-14) {
                h.set(l, l - 1, Complex::default());
                break;
            }
            l -= 1;
        }
        if hi - l == 2 {
            reduce_real_2x2(&mut h, &mut u, l);
            hi = l;
            continue;
        }
        if iter >= max_iter {
            break;
        }
        iter += 1;
        let a11 = h.get(hi - 2, hi - 2).re;
        let a12 = h.get(hi - 2, hi - 1).re;
        let a21 = h.get(hi - 1, hi - 2).re;
        let a22 = h.get(hi - 1, hi - 1).re;
        let tr = a11 + a22;
        let det = a11 * a22 - a12 * a21;
        let s = hi - l;
        let mut b = Mat::zeros(s, s);
        for j in 0..s {
            for i in 0..s {
                b.set(i, j, h.get(l + i, l + j));
            }
        }
        let mut poly = mat_mul(&b, &b);
        for j in 0..s {
            for i in 0..s {
                let mut v = poly.get(i, j) - b.get(i, j).scale(tr);
                if i == j {
                    v = v + Complex::new(det, 0.0);
                }
                poly.set(i, j, v);
            }
        }
        let qr = qr_factor(&poly);
        let qb = qr.q;
        // Left multiply rows l..l+s by Qb^T.
        for j in 0..n {
            let old: Vec<Complex> = (0..s).map(|i| h.get(l + i, j)).collect();
            for i in 0..s {
                let mut acc = Complex::default();
                for k in 0..s {
                    acc = acc + qb.get(k, i).conj() * old[k];
                }
                h.set(l + i, j, acc);
            }
        }
        // Right multiply columns l..l+s by Qb.
        for i in 0..n {
            let old: Vec<Complex> = (0..s).map(|j| h.get(i, l + j)).collect();
            for j in 0..s {
                let mut acc = Complex::default();
                for k in 0..s {
                    acc = acc + old[k] * qb.get(k, j);
                }
                h.set(i, l + j, acc);
            }
        }
        for i in 0..n {
            let old: Vec<Complex> = (0..s).map(|j| u.get(i, l + j)).collect();
            for j in 0..s {
                let mut acc = Complex::default();
                for k in 0..s {
                    acc = acc + old[k] * qb.get(k, j);
                }
                u.set(i, l + j, acc);
            }
        }
    }
    for j in 0..n {
        for i in (j + 2)..n {
            h.set(i, j, Complex::default());
        }
    }
    for z in h.data.iter_mut() {
        z.im = 0.0;
    }
    for z in u.data.iter_mut() {
        z.im = 0.0;
    }
    (u, h)
}

/// Linear-algebra builtin `schur`: `[U,T] = schur(A)` with U'*A*U = T.
pub fn schur(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    schur_with(a, nout, false)
}

/// `schur` with the MATLAB `'complex'` option forcing complex Schur form.
pub fn schur_with(a: &Value, nout: usize, complex_form: bool) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "schur: matrix must be square",
        ));
    }
    let n = m.rows;
    if n == 0 {
        let t = Mat::zeros(0, 0);
        return Ok(if nout >= 2 {
            vec![from_mat(t.clone()), from_mat(t)]
        } else {
            vec![from_mat(t)]
        });
    }
    let all_real = m.data.iter().all(|z| z.im == 0.0);
    if all_real && !complex_form {
        let (u, t) = real_schur_matrix(&m);
        let uv = from_mat(u);
        let tv = from_mat(t);
        return Ok(if nout >= 2 { vec![uv, tv] } else { vec![tv] });
    }
    if is_hermitian(&m) {
        let (mut vals, vecs) = eig_hermitian(&m);
        let mut t = Mat::zeros(n, n);
        for i in 0..n {
            t.set(i, i, Complex::new(vals[i], 0.0));
        }
        vals.clear();
        let u = from_mat(vecs);
        let tv = from_mat(t);
        return Ok(if nout >= 2 { vec![u, tv] } else { vec![tv] });
    }
    let values = eig_general_values(&m)?;
    let v = eig_general_vectors(&m, &values)?;
    let qr = qr_factor(&v);
    let u = qr.q;
    let t = mat_mul(&mat_mul(&u.ctranspose(), &m), &u);
    let uv = from_mat(u);
    let tv = from_mat(t);
    if nout >= 2 {
        Ok(vec![uv, tv])
    } else {
        Ok(vec![tv])
    }
}

/// Completes the orthonormal columns of `base` to a `rows × target_cols`
/// orthonormal matrix (Gram-Schmidt over standard basis vectors).
fn complete_orthonormal(base: &Mat, target_cols: usize) -> Mat {
    let rows = base.rows;
    let mut cols: Vec<Vec<Complex>> = Vec::new();
    let mut scale = 1.0f64;
    for &z in &base.data {
        scale = scale.max(z.abs());
    }
    let tol = 1e-12 * scale;
    for c in 0..base.cols {
        if cols.len() >= target_cols {
            break;
        }
        let mut v: Vec<Complex> = (0..rows).map(|r| base.get(r, c)).collect();
        let nrm = v.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
        if nrm > tol && nrm > 0.0 {
            for z in v.iter_mut() {
                *z = z.scale(1.0 / nrm);
            }
            cols.push(v);
        }
    }
    for j in 0..rows {
        if cols.len() >= target_cols {
            break;
        }
        let mut v = vec![Complex::default(); rows];
        v[j] = Complex::new(1.0, 0.0);
        for _ in 0..2 {
            for c in &cols {
                let mut dot = Complex::default();
                for i in 0..rows {
                    dot = dot + c[i].conj() * v[i];
                }
                for i in 0..rows {
                    v[i] = v[i] - c[i] * dot;
                }
            }
        }
        let nrm = v.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
        if nrm > 1e-8 {
            for z in v.iter_mut() {
                *z = z.scale(1.0 / nrm);
            }
            cols.push(v);
        }
    }
    let mut out = Mat::zeros(rows, target_cols);
    for (c, col) in cols.iter().enumerate().take(target_cols) {
        for (r, z) in col.iter().enumerate() {
            out.set(r, c, *z);
        }
    }
    out
}

/// Linear-algebra builtin `svd` (full decomposition by default).
pub fn svd(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    svd_with(a, nout, false)
}

/// SVD with the MATLAB `'econ'`/`0` economy flag: full U/V unless `econ`.
pub fn svd_with(a: &Value, nout: usize, econ: bool) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    let (u, s, v) = svd_economy(&m);
    let k = s.len();
    if nout <= 1 {
        let data: Vec<Complex> = s.into_iter().map(|x| Complex::new(x, 0.0)).collect();
        return Ok(vec![crate::vec_to_col(data)]);
    }
    let (ufull, vfull, smat) = if econ {
        let mut smat = Mat::zeros(k, k);
        for i in 0..k {
            smat.set(i, i, Complex::new(s[i], 0.0));
        }
        (u, v, smat)
    } else {
        let ufull = complete_orthonormal(&u, m.rows);
        let vfull = complete_orthonormal(&v, m.cols);
        let mut smat = Mat::zeros(m.rows, m.cols);
        for i in 0..k.min(m.rows).min(m.cols) {
            smat.set(i, i, Complex::new(s[i], 0.0));
        }
        (ufull, vfull, smat)
    };
    if nout == 2 {
        return Ok(vec![from_mat(ufull), from_mat(smat)]);
    }
    Ok(vec![from_mat(ufull), from_mat(smat), from_mat(vfull)])
}

fn poly_times_x_minus(p: &[Complex], d: Complex) -> Vec<Complex> {
    let mut out = vec![Complex::default(); p.len() + 1];
    out[0] = p[0];
    for i in 1..p.len() {
        out[i] = p[i] - d * p[i - 1];
    }
    out[p.len()] = -(d * p[p.len() - 1]);
    out
}

/// Characteristic polynomial of a square matrix (descending coefficients,
/// leading coefficient 1) via the Hessenberg leading-principal recurrence.
pub fn charpoly(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "poly: matrix must be square",
        ));
    }
    let n = m.rows;
    if n == 0 {
        return Ok(from_mat(Mat {
            rows: 1,
            cols: 1,
            data: vec![Complex::new(1.0, 0.0)],
        }));
    }
    let h = hessenberg(&m);
    let mut polys: Vec<Vec<Complex>> = Vec::with_capacity(n + 1);
    polys.push(vec![Complex::new(1.0, 0.0)]);
    polys.push(vec![Complex::new(1.0, 0.0), -h.get(0, 0)]);
    for k in 2..=n {
        let d = h.get(k - 1, k - 1);
        let mut pk = poly_times_x_minus(&polys[k - 1], d);
        for i in 1..k {
            let hi = h.get(k - i - 1, k - 1);
            if hi.abs() == 0.0 {
                continue;
            }
            let mut prod = Complex::new(1.0, 0.0);
            for j0 in (k - i - 1)..(k - 1) {
                prod = prod * h.get(j0 + 1, j0);
            }
            let coef = hi * prod;
            if coef.abs() == 0.0 {
                continue;
            }
            let psmall = &polys[k - i - 1];
            let off = pk.len() - psmall.len();
            for (idx, c) in psmall.iter().enumerate() {
                pk[off + idx] = pk[off + idx] - coef * *c;
            }
        }
        polys.push(pk);
    }
    let out = polys.pop().unwrap();
    let cols = out.len();
    Ok(from_mat(Mat {
        rows: 1,
        cols,
        data: out,
    }))
}

fn mat_inv(a: &Mat) -> Result<Mat, AdytumError> {
    let n = a.rows;
    let lu = lu_factor(a);
    lu_solve_mat(&lu, &Mat::identity(n))
}

fn sqrtm_residual(s: &Mat, a: &Mat) -> f64 {
    let ss = mat_mul(s, s);
    let mut d2 = 0.0f64;
    for idx in 0..ss.data.len() {
        d2 += (ss.data[idx] - a.data[idx]).abs().powi(2);
    }
    let fro = a.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
    d2.sqrt() / fro.max(1.0)
}

/// Higham-scaled complex Denman-Beavers iteration.
fn sqrtm_db(a: &Mat, max_iter: usize) -> Result<Mat, AdytumError> {
    let n = a.rows;
    let fro = a.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
    let s = if fro > 0.0 {
        (fro.log2().ceil() as i32).max(0)
    } else {
        0
    };
    let scale = 2f64.powi(s);
    let mut y = a.clone();
    for z in y.data.iter_mut() {
        *z = z.scale(1.0 / scale);
    }
    let mut z = Mat::identity(n);
    for _ in 0..max_iter {
        let zinv = mat_inv(&z)?;
        let yinv = mat_inv(&y)?;
        let mut yn = vec![Complex::default(); n * n];
        let mut zn = vec![Complex::default(); n * n];
        for idx in 0..n * n {
            yn[idx] = (y.data[idx] + zinv.data[idx]).scale(0.5);
            zn[idx] = (z.data[idx] + yinv.data[idx]).scale(0.5);
        }
        let mut d2 = 0.0f64;
        for idx in 0..n * n {
            d2 += (yn[idx] - y.data[idx]).abs().powi(2);
        }
        let delta = d2.sqrt();
        let nrm = yn.iter().map(|w| w.abs().powi(2)).sum::<f64>().sqrt();
        y.data = yn;
        z.data = zn;
        if delta <= 100.0 * f64::EPSILON * nrm {
            break;
        }
    }
    let fac = 2f64.powf(s as f64 / 2.0);
    for v in y.data.iter_mut() {
        *v = v.scale(fac);
    }
    Ok(y)
}

fn sqrtm_matrix_iter(a: &Mat, max_iter: usize) -> Result<Mat, AdytumError> {
    let n = a.rows;
    if n == 0 {
        return Ok(Mat::zeros(0, 0));
    }
    if n == 1 {
        return Ok(Mat {
            rows: 1,
            cols: 1,
            data: vec![a.get(0, 0).sqrt()],
        });
    }
    if max_iter == 0 {
        return Err(numerical_failure("sqrtm: iteration budget is zero"));
    }
    if let Ok(s) = sqrtm_db(a, max_iter) {
        if sqrtm_residual(&s, a) <= 1e-8 {
            return Ok(s);
        }
    }
    // Fallback for matrices with eigenvalues on the negative real axis:
    // principal square root through the eigendecomposition.
    if let Ok(vals) = eig_general_values(a) {
        if let Ok(v) = eig_general_vectors(a, &vals) {
            if let Ok(vinv) = mat_inv(&v) {
                let mut d = Mat::zeros(n, n);
                for i in 0..n {
                    d.set(i, i, vals[i].sqrt());
                }
                let s = mat_mul(&mat_mul(&v, &d), &vinv);
                if sqrtm_residual(&s, a) <= 1e-8 {
                    return Ok(s);
                }
            }
        }
    }
    Err(numerical_failure(
        "sqrtm: no square root converged within residual 1e-8",
    ))
}

/// Matrix square root (principal branch) of a square matrix.
pub(crate) fn sqrtm_matrix(a: &Mat) -> Result<Mat, AdytumError> {
    sqrtm_matrix_iter(a, 100)
}

/// Linear-algebra builtin `sqrtm`.
pub fn sqrtm(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "sqrtm: matrix must be square",
        ));
    }
    let mut s = sqrtm_matrix(&m)?;
    let small = s
        .data
        .iter()
        .all(|z| z.im.abs() <= 1e-12 * z.re.abs().max(1.0));
    if small {
        for z in s.data.iter_mut() {
            z.im = 0.0;
        }
    }
    Ok(from_mat(s))
}

/// Linear-algebra builtin `kron`.
pub fn kron(a: &Value, b: &Value) -> Result<Value, AdytumError> {
    let x = to_mat(a)?;
    let y = to_mat(b)?;
    let mut out = Mat::zeros(x.rows * y.rows, x.cols * y.cols);
    for cx in 0..x.cols {
        for cy in 0..y.cols {
            for rx in 0..x.rows {
                for ry in 0..y.rows {
                    let v = x.get(rx, cx) * y.get(ry, cy);
                    out.set(rx * y.rows + ry, cx * y.cols + cy, v);
                }
            }
        }
    }
    Ok(from_mat(out))
}

/// LU solve that tolerates singular matrices (MATLAB `\` warning + Inf/NaN).
fn lu_solve_vec_relaxed(lu: &Lu, b: &[Complex]) -> Vec<Complex> {
    let n = lu.lu.rows;
    let is_real = b.iter().all(|z| z.im == 0.0) && lu.lu.data.iter().all(|z| z.im == 0.0);
    if is_real {
        let mut y: Vec<f64> = (0..n).map(|i| b[lu.perm[i]].re).collect();
        for i in 0..n {
            for k in 0..i {
                y[i] -= lu.lu.get(i, k).re * y[k];
            }
        }
        for i in (0..n).rev() {
            let mut acc = y[i];
            for k in (i + 1)..n {
                acc -= lu.lu.get(i, k).re * y[k];
            }
            let pivot = lu.lu.get(i, i).re;
            y[i] = if pivot == 0.0 { acc / 0.0 } else { acc / pivot };
        }
        return y.into_iter().map(|v| Complex::new(v, 0.0)).collect();
    }
    let mut y: Vec<Complex> = (0..n).map(|i| b[lu.perm[i]]).collect();
    for i in 0..n {
        for k in 0..i {
            y[i] = y[i] - lu.lu.get(i, k) * y[k];
        }
    }
    for i in (0..n).rev() {
        let mut acc = y[i];
        for k in (i + 1)..n {
            acc = acc - lu.lu.get(i, k) * y[k];
        }
        let pivot = lu.lu.get(i, i);
        if pivot.abs() == 0.0 {
            y[i] = Complex::new(acc.re / 0.0, acc.im / 0.0);
        } else {
            y[i] = acc / pivot;
        }
    }
    y
}

/// LU solve that tolerates singular matrices (MATLAB `\` warning + Inf/NaN).
pub(crate) fn lu_solve_mat_relaxed(lu: &Lu, b: &Mat) -> Result<Mat, AdytumError> {
    let n = lu.lu.rows;
    let mut out = Mat::zeros(n, b.cols);
    for c in 0..b.cols {
        let rhs: Vec<Complex> = (0..n).map(|r| b.get(r, c)).collect();
        let sol = lu_solve_vec_relaxed(lu, &rhs);
        for r in 0..n {
            out.set(r, c, sol[r]);
        }
    }
    Ok(out)
}

/// QR least-squares solve for tall systems (`m >= n`).
pub(crate) fn qr_solve_lstsq(a: &Mat, b: &Mat) -> Result<Mat, AdytumError> {
    lstsq_qr(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use adytum_core::{Dims, NumericArray};

    fn dmat(data: &[f64], r: usize, c: usize) -> Value {
        Value::Double(NumericArray::from_column_major(
            Dims::matrix(r, c),
            data.to_vec(),
        ))
    }

    fn expect_double(v: &Value) -> Vec<f64> {
        match v {
            Value::Double(a) => a.data().to_vec(),
            other => panic!("expected real double, got {:?}", other),
        }
    }

    #[test]
    fn inv_det_lu() {
        let a = dmat(&[1.0, 2.0, 3.0, 4.0], 2, 2);
        assert_eq!(det(&a).unwrap().as_f64(), Some(-2.0));
        let ai = inv(&a).unwrap();
        let d = expect_double(&ai);
        assert!((d[0] + 2.0).abs() < 1e-12);
        assert!((d[1] - 1.0).abs() < 1e-12);
        let parts = lu(&a, 3).unwrap();
        // L*U == P*A
        let l = to_mat(&parts[0]).unwrap();
        let u = to_mat(&parts[1]).unwrap();
        let p = to_mat(&parts[2]).unwrap();
        let lu_m = mat_mul(&l, &u);
        let pa = mat_mul(&p, &to_mat(&a).unwrap());
        for i in 0..4 {
            assert!((lu_m.data[i] - pa.data[i]).abs() < 1e-12);
        }
    }

    #[test]
    fn qr_and_lstsq() {
        let a = dmat(&[1.0, 1.0, 1.0, 2.0, 3.0, 4.0], 3, 2);
        let parts = qr(&a, 2).unwrap();
        let q = to_mat(&parts[0]).unwrap();
        let r = to_mat(&parts[1]).unwrap();
        let qr_m = mat_mul(&q, &r);
        let a_m = to_mat(&a).unwrap();
        for i in 0..6 {
            assert!((qr_m.data[i] - a_m.data[i]).abs() < 1e-12);
        }
        let b = dmat(&[1.0, 2.0, 3.0], 3, 1);
        let x = crate::ops::mldivide(&a, &b).unwrap();
        let xd = expect_double(&x);
        // Column-major data: A = [[1,2],[1,3],[1,4]], b = [1;2;3].
        assert!((xd[0] + 1.0).abs() < 1e-10, "x0={}", xd[0]);
        assert!((xd[1] - 1.0).abs() < 1e-10, "x1={}", xd[1]);
    }

    #[test]
    fn cholesky_and_svd() {
        let a = dmat(&[4.0, 2.0, 2.0, 3.0], 2, 2);
        let r = chol(&a).unwrap();
        let rm = to_mat(&r).unwrap();
        let prod = mat_mul(&rm.ctranspose(), &rm);
        let am = to_mat(&a).unwrap();
        for i in 0..4 {
            assert!((prod.data[i] - am.data[i]).abs() < 1e-12);
        }
        let sv = svd(&a, 1).unwrap();
        let svals = expect_double(&sv[0]);
        assert_eq!(svals.len(), 2);
        assert!(svals[0] >= svals[1]);
        let parts = svd(&a, 3).unwrap();
        let u = to_mat(&parts[0]).unwrap();
        let s = to_mat(&parts[1]).unwrap();
        let v = to_mat(&parts[2]).unwrap();
        let recomposed = mat_mul(&mat_mul(&u, &s), &v.ctranspose());
        for i in 0..4 {
            assert!((recomposed.data[i] - am.data[i]).abs() < 1e-10);
        }
    }

    #[test]
    fn eig_symmetric_and_general() {
        let a = dmat(&[2.0, 1.0, 1.0, 2.0], 2, 2);
        let vals = expect_double(&eig(&a, 1).unwrap()[0]);
        let mut sorted = vals.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!((sorted[0] - 1.0).abs() < 1e-10);
        assert!((sorted[1] - 3.0).abs() < 1e-10);
        let rot = dmat(&[0.0, 1.0, -1.0, 0.0], 2, 2);
        let g_vals = eig(&rot, 1).unwrap()[0].clone();
        match g_vals {
            Value::Complex(c) => {
                let data = c.data();
                let mut imags: Vec<f64> = data.iter().map(|z| z.im).collect();
                imags.sort_by(|a, b| a.partial_cmp(b).unwrap());
                assert!((imags[0] + 1.0).abs() < 1e-8);
                assert!((imags[1] - 1.0).abs() < 1e-8);
            }
            other => panic!("expected complex eigenvalues, got {:?}", other),
        }
    }

    #[test]
    fn rank_pinv_null_orth() {
        let a = dmat(&[1.0, 2.0, 2.0, 4.0], 2, 2);
        assert_eq!(rank(&a).unwrap().as_f64(), Some(1.0));
        let p = pinv(&a).unwrap();
        let pm = to_mat(&p).unwrap();
        let a_m = to_mat(&a).unwrap();
        let apa = mat_mul(&mat_mul(&a_m, &pm), &a_m);
        for i in 0..4 {
            assert!((apa.data[i] - a_m.data[i]).abs() < 1e-10);
        }
        let n = null_space(&a).unwrap();
        let nm = to_mat(&n).unwrap();
        assert_eq!(nm.cols, 1);
        let prod = mat_mul(&a_m, &nm);
        assert!(prod.data.iter().all(|z| z.abs() < 1e-10));
        let o = orth(&a).unwrap();
        assert_eq!(o.dims().cols(), 1);
    }

    fn mat_rows(rows: usize, cols: usize, row_major: &[f64]) -> Mat {
        let mut m = Mat::zeros(rows, cols);
        for r in 0..rows {
            for c in 0..cols {
                m.set(r, c, Complex::new(row_major[r * cols + c], 0.0));
            }
        }
        m
    }

    fn sort_by_re(mut v: Vec<Complex>) -> Vec<Complex> {
        v.sort_by(|a, b| {
            a.re.partial_cmp(&b.re)
                .unwrap()
                .then(a.im.partial_cmp(&b.im).unwrap())
        });
        v
    }

    #[test]
    fn eig_general_a1_similarity_3() {
        let a = mat_rows(3, 3, &[1.5, 0.5, -0.5, -0.5, 2.5, 0.5, -1.0, 1.0, 2.0]);
        let vals = sort_by_re(eig_general_values(&a).unwrap());
        assert_eq!(vals.len(), 3);
        for (got, want) in vals.iter().zip([1.0f64, 2.0, 3.0]) {
            assert!((got.re - want).abs() < 1e-10, "re {} vs {}", got.re, want);
            assert!(got.im.abs() < 1e-12, "im {}", got.im);
        }
    }

    #[test]
    fn eig_general_a2_similarity_5() {
        let a = mat_rows(
            5,
            5,
            &[
                3.0, -2.0, 2.0, -2.0, 2.0, -0.5, 1.5, 0.5, -0.5, 0.5, 0.5, -0.5, 2.5, 0.5, -0.5,
                -0.5, 0.5, -0.5, 3.5, 0.5, 0.5, -0.5, 0.5, -0.5, 4.5,
            ],
        );
        let vals = sort_by_re(eig_general_values(&a).unwrap());
        assert_eq!(vals.len(), 5);
        for (i, got) in vals.iter().enumerate() {
            let want = (i + 1) as f64;
            assert!(
                ((got.re - want) / want.max(1.0)).abs() < 1e-8,
                "re {} vs {}",
                got.re,
                want
            );
            assert!(got.im.abs() < 1e-8, "im {}", got.im);
        }
    }

    #[test]
    fn eig_general_a3_companion() {
        let a = mat_rows(3, 3, &[6.0, -11.0, 6.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0]);
        let vals = sort_by_re(eig_general_values(&a).unwrap());
        for (got, want) in vals.iter().zip([1.0f64, 2.0, 3.0]) {
            assert!((got.re - want).abs() < 1e-9, "re {} vs {}", got.re, want);
            assert!(got.im.abs() < 1e-9, "im {}", got.im);
        }
    }

    #[test]
    fn eig_general_a4_lcg_identities() {
        let n = 80usize;
        let mut state: u64 = 12345;
        let mut raw = vec![0.0f64; n * n];
        for v in raw.iter_mut() {
            state = state.wrapping_mul(1103515245).wrapping_add(12345) & 0x7fff_ffff;
            *v = (state as f64) / (0x7fff_ffff as f64) * 2.0 - 1.0;
        }
        // Symmetrise (normal matrix) so the Schur identity sum|lambda|^2 == ||A||_F^2 holds.
        let mut a = Mat::zeros(n, n);
        for c in 0..n {
            for r in 0..n {
                let v = 0.5 * (raw[r * n + c] + raw[c * n + r]);
                a.set(r, c, Complex::new(v, 0.0));
            }
        }
        let vals = eig_general_values(&a).unwrap();
        assert_eq!(vals.len(), n);
        let fro2: f64 = a.data.iter().map(|z| z.abs().powi(2)).sum();
        let fro = fro2.sqrt();
        let trace: Complex = (0..n).fold(Complex::default(), |acc, i| acc + a.get(i, i));
        let sum: Complex = vals.iter().fold(Complex::default(), |acc, z| acc + *z);
        assert!(
            ((sum - trace).abs()) < 1e-8 * fro,
            "trace {} vs {}",
            sum.re,
            trace.re
        );
        let det_val = crate::decomp::det(&from_mat(a.clone()))
            .unwrap()
            .as_f64()
            .unwrap();
        let prod: Complex = vals.iter().fold(Complex::new(1.0, 0.0), |acc, z| acc * *z);
        assert!(
            (prod.re - det_val).abs() / det_val.abs().max(1.0) < 1e-8,
            "det {} vs {}",
            prod.re,
            det_val
        );
        let sum_abs2: f64 = vals.iter().map(|z| z.abs().powi(2)).sum();
        assert!(
            (sum_abs2 - fro2).abs() < 1e-8 * fro2,
            "sum|λ|² {} vs {}",
            sum_abs2,
            fro2
        );
    }

    #[test]
    fn eig_general_a5_special_shapes() {
        let z = eig_general_values(&Mat::zeros(3, 3)).unwrap();
        assert!(z.iter().all(|v| v.abs() < 1e-12));
        let ident = eig_general_values(&Mat::identity(3)).unwrap();
        assert!(
            ident
                .iter()
                .all(|v| (v.re - 1.0).abs() < 1e-12 && v.im.abs() < 1e-12)
        );
        let tri = mat_rows(3, 3, &[1.0, 2.0, 3.0, 0.0, 4.0, 5.0, 0.0, 0.0, 6.0]);
        let tv = sort_by_re(eig_general_values(&tri).unwrap());
        for (got, want) in tv.iter().zip([1.0f64, 4.0, 6.0]) {
            assert!((got.re - want).abs() < 1e-10);
            assert!(got.im.abs() < 1e-10);
        }
        let cyc = mat_rows(3, 3, &[0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0]);
        let cv = sort_by_re(eig_general_values(&cyc).unwrap());
        let w3 = 0.8660254037844386f64;
        assert!((cv[0].re + 0.5).abs() < 1e-10 && (cv[0].im.abs() - w3).abs() < 1e-9);
        assert!((cv[1].re + 0.5).abs() < 1e-10 && (cv[1].im.abs() - w3).abs() < 1e-9);
        assert!((cv[2].re - 1.0).abs() < 1e-10 && cv[2].im.abs() < 1e-10);
    }

    #[test]
    fn eig_general_a6_bad_scaling() {
        let a = mat_rows(3, 3, &[1.5, 5e-7, -5e5, -5e5, 2.5, 5e11, -1e-6, 1e-12, 2.0]);
        let vals = sort_by_re(eig_general_values(&a).unwrap());
        for (got, want) in vals.iter().zip([1.0f64, 2.0, 3.0]) {
            assert!((got.re - want).abs() < 1e-8, "re {} vs {}", got.re, want);
            assert!(got.im.abs() < 1e-8, "im {}", got.im);
        }
    }

    #[test]
    fn eig_general_a7_budget_exhausted() {
        let a = mat_rows(3, 3, &[1.5, 0.5, -0.5, -0.5, 2.5, 0.5, -1.0, 1.0, 2.0]);
        let h = hessenberg(&balance(&a));
        let err = eig_qr_iter(&h, 0).unwrap_err();
        assert!(err.to_string().contains("eig"), "{}", err);
    }

    fn fro(m: &Mat) -> f64 {
        m.data.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt()
    }

    fn rel_eig_residual(a: &Mat) -> f64 {
        let val = from_mat(a.clone());
        let out = eig(&val, 2).unwrap();
        let v = to_mat(&out[0]).unwrap();
        let d = to_mat(&out[1]).unwrap();
        let av = mat_mul(a, &v);
        let vd = mat_mul(&v, &d);
        let mut res = Mat::zeros(a.rows, a.cols);
        for idx in 0..res.data.len() {
            res.data[idx] = av.data[idx] - vd.data[idx];
        }
        fro(&res) / fro(a).max(1.0)
    }

    fn lcg_sym(n: usize, seed: u64) -> Mat {
        let mut state = seed;
        let mut raw = vec![0.0f64; n * n];
        for v in raw.iter_mut() {
            state = state.wrapping_mul(1103515245).wrapping_add(12345) & 0x7fff_ffff;
            *v = (state as f64) / (0x7fff_ffff as f64) * 2.0 - 1.0;
        }
        let mut a = Mat::zeros(n, n);
        for c in 0..n {
            for r in 0..n {
                let v = 0.5 * (raw[r * n + c] + raw[c * n + r]);
                a.set(r, c, Complex::new(v, 0.0));
            }
        }
        a
    }

    #[test]
    fn eig_vectors_b1_similarity_3() {
        let a = mat_rows(3, 3, &[1.5, 0.5, -0.5, -0.5, 2.5, 0.5, -1.0, 1.0, 2.0]);
        assert!(rel_eig_residual(&a) < 1e-10);
    }

    #[test]
    fn eig_vectors_b2_lcg_80() {
        let a = lcg_sym(80, 12345);
        assert!(rel_eig_residual(&a) < 1e-9);
    }

    #[test]
    fn eig_vectors_b3_repeated() {
        let a = mat_rows(3, 3, &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0]);
        assert!(rel_eig_residual(&a) < 1e-12);
        let vals = expect_double(&eig(&from_mat(a), 1).unwrap()[0]);
        let ones = vals.iter().filter(|v| (**v - 1.0).abs() < 1e-12).count();
        assert_eq!(ones, 2);
    }

    #[test]
    fn eig_vectors_b4_jordan() {
        let a = mat_rows(2, 2, &[1.0, 1.0, 0.0, 1.0]);
        assert!(rel_eig_residual(&a) < 1e-8);
    }

    #[test]
    fn eig_vectors_b5_complex_pair() {
        let a = mat_rows(2, 2, &[1.0, 1.0, -1.0, 1.0]);
        let out = eig(&from_mat(a.clone()), 1).unwrap();
        match &out[0] {
            Value::Complex(c) => {
                let mut re: Vec<f64> = c.data().iter().map(|z| z.re).collect();
                let mut im: Vec<f64> = c.data().iter().map(|z| z.im).collect();
                re.sort_by(|a, b| a.partial_cmp(b).unwrap());
                im.sort_by(|a, b| a.partial_cmp(b).unwrap());
                assert!((re[0] - 1.0).abs() < 1e-10 && (re[1] - 1.0).abs() < 1e-10);
                assert!((im[0] + 1.0).abs() < 1e-10 && (im[1] - 1.0).abs() < 1e-10);
            }
            other => panic!("expected complex, got {:?}", other),
        }
        assert!(rel_eig_residual(&a) < 1e-10);
    }

    #[test]
    fn eig_vectors_b6_symmetric_real() {
        let a = mat_rows(2, 2, &[2.0, 1.0, 1.0, 2.0]);
        let out = eig(&from_mat(a), 1).unwrap();
        assert!(matches!(out[0], Value::Double(_)));
    }

    #[test]
    fn eig_vectors_b7_bad_residual_is_err() {
        let a = mat_rows(2, 2, &[1.0, 0.0, 0.0, 2.0]);
        let bogus = [Complex::new(1.0, 0.0), Complex::new(10.0, 0.0)];
        assert!(eig_general_vectors(&a, &bogus).is_err());
        // nargout >= 3 is rejected
        assert!(eig(&from_mat(a), 3).is_err());
    }

    #[test]
    fn charpoly_c6_diag_123() {
        let a = mat_rows(3, 3, &[1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0]);
        let cp = expect_double(&charpoly(&from_mat(a)).unwrap());
        let want = [1.0, -6.0, 11.0, -6.0];
        assert_eq!(cp.len(), 4);
        for i in 0..4 {
            assert!((cp[i] - want[i]).abs() < 1e-10, "cp[{}] = {}", i, cp[i]);
        }
    }

    #[test]
    fn charpoly_c7_diag_235() {
        let a = mat_rows(3, 3, &[2.0, 0.0, 0.0, 0.0, 3.0, 0.0, 0.0, 0.0, 5.0]);
        let cp = expect_double(&charpoly(&from_mat(a)).unwrap());
        let want = [1.0, -10.0, 31.0, -30.0];
        for i in 0..4 {
            assert!((cp[i] - want[i]).abs() < 1e-10, "cp[{}] = {}", i, cp[i]);
        }
    }

    #[test]
    fn charpoly_similarity_3() {
        let a = mat_rows(3, 3, &[1.5, 0.5, -0.5, -0.5, 2.5, 0.5, -1.0, 1.0, 2.0]);
        let cp = expect_double(&charpoly(&from_mat(a)).unwrap());
        let want = [1.0, -6.0, 11.0, -6.0];
        for i in 0..4 {
            assert!((cp[i] - want[i]).abs() < 1e-8, "cp[{}] = {}", i, cp[i]);
        }
    }

    #[test]
    fn charpoly_c8_lcg_identities() {
        let n = 80usize;
        let a = lcg_sym(n, 12345);
        let cp = expect_double(&charpoly(&from_mat(a.clone())).unwrap());
        assert_eq!(cp.len(), n + 1);
        assert!((cp[0] - 1.0).abs() < 1e-12);
        let trace: f64 = (0..n).map(|i| a.get(i, i).re).sum();
        assert!(
            (cp[1] + trace).abs() < 1e-6 * trace.abs().max(1.0),
            "cp1 {} trace {}",
            cp[1],
            trace
        );
        let det_val = det(&from_mat(a.clone())).unwrap().as_f64().unwrap();
        let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
        assert!((cp[n] - sign * det_val).abs() / det_val.abs().max(1.0) < 1e-6);
    }

    #[test]
    fn sqrtm_d6_zero_iter() {
        let a = mat_rows(2, 2, &[4.0, 0.0, 0.0, 9.0]);
        assert!(sqrtm_matrix_iter(&a, 0).is_err());
        let ok = sqrtm_matrix(&a).unwrap();
        assert!((ok.get(0, 0).re - 2.0).abs() < 1e-10 && (ok.get(1, 1).re - 3.0).abs() < 1e-10);
    }

    #[test]
    fn kron_basic() {
        let a = dmat(&[1.0, 2.0], 1, 2);
        let b = dmat(&[1.0, 2.0, 3.0, 4.0], 2, 2);
        let k = kron(&a, &b).unwrap();
        assert_eq!(k.dims().as_slice(), &[2, 4]);
    }
}
