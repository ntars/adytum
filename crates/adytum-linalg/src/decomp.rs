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


// ---------------------------------------------------------------------------
// Generalized Schur decomposition (QZ)
// ---------------------------------------------------------------------------

/// Left Givens transformation `G = [[c, s], [-conj(s), c]]` on rows i,j.
fn qz_left_apply(h: &mut Mat, t: &mut Mat, q: &mut Mat, i: usize, j: usize, c: f64, s: Complex) {
    let cc = Complex::new(c, 0.0);
    let sc = s.conj();
    for col in 0..h.cols {
        let hi = h.get(i, col);
        let hj = h.get(j, col);
        h.set(i, col, cc * hi + s * hj);
        h.set(j, col, -sc * hi + cc * hj);
    }
    for col in 0..t.cols {
        let ti = t.get(i, col);
        let tj = t.get(j, col);
        t.set(i, col, cc * ti + s * tj);
        t.set(j, col, -sc * ti + cc * tj);
    }
    for row in 0..q.rows {
        let qi = q.get(row, i);
        let qj = q.get(row, j);
        q.set(row, i, cc * qi + sc * qj);
        q.set(row, j, -s * qi + cc * qj);
    }
}

/// Right Givens transformation on columns i,j (H <- H*G, Z <- Z*G).
fn qz_right_apply(h: &mut Mat, t: &mut Mat, z: &mut Mat, i: usize, j: usize, c: f64, s: Complex) {
    let cc = Complex::new(c, 0.0);
    let sc = s.conj();
    for row in 0..h.rows {
        let hi = h.get(row, i);
        let hj = h.get(row, j);
        h.set(row, i, cc * hi - sc * hj);
        h.set(row, j, s * hi + cc * hj);
    }
    for row in 0..t.rows {
        let ti = t.get(row, i);
        let tj = t.get(row, j);
        t.set(row, i, cc * ti - sc * tj);
        t.set(row, j, s * ti + cc * tj);
    }
    for row in 0..z.rows {
        let zi = z.get(row, i);
        let zj = z.get(row, j);
        z.set(row, i, cc * zi - sc * zj);
        z.set(row, j, s * zi + cc * zj);
    }
}

/// Reduce (H,T) so H is upper Hessenberg and T is upper triangular while
/// preserving A = Q*H*Z^H, B = Q*T*Z^H.
fn qz_reduce_ht(h: &mut Mat, t: &mut Mat, q: &mut Mat, z: &mut Mat, n: usize) {
    if n < 3 {
        return;
    }
    for j in 0..(n - 2) {
        for i in (j + 2..n).rev() {
            let (c, s) = givens_cs(h.get(i - 1, j), h.get(i, j));
            qz_left_apply(h, t, q, i - 1, i, c, s);
            h.set(i, j, Complex::default());

            let a = t.get(i, i - 1);
            let b = t.get(i, i);
            let (c, s) = givens_cs(b, a);
            qz_right_apply(h, t, z, i - 1, i, c, s);
            t.set(i, i - 1, Complex::default());
        }
    }
    for i in 2..n {
        for j in 0..(i - 1) {
            h.set(i, j, Complex::default());
        }
    }
}

fn qz_max_entry(m: &Mat) -> f64 {
    m.data.iter().map(|z| z.abs()).fold(0.0, f64::max)
}

fn qz_complex_core(a: &Mat, b: &Mat) -> (Mat, Mat, Mat, Mat) {
    let n = a.rows;
    if n == 0 {
        return (Mat::zeros(0, 0), Mat::zeros(0, 0), Mat::zeros(0, 0), Mat::zeros(0, 0));
    }
    let qr = qr_factor(b);
    let q0 = qr.q;
    let mut t = qr.r;
    let mut q = q0.clone();
    let mut h = mat_mul(&q.ctranspose(), a);
    let mut z = Mat::identity(n);
    qz_reduce_ht(&mut h, &mut t, &mut q, &mut z, n);

    let h_scale = qz_max_entry(&h).max(qz_max_entry(a));
    let t_scale = qz_max_entry(&t).max(qz_max_entry(b));
    let rel_h = 1e-14;
    let rel_t = 1e-14;
    let maxit = 400usize.saturating_mul(n).saturating_add(200);
    let ilo = 0usize;
    let mut ihi = n - 1;
    let mut it = 0usize;
    while ihi > ilo {
        let tol_h = rel_h
            * (h.get(ihi - 1, ihi - 1).abs()
                + h.get(ihi, ihi).abs()
                + 1e-300)
            + h_scale * f64::MIN_POSITIVE;
        if h.get(ihi, ihi - 1).abs() <= tol_h {
            h.set(ihi, ihi - 1, Complex::default());
            ihi -= 1;
            continue;
        }
        let tol_t = rel_t * (t_scale + 1e-300);
        if t.get(ihi, ihi).abs() <= tol_t {
            let bv = h.get(ihi, ihi);
            let av = h.get(ihi, ihi - 1);
            if av.abs() != 0.0 {
                let (c, s) = givens_cs(bv, av);
                qz_right_apply(&mut h, &mut t, &mut z, ihi - 1, ihi, c, s);
                h.set(ihi, ihi - 1, Complex::default());
            }
            t.set(ihi, ihi - 1, Complex::default());
            t.set(ihi, ihi, Complex::default());
            ihi -= 1;
            continue;
        }
        if it >= maxit {
            break;
        }

        let h11 = h.get(ihi - 1, ihi - 1);
        let h12 = h.get(ihi - 1, ihi);
        let h21 = h.get(ihi, ihi - 1);
        let h22 = h.get(ihi, ihi);
        let t11 = t.get(ihi - 1, ihi - 1);
        let t12 = t.get(ihi - 1, ihi);
        let t22 = t.get(ihi, ihi);
        let scale = h11
            .abs()
            .max(h12.abs())
            .max(h21.abs())
            .max(h22.abs())
            .max(t11.abs())
            .max(t12.abs())
            .max(t22.abs());
        let (h11s, h12s, h21s, h22s, t11s, t12s, t22s) = if scale > 0.0 {
            let inv = 1.0 / scale;
            (
                h11.scale(inv),
                h12.scale(inv),
                h21.scale(inv),
                h22.scale(inv),
                t11.scale(inv),
                t12.scale(inv),
                t22.scale(inv),
            )
        } else {
            (
                Complex::default(),
                Complex::default(),
                Complex::default(),
                Complex::default(),
                Complex::default(),
                Complex::default(),
                Complex::default(),
            )
        };
        let ref_shift = if t22s.abs() > 1e-300 {
            h22s / t22s
        } else {
            Complex::default()
        };
        let qa = t11s * t22s;
        let qb = -((h11s * t22s) + (t11s * h22s) - (t12s * h21s));
        let qc = h11s * h22s - h12s * h21s;
        let epsq = 1e-14 * qa.abs().max(qb.abs()).max(qc.abs()).max(1e-300);
        let mut cands: Vec<Complex> = Vec::new();
        if qa.abs() > epsq {
            let disc = (qb * qb - (qa * qc).scale(4.0)).sqrt();
            let den = qa.scale(2.0);
            cands.push((-qb + disc) / den);
            cands.push((-qb - disc) / den);
        } else if qb.abs() > epsq {
            cands.push(-qc / qb);
        } else {
            cands.push(ref_shift);
        }
        let mut mu = cands[0];
        let mut best = (mu - ref_shift).abs();
        for &cand in cands.iter().skip(1) {
            let d = (cand - ref_shift).abs();
            if d < best {
                best = d;
                mu = cand;
            }
        }

        let x0 = h.get(ilo, ilo) - mu * t.get(ilo, ilo);
        let x1 = h.get(ilo + 1, ilo);
        let (c, s) = givens_cs(x0, x1);
        qz_left_apply(&mut h, &mut t, &mut q, ilo, ilo + 1, c, s);
        for k in ilo..ihi {
            let a = t.get(k + 1, k);
            let b = t.get(k + 1, k + 1);
            let (c, s) = givens_cs(b, a);
            qz_right_apply(&mut h, &mut t, &mut z, k, k + 1, c, s);
            t.set(k + 1, k, Complex::default());
            if k < ihi - 1 {
                let a = h.get(k + 1, k);
                let b = h.get(k + 2, k);
                let (c, s) = givens_cs(a, b);
                qz_left_apply(&mut h, &mut t, &mut q, k + 1, k + 2, c, s);
                h.set(k + 2, k, Complex::default());
            }
        }
        it += 1;
    }
    (h, t, q, z)
}

