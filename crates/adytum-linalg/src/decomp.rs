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
        for i in j.saturating_sub(1) + 2..n {
            h.set(i, j, Complex::default());
        }
    }
    h
}

fn eig_general_values(a: &Mat) -> Vec<Complex> {
    let n = a.rows;
    if n == 0 {
        return Vec::new();
    }
    let mut h = hessenberg(a);
    let mut eigs: Vec<Complex> = Vec::with_capacity(n);
    let mut hi = n; // active block [0, hi)
    let mut iter = 0usize;
    let limit = 400 * n.max(1);
    while hi > 0 && iter < limit {
        iter += 1;
        if hi == 1 {
            eigs.push(h.get(0, 0));
            hi = 0;
            break;
        }
        // Deflation check.
        let mut deflated = false;
        for j in (1..hi).rev() {
            let sub = h.get(j, j - 1).abs();
            let d = h.get(j, j).abs() + h.get(j - 1, j - 1).abs();
            if sub <= f64::EPSILON * d.max(1.0) * 10.0 {
                h.set(j, j - 1, Complex::default());
                if j == hi - 1 {
                    eigs.push(h.get(hi - 1, hi - 1));
                    hi -= 1;
                    deflated = true;
                    break;
                }
            }
        }
        if deflated {
            continue;
        }
        // Wilkinson shift from the trailing 2x2.
        let a11 = h.get(hi - 2, hi - 2);
        let a12 = h.get(hi - 2, hi - 1);
        let a21 = h.get(hi - 1, hi - 2);
        let a22 = h.get(hi - 1, hi - 1);
        let tr = a11 + a22;
        let disc = (tr * tr - (a11 * a22 - a12 * a21).scale(4.0)).sqrt();
        let l1 = (tr + disc).scale(0.5);
        let l2 = (tr - disc).scale(0.5);
        let shift = if (l1 - a22).abs() <= (l2 - a22).abs() {
            l1
        } else {
            l2
        };
        // H(0..hi) - shift I, QR via Householder, H = RQ + shift I.
        let mut block = Mat::zeros(hi, hi);
        for c in 0..hi {
            for r in 0..hi {
                let v = h.get(r, c);
                block.set(r, c, if r == c { v - shift } else { v });
            }
        }
        let qr = qr_factor(&block);
        let mut next = mat_mul(&qr.r, &qr.q);
        for i in 0..hi {
            let v = next.get(i, i) + shift;
            next.set(i, i, v);
        }
        // Restore Hessenberg zeros below subdiagonal.
        for c in 0..hi {
            for r in 0..hi {
                if r > c + 1 {
                    next.set(r, c, Complex::default());
                }
            }
        }
        for c in 0..hi {
            for r in 0..hi {
                h.set(r, c, next.get(r, c));
            }
        }
    }
    // Fallback: record any remaining diagonal blocks to avoid dropping values.
    if hi > 0 && eigs.len() < n {
        for i in 0..hi.min(n - eigs.len()) {
            eigs.push(h.get(i, i));
        }
    }
    while eigs.len() < n {
        eigs.push(h.get(eigs.len(), eigs.len()));
    }
    eigs.truncate(n);
    eigs
}

fn eig_general_vectors(a: &Mat, values: &[Complex]) -> Mat {
    let n = a.rows;
    let mut v = Mat::zeros(n, n);
    for (k, &lambda) in values.iter().enumerate() {
        let shift = lambda.re * 1e-12 + 1e-14;
        let mut shifted = Mat::zeros(n, n);
        for c in 0..n {
            for r in 0..n {
                let val = a.get(r, c)
                    - if r == c {
                        Complex::new(lambda.re + shift, lambda.im)
                    } else {
                        Complex::default()
                    };
                shifted.set(r, c, val);
            }
        }
        let lu = lu_factor(&shifted);
        let mut x: Vec<Complex> = (0..n)
            .map(|i| Complex::new(1.0 + i as f64 * 0.01, 0.0))
            .collect();
        for _ in 0..4 {
            if let Ok(next) = lu_solve_vec(&lu, &x) {
                let norm = next.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
                if norm > 0.0 {
                    x = next.into_iter().map(|z| z.scale(1.0 / norm)).collect();
                }
            } else {
                for i in 0..n {
                    x[i] = x[i].scale(1.0 / x[i].abs().max(1.0));
                }
            }
        }
        // Normalize by largest component (MATLAB normalizes to unit 2-norm).
        let norm = x.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt();
        for r in 0..n {
            v.set(
                r,
                k,
                if norm > 0.0 {
                    x[r].scale(1.0 / norm)
                } else {
                    x[r]
                },
            );
        }
    }
    v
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
    Ok(from_mat(lu_solve_mat(&lu, &id)?))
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
    let lu = lu_factor(&m);
    let mut d = Complex::new(1.0, 0.0);
    for i in 0..n {
        d = d * lu.lu.get(i, i);
    }
    if lu.swaps_odd {
        d = -d;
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
    } else {
        Ok(vec![from_mat(l), from_mat(u), from_mat(p)])
    }
}