fn qz_real_core(a: &Mat, b: &Mat) -> (Mat, Mat, Mat, Mat) {
    let n = a.rows;
    if n == 0 {
        return (Mat::zeros(0, 0), Mat::zeros(0, 0), Mat::zeros(0, 0), Mat::zeros(0, 0));
    }
    let qr = qr_factor(b);
    let q0 = qr.q;
    let mut t = qr.r;
    let mut q = q0.clone();
    let mut h = mat_mul(&q.ctranspose(), a);
    let mut z = Mat::identity(n);
    qz_reduce_ht(&mut h, &mut t, &mut q, &mut z, n);

    let t_scale = qz_max_entry(&t).max(qz_max_entry(b));
    let h_scale = qz_max_entry(&h).max(qz_max_entry(a));
    let rel_h = 1e-13;
    let rel_t = 1e-13;
    let maxit = 800usize.saturating_mul(n).saturating_add(200);
    let ilo = 0usize;
    let mut ihi = n - 1;
    let mut it = 0usize;
    while ihi > ilo {
        let tol_h = rel_h
            * (h.get(ihi - 1, ihi - 1).abs()
                + h.get(ihi, ihi).abs()
                + 1e-300)
            + h_scale * f64::MIN_POSITIVE;
        if h.get(ihi, ihi - 1).abs() <= tol_h {
            h.set(ihi, ihi - 1, Complex::default());
            ihi -= 1;
            continue;
        }
        let tol_t = rel_t * (t_scale + 1e-300);
        if t.get(ihi, ihi).abs() <= tol_t {
            let bv = h.get(ihi, ihi);
            let av = h.get(ihi, ihi - 1);
            if av.abs() != 0.0 {
                let (c, s) = givens_cs(bv, av);
                qz_right_apply(&mut h, &mut t, &mut z, ihi - 1, ihi, c, s);
                h.set(ihi, ihi - 1, Complex::default());
            }
            t.set(ihi, ihi - 1, Complex::default());
            t.set(ihi, ihi, Complex::default());
            ihi -= 1;
            continue;
        }
        if ihi == ilo + 1 {
            break;
        }
        let isolated = if ihi == ilo + 1 {
            true
        } else {
            let tol2 = rel_h
                * (h.get(ihi - 2, ihi - 2).abs()
                    + h.get(ihi - 1, ihi - 1).abs()
                    + h.get(ihi, ihi).abs()
                    + 1e-300)
                + h_scale * f64::MIN_POSITIVE;
            h.get(ihi - 1, ihi - 2).abs() <= tol2
        };
        if isolated {
            if ihi >= 2 && ihi - 2 >= ilo {
                h.set(ihi - 1, ihi - 2, Complex::default());
            }
            ihi -= 2;
            continue;
        }
        if it >= maxit {
            break;
        }

        let h11 = h.get(ihi - 1, ihi - 1).re;
        let h12 = h.get(ihi - 1, ihi).re;
        let h21 = h.get(ihi, ihi - 1).re;
        let h22 = h.get(ihi, ihi).re;
        let t11 = t.get(ihi - 1, ihi - 1).re;
        let t12 = t.get(ihi - 1, ihi).re;
        let t22 = t.get(ihi, ihi).re;
        let scale = h11
            .abs()
            .max(h12.abs())
            .max(h21.abs())
            .max(h22.abs())
            .max(t11.abs())
            .max(t12.abs())
            .max(t22.abs());
        let (h11s, h12s, h21s, h22s, t11s, t12s, t22s) = if scale > 0.0 {
            let inv = 1.0 / scale;
            (
                h11 * inv,
                h12 * inv,
                h21 * inv,
                h22 * inv,
                t11 * inv,
                t12 * inv,
                t22 * inv,
            )
        } else {
            (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        };
        let ref_shift = if t22s.abs() > 1e-300 {
            h22s / t22s
        } else {
            0.0
        };
        let qa = t11s * t22s;
        let qb = -(h11s * t22s + t11s * h22s - t12s * h21s);
        let qc = h11s * h22s - h12s * h21s;
        let epsq = 1e-14 * qa.abs().max(qb.abs()).max(qc.abs()).max(1e-300);
        let mu = if qa.abs() > epsq {
            let disc = qb * qb - 4.0 * qa * qc;
            if disc >= 0.0 {
                let sd = disc.sqrt();
                let r1 = (-qb + sd) / (2.0 * qa);
                let r2 = (-qb - sd) / (2.0 * qa);
                if (r1 - ref_shift).abs() <= (r2 - ref_shift).abs() {
                    r1
                } else {
                    r2
                }
            } else {
                -qb / (2.0 * qa)
            }
        } else if qb.abs() > epsq {
            -qc / qb
        } else {
            ref_shift
        };

        let x0 = h.get(ilo, ilo) - Complex::new(mu, 0.0) * t.get(ilo, ilo);
        let x1 = h.get(ilo + 1, ilo);
        let (c, s) = givens_cs(x0, x1);
        qz_left_apply(&mut h, &mut t, &mut q, ilo, ilo + 1, c, s);
        for k in ilo..ihi {
            let a = t.get(k + 1, k);
            let b = t.get(k + 1, k + 1);
            let (c, s) = givens_cs(b, a);
            qz_right_apply(&mut h, &mut t, &mut z, k, k + 1, c, s);
            t.set(k + 1, k, Complex::default());
            if k < ihi - 1 {
                let a = h.get(k + 1, k);
                let b = h.get(k + 2, k);
                let (c, s) = givens_cs(a, b);
                qz_left_apply(&mut h, &mut t, &mut q, k + 1, k + 2, c, s);
                h.set(k + 2, k, Complex::default());
            }
        }
        it += 1;
    }
    (h, t, q, z)
}

/// Generalized Schur decomposition. Returns `(S, T, Q, Z)` such that
/// `A = Q*S*Z^H` and `B = Q*T*Z^H`. With `complex_mode == false` (only used
/// for real inputs), S is quasi-upper-triangular with 2x2 diagonal blocks and
/// T is upper triangular; otherwise both are strictly upper triangular.
pub fn qz_public(
    a: &Value,
    b: &Value,
    nout: usize,
    mode: Option<&str>,
) -> Result<Vec<Value>, AdytumError> {
    if nout > 4 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "qz: at most four outputs ([AA, BB, Q, Z]) are supported",
        ));
    }
    let am = to_mat(a)?;
    let bm = to_mat(b)?;
    if !am.is_square() || !bm.is_square() || am.rows != bm.rows {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "qz: A and B must be square matrices of the same size",
        ));
    }
    let requested = match mode {
        None => None,
        Some(m) if m.eq_ignore_ascii_case("real") => Some(false),
        Some(m) if m.eq_ignore_ascii_case("complex") => Some(true),
        Some(_) => {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "qz: mode must be 'real' or 'complex'",
            ))
        }
    };
    let all_real = am
        .data
        .iter()
        .chain(bm.data.iter())
        .all(|z| z.im == 0.0);
    let mut complex_mode = !all_real || requested == Some(true);
    if requested.is_none() && nout <= 1 && all_real {
        // The single-output form returns the complex generalized Schur form.
        complex_mode = true;
    }
    let (s, t, q, z) = if complex_mode {
        qz_complex_core(&am, &bm)
    } else {
        qz_real_core(&am, &bm)
    };
    let mut out = Vec::with_capacity(nout.max(1));
    if nout <= 1 {
        return Ok(vec![from_mat(s)]);
    }
    out.push(from_mat(s));
    out.push(from_mat(t));
    out.push(from_mat(q));
    if nout >= 4 {
        out.push(from_mat(z));
    }
    Ok(out)
}

/// Generalized Schur decomposition `qz(A,B)`.
pub fn qz(a: &Value, b: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    qz_public(a, b, nout, None)
}

/// Generalized Schur decomposition with an explicit `'real'` / `'complex'` mode.
pub fn qz_with(
    a: &Value,
    b: &Value,
    nout: usize,
    mode: Option<&str>,
) -> Result<Vec<Value>, AdytumError> {
    qz_public(a, b, nout, mode)
}

// ---------------------------------------------------------------------------
// Generalized SVD (GSVD)
// ---------------------------------------------------------------------------

#[derive(Clone)]
struct GsvdDir {
    c: f64,
    s: f64,
    /// 0: c=0,s=1; 1: both positive; 2: c=1,s=0
    kind: u8,
    ratio: f64,
    u: Vec<Complex>,
    v: Vec<Complex>,
}

fn gsvd_norm(v: &[Complex]) -> f64 {
    v.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt()
}

fn gsvd_dot(a: &[Complex], b: &[Complex]) -> Complex {
    let mut acc = Complex::default();
    for i in 0..a.len().min(b.len()) {
        acc = acc + a[i].conj() * b[i];
    }
    acc
}

fn gsvd_complete_columns(mut base: Mat) -> Mat {
    let rows = base.rows;
    let cols = base.cols;
    if rows == 0 || cols == 0 {
        return base;
    }
    let mut known_cols: Vec<(usize, Vec<Complex>)> = Vec::new();
    for col in 0..cols {
        let mut v: Vec<Complex> = (0..rows).map(|r| base.get(r, col)).collect();
        let nv = gsvd_norm(&v);
        if nv <= 1e-12 {
            continue;
        }
        for (_, u) in &known_cols {
            let d = gsvd_dot(u, &v);
            for r in 0..rows {
                v[r] = v[r] - u[r] * d;
            }
        }
        let nv = gsvd_norm(&v);
        if nv <= 1e-12 {
            continue;
        }
        for x in &mut v {
            *x = x.scale(1.0 / nv);
        }
        known_cols.push((col, v));
    }
    let mut fixed: Vec<Vec<Complex>> = known_cols.iter().map(|(_, v)| v.clone()).collect();
    let mut out_cols: Vec<Option<Vec<Complex>>> = vec![None; cols];
    for (col, v) in known_cols {
        out_cols[col] = Some(v);
    }
    for col in 0..cols {
        if out_cols[col].is_some() {
            continue;
        }
        let mut chosen: Option<Vec<Complex>> = None;
        for t in 0..rows {
            let mut v = vec![Complex::default(); rows];
            v[t] = Complex::new(1.0, 0.0);
            for _ in 0..2 {
                for u in &fixed {
                    let d = gsvd_dot(u, &v);
                    for r in 0..rows {
                        v[r] = v[r] - u[r] * d;
                    }
                }
            }
            let nv = gsvd_norm(&v);
            if nv > 1e-8 {
                for x in &mut v {
                    *x = x.scale(1.0 / nv);
                }
                chosen = Some(v);
                break;
            }
        }
        let mut v = match chosen {
            Some(v) => v,
            None => {
                let mut fallback = vec![Complex::default(); rows];
                fallback[col % rows] = Complex::new(1.0, 0.0);
                fallback
            }
        };
        for _ in 0..2 {
            for u in &fixed {
                let d = gsvd_dot(u, &v);
                for r in 0..rows {
                    v[r] = v[r] - u[r] * d;
                }
            }
        }
        let nv = gsvd_norm(&v);
        if nv > 0.0 {
            for x in &mut v {
                *x = x.scale(1.0 / nv);
            }
        }
        fixed.push(v.clone());
        out_cols[col] = Some(v);
    }
    for col in 0..cols {
        if let Some(v) = &out_cols[col] {
            for r in 0..rows {
                base.set(r, col, v[r]);
            }
        }
    }
    base
}