/// Linear-algebra builtin `qr`.
pub fn qr(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    let qr = qr_factor(&m);
    if nout <= 1 {
        Ok(vec![from_mat(qr.r)])
    } else {
        Ok(vec![from_mat(qr.q), from_mat(qr.r)])
    }
}

/// Linear-algebra builtin `chol`.
pub fn chol(a: &Value) -> Result<Value, AdytumError> {
    let m = to_mat(a)?;
    let l = chol_lower(&m)?;
    Ok(from_mat(l.ctranspose()))
}

/// Linear-algebra builtin `eig`.
pub fn eig(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    if !m.is_square() {
        return Err(rt_error(
            "Adytum:DimensionMismatch",
            "eig: matrix must be square",
        ));
    }
    let n = m.rows;
    if is_hermitian(&m) {
        let (mut vals, vecs) = eig_hermitian(&m);
        if nout >= 2 {
            // Order eigenvalues in the solver's order (no sort guarantee).
            let mut d = Mat::zeros(n, n);
            for i in 0..n {
                d.set(i, i, Complex::new(vals[i], 0.0));
            }
            return Ok(vec![from_mat(vecs), from_mat(d)]);
        }
        let data: Vec<Complex> = vals.drain(..).map(|x| Complex::new(x, 0.0)).collect();
        return Ok(vec![crate::vec_to_col(data)]);
    }
    let mut values = eig_general_values(&m);
    if nout >= 2 {
        let vecs = eig_general_vectors(&m, &values);
        let mut d = Mat::zeros(n, n);
        for i in 0..n {
            d.set(i, i, values[i]);
        }
        return Ok(vec![from_mat(vecs), from_mat(d)]);
    }
    Ok(vec![crate::vec_to_col(std::mem::take(&mut values))])
}

/// Linear-algebra builtin `svd`.
pub fn svd(a: &Value, nout: usize) -> Result<Vec<Value>, AdytumError> {
    let m = to_mat(a)?;
    let (u, s, v) = svd_economy(&m);
    if nout <= 1 {
        let data: Vec<Complex> = s.into_iter().map(|x| Complex::new(x, 0.0)).collect();
        return Ok(vec![crate::vec_to_col(data)]);
    }
    let k = s.len();
    let mut smat = Mat::zeros(m.rows, m.cols.min(k.max(1)));
    for i in 0..k.min(smat.cols) {
        smat.set(i, i, Complex::new(s[i], 0.0));
    }
    if nout == 2 {
        // [U, S] is not standard; MATLAB's 2-output is not defined; return U, S.
        return Ok(vec![from_mat(u), from_mat(smat)]);
    }
    Ok(vec![from_mat(u), from_mat(smat), from_mat(v)])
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
                    out.set(rx + ry * x.rows, cx + cy * x.cols, v);
                }
            }
        }
    }
    Ok(from_mat(out))
}

/// LU solve that reports singular matrices (relaxed name kept for ops).
pub(crate) fn lu_solve_mat_relaxed(lu: &Lu, b: &Mat) -> Result<Mat, AdytumError> {
    lu_solve_mat(lu, b)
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

    #[test]
    fn kron_basic() {
        let a = dmat(&[1.0, 2.0], 1, 2);
        let b = dmat(&[1.0, 2.0, 3.0, 4.0], 2, 2);
        let k = kron(&a, &b).unwrap();
        assert_eq!(k.dims().as_slice(), &[2, 4]);
    }
}