fn gsvd_set_col(m: &mut Mat, col: usize, v: &[Complex]) {
    for r in 0..m.rows {
        m.set(r, col, v.get(r).copied().unwrap_or_default());
    }
}

fn gsvd_values(
    c: &Mat,
    s: &Mat,
    off_c: usize,
    b: usize,
    p: usize,
    strict: bool,
) -> Vec<f64> {
    let mut vals = Vec::with_capacity(p);
    for j in 0..p {
        let cv = if strict {
            if j < c.rows {
                c.get(j, j).abs()
            } else {
                0.0
            }
        } else if j >= off_c && j - off_c < c.rows {
            c.get(j - off_c, j).abs()
        } else {
            0.0
        };
        let sv = if strict {
            if j < s.rows {
                s.get(j, j).abs()
            } else {
                0.0
            }
        } else if j < b && j < s.rows {
            s.get(j, j).abs()
        } else {
            0.0
        };
        let ratio = if sv > 0.0 {
            cv / sv
        } else if cv > 0.0 {
            f64::MAX
        } else {
            0.0
        };
        vals.push(ratio);
    }
    vals.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    vals
}

/// Generalized SVD of A (m x p) and B (n x p). Returns `(U,V,X,C,S)` with
/// `A = U*C*X^H`, `B = V*S*X^H` and (when p <= m+n) `C^H*C + S^H*S = I_p`.
pub fn gsvd_with(
    a: &Value,
    b: &Value,
    nout: usize,
    option: Option<&str>,
) -> Result<Vec<Value>, AdytumError> {
    if nout > 5 {
        return Err(rt_error(
            "Adytum:Unsupported",
            "gsvd: at most five outputs ([U,V,X,C,S]) are supported",
        ));
    }
    if let Some(opt) = option {
        if !(opt.eq_ignore_ascii_case("none")
            || opt.eq_ignore_ascii_case("orth")
            || opt == "0")
        {
            return Err(rt_error(
                "Adytum:InvalidArgument",
                "gsvd: option must be 'none', 'orth' or 0",
            ));
        }
    }
    let am = to_mat(a)?;
    let bm = to_mat(b)?;
    let (m, p) = (am.rows, am.cols);
    let (n, p2) = (bm.rows, bm.cols);
    if p != p2 {
        return Err(rt_error(
            "Adytum:InvalidArgument",
            "gsvd: A and B must have the same number of columns",
        ));
    }
    let total = m + n;

    let (u, v, x, cmat, smat);

    if p > total {
        // Too many columns for C^H*C + S^H*S = I_p. Build the padded
        // coordinate decomposition with U=I_m, V=I_n.
        let off_c = p - m;
        let mut c = Mat::zeros(m, p);
        let mut s = Mat::zeros(n, p);
        for j in 0..n.min(p) {
            s.set(j, j, Complex::new(1.0, 0.0));
        }
        for i in 0..m {
            if off_c + i < p {
                c.set(i, off_c + i, Complex::new(1.0, 0.0));
            }
        }
        let ufull = Mat::identity(m);
        let vfull = Mat::identity(n);
        let mut i_full = Mat::zeros(total, p);
        for j in 0..n.min(p) {
            if m + j < total {
                i_full.set(m + j, j, Complex::new(1.0, 0.0));
            }
        }
        for i in 0..m {
            if off_c + i < p && i < total {
                i_full.set(i, off_c + i, Complex::new(1.0, 0.0));
            }
        }
        let mut g = Mat::zeros(total, p);
        for col in 0..p {
            for row in 0..m {
                g.set(row, col, am.get(row, col));
            }
            for row in 0..n {
                g.set(m + row, col, bm.get(row, col));
            }
        }
        let xmat = mat_mul(&g.ctranspose(), &i_full);
        u = ufull;
        v = vfull;
        x = xmat;
        cmat = c;
        smat = s;
    } else {
        let mut g = Mat::zeros(total, p);
        for col in 0..p {
            for row in 0..m {
                g.set(row, col, am.get(row, col));
            }
            for row in 0..n {
                g.set(m + row, col, bm.get(row, col));
            }
        }
        let (ug, svals, _vg) = svd_economy(&g);
        let r = if svals.is_empty() || svals[0] == 0.0 {
            0
        } else {
            let tol = 1e-12 * svals[0] * (total.max(p) as f64);
            svals.iter().filter(|&&x| x > tol).count()
        };
        let off_c = p.saturating_sub(m);
        let b = n.min(p);
        let _l = b.saturating_sub(off_c);

        let mut dirs: Vec<GsvdDir> = Vec::new();
        if r > 0 {
            let mut h_a = Mat::zeros(r, r);
            for i in 0..r {
                for j in 0..r {
                    let mut acc = Complex::default();
                    for row in 0..m {
                        acc = acc + ug.get(row, i).conj() * ug.get(row, j);
                    }
                    h_a.set(i, j, acc);
                }
            }
            let (eigvals, eigvecs) = eig_hermitian(&h_a);
            let mut order: Vec<usize> = (0..r).collect();
            order.sort_by(|&i, &j| {
                eigvals[i]
                    .partial_cmp(&eigvals[j])
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            for &eidx in &order {
                let mut a_vec = vec![Complex::default(); m];
                let mut b_vec = vec![Complex::default(); n];
                for row in 0..m {
                    let mut acc = Complex::default();
                    for k in 0..r {
                        acc = acc + ug.get(row, k) * eigvecs.get(k, eidx);
                    }
                    a_vec[row] = acc;
                }
                for row in 0..n {
                    let mut acc = Complex::default();
                    for k in 0..r {
                        acc = acc + ug.get(m + row, k) * eigvecs.get(k, eidx);
                    }
                    b_vec[row] = acc;
                }
                let ca = gsvd_norm(&a_vec);
                let cb = gsvd_norm(&b_vec);
                let denom = ca.hypot(cb);
                if denom <= 1e-14 {
                    continue;
                }
                let tiny = 1e-12 * denom;
                if ca <= tiny {
                    let vv: Vec<Complex> = b_vec.iter().map(|z| z.scale(1.0 / cb)).collect();
                    dirs.push(GsvdDir {
                        c: 0.0,
                        s: 1.0,
                        kind: 0,
                        ratio: 0.0,
                        u: vec![Complex::default(); m],
                        v: vv,
                    });
                } else if cb <= tiny {
                    let uu: Vec<Complex> = a_vec.iter().map(|z| z.scale(1.0 / ca)).collect();
                    dirs.push(GsvdDir {
                        c: 1.0,
                        s: 0.0,
                        kind: 2,
                        ratio: f64::MAX,
                        u: uu,
                        v: vec![Complex::default(); n],
                    });
                } else {
                    let c = ca / denom;
                    let s = cb / denom;
                    let uu: Vec<Complex> = a_vec.iter().map(|z| z.scale(1.0 / ca)).collect();
                    let vv: Vec<Complex> = b_vec.iter().map(|z| z.scale(1.0 / cb)).collect();
                    dirs.push(GsvdDir {
                        c,
                        s,
                        kind: 1,
                        ratio: c / s,
                        u: uu,
                        v: vv,
                    });
                }
            }
        }

        let mut zero_c: Vec<usize> = Vec::new();
        let mut both: Vec<usize> = Vec::new();
        let mut zero_s: Vec<usize> = Vec::new();
        for (idx, d) in dirs.iter().enumerate() {
            match d.kind {
                0 => zero_c.push(idx),
                1 => both.push(idx),
                _ => zero_s.push(idx),
            }
        }
        both.sort_by(|&i, &j| {
            dirs[i]
                .ratio
                .partial_cmp(&dirs[j].ratio)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let strict_diag = p <= m.max(n);
        let mut slot_dir: Vec<Option<usize>> = vec![None; p];
        if strict_diag {
            // A strict main-diagonal C and S is possible exactly when
            // p <= max(m,n).  Give every direction the tightest slot
            // deadline: both-sided directions need j < min(m,n), B-only
            // directions j < n, A-only directions j < m.
            let mut tasks: Vec<(usize, usize)> = Vec::new();
            for &di in &zero_c {
                tasks.push((n, di));
            }
            for &di in &both {
                tasks.push((m.min(n), di));
            }
            for &di in &zero_s {
                tasks.push((m, di));
            }
            tasks.sort_by_key(|&(deadline, di)| (deadline, di));
            let mut used = vec![false; p];
            let mut overflow: Vec<usize> = Vec::new();
            for (deadline, di) in tasks {
                let end = deadline.min(p);
                let pos = (0..end).find(|&j| !used[j]);
                if let Some(j) = pos {
                    used[j] = true;
                    slot_dir[j] = Some(di);
                } else {
                    overflow.push(di);
                }
            }
            for di in overflow {
                if let Some(j) = (0..p).find(|&j| !used[j]) {
                    used[j] = true;
                    slot_dir[j] = Some(di);
                }
            }
        } else {
            let mut pref_pos = 0usize;
            let mut ov_pos = off_c;
            let mut suff_pos = b;
            for &di in &zero_c {
                if pref_pos < off_c {
                    slot_dir[pref_pos] = Some(di);
                    pref_pos += 1;
                } else if ov_pos < b {
                    slot_dir[ov_pos] = Some(di);
                    ov_pos += 1;
                }
            }
            for &di in &both {
                if ov_pos < b {
                    slot_dir[ov_pos] = Some(di);
                    ov_pos += 1;
                }
            }
            for &di in &zero_s {
                if suff_pos < p {
                    slot_dir[suff_pos] = Some(di);
                    suff_pos += 1;
                } else if ov_pos < b {
                    slot_dir[ov_pos] = Some(di);
                    ov_pos += 1;
                }
            }
        }

        let mut cvals = vec![0.0f64; p];
        let mut svals = vec![0.0f64; p];
        let mut u_base = Mat::zeros(m, m);
        let mut v_base = Mat::zeros(n, n);
        for j in 0..p {
            if let Some(di) = slot_dir[j] {
                let d = &dirs[di];
                cvals[j] = d.c;
                svals[j] = d.s;
                if strict_diag {
                    if d.kind != 0 && j < m {
                        gsvd_set_col(&mut u_base, j, &d.u);
                    }
                    if d.kind != 2 && j < n {
                        gsvd_set_col(&mut v_base, j, &d.v);
                    }
                } else {
                    if d.kind != 0 && j >= off_c {
                        let rcol = j - off_c;
                        if rcol < m {
                            gsvd_set_col(&mut u_base, rcol, &d.u);
                        }
                    }
                    if d.kind != 2 && j < n {
                        gsvd_set_col(&mut v_base, j, &d.v);
                    }
                }
            } else if strict_diag {
                if j < m {
                    cvals[j] = 1.0;
                    svals[j] = 0.0;
                } else {
                    cvals[j] = 0.0;
                    svals[j] = 1.0;
                }
            } else if j < off_c {
                cvals[j] = 0.0;
                svals[j] = 1.0;
            } else if j >= b {
                cvals[j] = 1.0;
                svals[j] = 0.0;
            } else {
                // Inactive overlap slot: choose the C side.
                cvals[j] = 1.0;
                svals[j] = 0.0;
            }
        }
        u = gsvd_complete_columns(u_base);
        v = gsvd_complete_columns(v_base);

        let mut c = Mat::zeros(m, p);
        let mut s = Mat::zeros(n, p);
        for j in 0..p {
            if strict_diag {
                if j < m {
                    c.set(j, j, Complex::new(cvals[j], 0.0));
                }
                if j < n {
                    s.set(j, j, Complex::new(svals[j], 0.0));
                }
            } else {
                if j >= off_c {
                    let r = j - off_c;
                    if r < m {
                        c.set(r, j, Complex::new(cvals[j], 0.0));
                    }
                }
                if j < b && j < n {
                    s.set(j, j, Complex::new(svals[j], 0.0));
                }
            }
        }

        let mut i_full = Mat::zeros(total, p);
        for j in 0..p {
            if strict_diag {
                if j < m && cvals[j] != 0.0 {
                    let cv = Complex::new(cvals[j], 0.0);
                    for row in 0..m {
                        i_full.set(row, j, u.get(row, j) * cv);
                    }
                }
                if j < n && svals[j] != 0.0 {
                    let sv = Complex::new(svals[j], 0.0);
                    for row in 0..n {
                        i_full.set(m + row, j, v.get(row, j) * sv);
                    }
                }
            } else {
                if j >= off_c {
                    let r = j - off_c;
                    if r < m && cvals[j] != 0.0 {
                        let cv = Complex::new(cvals[j], 0.0);
                        for row in 0..m {
                            i_full.set(row, j, u.get(row, r) * cv);
                        }
                    }
                }
                if j < b && j < n && svals[j] != 0.0 {
                    let sv = Complex::new(svals[j], 0.0);
                    for row in 0..n {
                        i_full.set(m + row, j, v.get(row, j) * sv);
                    }
                }
            }
        }
        let xmat = mat_mul(&g.ctranspose(), &i_full);
        x = xmat;
        cmat = c;
        smat = s;
    }

    let mut out = Vec::with_capacity(nout.max(1));
    if nout <= 1 {
        let off_c = p.saturating_sub(m);
        let b = n.min(p);
        let strict = p <= m.max(n);
        let vals = gsvd_values(&cmat, &smat, off_c, b, p, strict);
        let data: Vec<Complex> = vals.into_iter().map(|x| Complex::new(x, 0.0)).collect();
        return Ok(vec![crate::vec_to_col(data)]);
    }
    out.push(from_mat(u));
    if nout >= 2 {
        out.push(from_mat(v));
    }
    if nout >= 3 {
        out.push(from_mat(x));
    }
    if nout >= 4 {
        out.push(from_mat(cmat));
    }
    if nout >= 5 {
        out.push(from_mat(smat));
    }
    Ok(out)
}

/// Generalized SVD `gsvd(A,B)`.
pub fn gsvd(a: &Value, b: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    gsvd_with(a, b, nout, None)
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

    fn lcg_next(state: &mut u64) -> f64 {
        *state = state.wrapping_mul(1103515245).wrapping_add(12345) & 0x7fff_ffff;
        (*state as f64) / (0x7fff_ffff as f64) * 2.0 - 1.0
    }

    fn lcg_mat(rows: usize, cols: usize, seed: u64) -> Mat {
        let mut state = seed;
        let mut a = Mat::zeros(rows, cols);
        for c in 0..cols {
            for r in 0..rows {
                a.set(r, c, Complex::new(lcg_next(&mut state), 0.0));
            }
        }
        a
    }

    fn lcg_cmat(rows: usize, cols: usize, seed: u64) -> Mat {
        let mut state = seed;
        let mut a = Mat::zeros(rows, cols);
        for c in 0..cols {
            for r in 0..rows {
                let re = lcg_next(&mut state);
                let im = lcg_next(&mut state);
                a.set(r, c, Complex::new(re, im));
            }
        }
        a
    }

    fn mat_diff(a: &Mat, b: &Mat) -> Mat {
        assert_eq!((a.rows, a.cols), (b.rows, b.cols));
        let mut out = Mat::zeros(a.rows, a.cols);
        for i in 0..a.data.len() {
            out.data[i] = a.data[i] - b.data[i];
        }
        out
    }

    fn orth_err(m: &Mat) -> f64 {
        let p = mat_mul(&m.ctranspose(), m);
        fro(&mat_diff(&p, &Mat::identity(m.cols)))
    }

    fn below_diag_err(m: &Mat, first_extra: usize) -> f64 {
        let mut acc = 0.0;
        for c in 0..m.cols {
            for r in (c + first_extra)..m.rows {
                acc += m.get(r, c).abs().powi(2);
            }
        }
        acc.sqrt()
    }

    fn is_strictly_diag(c: &Mat) -> f64 {
        let mut acc = 0.0;
        for cidx in 0..c.cols {
            for r in 0..c.rows {
                if r != cidx {
                    acc += c.get(r, cidx).abs().powi(2);
                }
            }
        }
        acc.sqrt()
    }

    #[test]
    fn qz_residual_orthogonality_and_modes() {
        for &n in &[2usize, 3, 4] {
            for seed in [11u64, 73, 811] {
                let a = lcg_mat(n, n, seed);
                let b = lcg_mat(n, n, seed + 1000);
                let av = from_mat(a.clone());
                let bv = from_mat(b.clone());
                for mode in ["real", "complex"] {
                    let out = qz_with(&av, &bv, 4, Some(mode)).unwrap();
                    assert_eq!(out.len(), 4);
                    let s = to_mat(&out[0]).unwrap();
                    let t = to_mat(&out[1]).unwrap();
                    let q = to_mat(&out[2]).unwrap();
                    let z = to_mat(&out[3]).unwrap();
                    let r1 = fro(&mat_diff(&a, &mat_mul(&mat_mul(&q, &s), &z.ctranspose())))
                        / fro(&a).max(1.0);
                    let r2 = fro(&mat_diff(&b, &mat_mul(&mat_mul(&q, &t), &z.ctranspose())))
                        / fro(&b).max(1.0);
                    assert!(r1 < 1e-10, "n={n} seed={seed} mode={mode} r1={r1}");
                    assert!(r2 < 1e-10, "n={n} seed={seed} mode={mode} r2={r2}");
                    assert!(orth_err(&q) < 1e-10, "q orth n={n} seed={seed} mode={mode}");
                    assert!(orth_err(&z) < 1e-10, "z orth n={n} seed={seed} mode={mode}");
                    if mode == "complex" {
                        assert!(below_diag_err(&s, 1) < 1e-10);
                        assert!(below_diag_err(&t, 1) < 1e-10);
                    } else {
                        assert!(below_diag_err(&s, 2) < 1e-10);
                        assert!(below_diag_err(&t, 1) < 1e-10);
                        assert!(s.data.iter().all(|v| v.im == 0.0));
                        assert!(t.data.iter().all(|v| v.im == 0.0));
                    }
                }
                // Single output uses the complex generalized Schur form.
                let single = qz(&av, &bv, 1).unwrap();
                let sm = to_mat(&single[0]).unwrap();
                assert_eq!((sm.rows, sm.cols), (n, n));
                assert!(below_diag_err(&sm, 1) < 1e-10);
            }
        }
    }

    #[test]
    fn qz_complex_input_and_degenerate() {
        let a = lcg_cmat(4, 4, 91);
        let b = lcg_cmat(4, 4, 712);
        let out = qz(&from_mat(a.clone()), &from_mat(b.clone()), 4).unwrap();
        let s = to_mat(&out[0]).unwrap();
        let t = to_mat(&out[1]).unwrap();
        let q = to_mat(&out[2]).unwrap();
        let z = to_mat(&out[3]).unwrap();
        assert!(
            fro(&mat_diff(&a, &mat_mul(&mat_mul(&q, &s), &z.ctranspose())))
                / fro(&a).max(1.0)
                < 1e-10
        );
        assert!(
            fro(&mat_diff(&b, &mat_mul(&mat_mul(&q, &t), &z.ctranspose())))
                / fro(&b).max(1.0)
                < 1e-10
        );
        assert!(orth_err(&q) < 1e-10 && orth_err(&z) < 1e-10);
        assert!(below_diag_err(&s, 1) < 1e-10 && below_diag_err(&t, 1) < 1e-10);

        // Zero and singular pencils must still return finite factors.
        for (av, bv) in [
            (Mat::zeros(3, 3), Mat::zeros(3, 3)),
            (Mat::identity(3), Mat::zeros(3, 3)),
            (Mat::zeros(3, 3), Mat::identity(3)),
            (lcg_mat(3, 3, 5), Mat::zeros(3, 3)),
        ] {
            let out = qz_with(&from_mat(av.clone()), &from_mat(bv.clone()), 4, Some("real")).unwrap();
            let s = to_mat(&out[0]).unwrap();
            let t = to_mat(&out[1]).unwrap();
            let q = to_mat(&out[2]).unwrap();
            let z = to_mat(&out[3]).unwrap();
            assert!(s.data.iter().all(|v| v.is_finite()));
            assert!(t.data.iter().all(|v| v.is_finite()));
            assert!(orth_err(&q) < 1e-10 && orth_err(&z) < 1e-10);
            let r1 = fro(&mat_diff(&av, &mat_mul(&mat_mul(&q, &s), &z.ctranspose())))
                / fro(&av).max(1.0);
            let r2 = fro(&mat_diff(&bv, &mat_mul(&mat_mul(&q, &t), &z.ctranspose())))
                / fro(&bv).max(1.0);
            assert!(r1 < 1e-10 && r2 < 1e-10);
        }
    }

    #[test]
    fn qz_rejects_bad_shapes_modes_and_outputs() {
        let a = dmat(&[1.0, 2.0, 3.0, 4.0], 2, 2);
        let b = dmat(&[2.0, 1.0, 1.0, 3.0], 2, 2);
        assert!(qz_with(&a, &b, 4, Some("bogus")).is_err());
        assert!(qz_with(&a, &b, 5, None).is_err());
        let rect = dmat(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0], 3, 2);
        assert!(qz(&rect, &dmat(&[1.0, 0.0, 0.0, 1.0], 2, 2), 4).is_err());
        assert!(qz(&a, &dmat(&[1.0, 2.0, 3.0], 3, 1), 4).is_err());
    }

    #[test]
    fn gsvd_shapes_residual_identity_and_orthogonality() {
        let shapes = [
            (4usize, 3usize, 3usize),
            (3, 4, 3),
            (4, 3, 4),
            (3, 4, 5),
            (4, 3, 2),
            (2, 3, 6),
            (2, 5, 3),
            (5, 2, 3),
            (2, 4, 4),
            (4, 2, 4),
        ];
        for (idx, &(m, n, p)) in shapes.iter().enumerate() {
            for opt in [None, Some("none"), Some("orth"), Some("0")] {
                let mut a = lcg_mat(m, p, 100 + idx as u64);
                let b = lcg_mat(n, p, 500 + idx as u64);
                if idx == 1 {
                    // Rank-deficient case.
                    for c in 0..p {
                        a.set(m - 1, c, Complex::default());
                    }
                }
                let av = from_mat(a.clone());
                let bv = from_mat(b.clone());
                let out = gsvd_with(&av, &bv, 5, opt).unwrap();
                assert_eq!(out.len(), 5);
                let u = to_mat(&out[0]).unwrap();
                let v = to_mat(&out[1]).unwrap();
                let x = to_mat(&out[2]).unwrap();
                let c = to_mat(&out[3]).unwrap();
                let s = to_mat(&out[4]).unwrap();
                assert_eq!((u.rows, u.cols), (m, m));
                assert_eq!((v.rows, v.cols), (n, n));
                assert_eq!((x.rows, x.cols), (p, p));
                assert_eq!((c.rows, c.cols), (m, p));
                assert_eq!((s.rows, s.cols), (n, p));
                let r1 = fro(&mat_diff(
                    &a,
                    &mat_mul(&mat_mul(&u, &c), &x.ctranspose()),
                )) / fro(&a).max(1.0);
                let r2 = fro(&mat_diff(
                    &b,
                    &mat_mul(&mat_mul(&v, &s), &x.ctranspose()),
                )) / fro(&b).max(1.0);
                assert!(r1 < 1e-9, "shape {m}x{n}x{p} opt {opt:?} r1={r1}");
                assert!(r2 < 1e-9, "shape {m}x{n}x{p} opt {opt:?} r2={r2}");
                assert!(orth_err(&u) < 1e-9, "U orth {m}x{n}x{p}");
                assert!(orth_err(&v) < 1e-9, "V orth {m}x{n}x{p}");
                if p <= m + n {
                    if p <= m.max(n) {
                        assert!(
                            is_strictly_diag(&c) < 1e-12,
                            "C diagonal shape {m}x{n}x{p} opt {opt:?}"
                        );
                        assert!(
                            is_strictly_diag(&s) < 1e-12,
                            "S diagonal shape {m}x{n}x{p} opt {opt:?}"
                        );
                    } else {
                        // When p > max(m,n), strict main-diagonal C and S
                        // cannot satisfy C'C + S'S = I_p; use the block
                        // canonical form with C shifted to the right.
                        let off_c = p - m;
                        for i in 0..m {
                            for j in 0..p {
                                if j != off_c + i {
                                    assert!(
                                        c.get(i, j).abs() < 1e-12,
                                        "C block shape {m}x{n}x{p}"
                                    );
                                }
                            }
                        }
                        for i in 0..n {
                            for j in 0..p {
                                let expected = i.min(p);
                                if j != expected {
                                    assert!(
                                        s.get(i, j).abs() < 1e-12,
                                        "S block shape {m}x{n}x{p}"
                                    );
                                }
                            }
                        }
                    }
                    let cs = mat_mul(&c.ctranspose(), &c);
                    let ss = mat_mul(&s.ctranspose(), &s);
                    let mut sum = Mat::zeros(p, p);
                    for i in 0..sum.data.len() {
                        sum.data[i] = cs.data[i] + ss.data[i];
                    }
                    assert!(
                        fro(&mat_diff(&sum, &Mat::identity(p))) < 1e-9,
                        "identity shape {m}x{n}x{p} opt {opt:?}"
                    );
                    // X is invertible (not orthogonal in general) for full row rank stacks.
                    let _ = x;
                }
            }
        }
        // All-zero matrices are a fully degenerate case.
        let z2 = Mat::zeros(2, 3);
        let z4 = Mat::zeros(4, 3);
        let out = gsvd(&from_mat(z4.clone()), &from_mat(z2.clone()), 5).unwrap();
        let u = to_mat(&out[0]).unwrap();
        let v = to_mat(&out[1]).unwrap();
        let x = to_mat(&out[2]).unwrap();
        let c = to_mat(&out[3]).unwrap();
        let s = to_mat(&out[4]).unwrap();
        assert!(u.data.iter().all(|z| z.is_finite()));
        assert!(v.data.iter().all(|z| z.is_finite()));
        assert!(x.data.iter().all(|z| z.is_finite()));
        assert!(orth_err(&u) < 1e-10 && orth_err(&v) < 1e-10);
        let cs = mat_mul(&c.ctranspose(), &c);
        let ss = mat_mul(&s.ctranspose(), &s);
        let mut sum = Mat::zeros(3, 3);
        for i in 0..sum.data.len() {
            sum.data[i] = cs.data[i] + ss.data[i];
        }
        assert!(fro(&mat_diff(&sum, &Mat::identity(3))) < 1e-10);
        let single = gsvd(&from_mat(z4), &from_mat(z2), 1).unwrap();
        let vals = expect_double(&single[0]);
        assert_eq!(vals.len(), 3);
        assert!(vals.iter().all(|z| z.is_finite()));
    }

    #[test]
    fn gsvd_complex_input_and_errors() {
        let a = lcg_cmat(4, 3, 77);
        let b = lcg_cmat(2, 3, 901);
        let out = gsvd_with(&from_mat(a.clone()), &from_mat(b.clone()), 5, Some("orth")).unwrap();
        let u = to_mat(&out[0]).unwrap();
        let v = to_mat(&out[1]).unwrap();
        let x = to_mat(&out[2]).unwrap();
        let c = to_mat(&out[3]).unwrap();
        let s = to_mat(&out[4]).unwrap();
        let r1 = fro(&mat_diff(
            &a,
            &mat_mul(&mat_mul(&u, &c), &x.ctranspose()),
        )) / fro(&a).max(1.0);
        let r2 = fro(&mat_diff(
            &b,
            &mat_mul(&mat_mul(&v, &s), &x.ctranspose()),
        )) / fro(&b).max(1.0);
        assert!(r1 < 1e-9 && r2 < 1e-9);
        assert!(orth_err(&u) < 1e-9 && orth_err(&v) < 1e-9);
        let cs = mat_mul(&c.ctranspose(), &c);
        let ss = mat_mul(&s.ctranspose(), &s);
        let mut sum = Mat::zeros(3, 3);
        for i in 0..sum.data.len() {
            sum.data[i] = cs.data[i] + ss.data[i];
        }
        assert!(fro(&mat_diff(&sum, &Mat::identity(3))) < 1e-9);

        let a2 = lcg_mat(2, 2, 1);
        let b2 = lcg_mat(2, 2, 2);
        assert!(gsvd_with(&from_mat(a2.clone()), &from_mat(b2.clone()), 6, None).is_err());
        assert!(gsvd_with(&from_mat(a2), &from_mat(b2), 5, Some("bogus")).is_err());
        let a3 = lcg_mat(2, 3, 3);
        let b3 = lcg_mat(2, 2, 4);
        assert!(gsvd(&from_mat(a3), &from_mat(b3), 5).is_err());
    }
}
