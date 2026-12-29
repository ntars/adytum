# 02 矩阵与线性代数（中文）

本章覆盖矩阵构造、基本运算、线性方程、矩阵分解、特征值、稀疏矩阵与数值技巧。

## 1. 矩阵构造

- 字面量：`[1 2 3; 4 5 6]`、`[1, 2; 3, 4]`
- 生成函数：`zeros(m, n)`、`ones(m, n)`、`eye(n)`、`rand(...)`、`randn(...)`、
  `magic(n)`、`pascal(n)`、`hilb(n)`、`vander(v)`、`hankel(c)`、`toeplitz(c)`、
  `compan(p)`、`kron(A, B)`、`diag(v)`。
- 范围：`linspace(a, b, n)`、`a:s:b`。
- 变换：`reshape(A, m, n)`、`repmat(A, r, c)`、`cat(dim, A, B)`、
  `horzcat`/`vertcat`、`rot90`、`fliplr`/`flipud`、`shiftdim`、`permute`、`squeeze`。
- 信息：`size(A)`、`size(A, k)`、`numel(A)`、`ndims(A)`、`length(A)`。

### 1.1 列主序与线性索引

- 数组按列主序（column-major）存放。
- `A = [1 2; 3 4]` → `A(:)` 是 `[1; 3; 2; 4]`。
- `A(i)` 线性索引；`A(i, j)` 二维索引；`A(i,j,k)` 三维。
- `size(A)` 对 1×n 行向量返回 `[1 n]`，对 n×1 列向量返回 `[n 1]`。

## 2. 基本运算

### 2.1 加减与乘法

- `A + B`、`A - B`：同形或标量广播。
- `A * B`：矩阵乘（维度需相接）；`A .* B`：逐元素乘。
- 标量乘：`2 * A`、`A / 2`。
- 矩阵幂：`A^k`（方阵）；逐元素幂：`A.^k`。
- 叉积/点积：`cross(u, v)`、`dot(u, v)`。
- 范数：`norm(v)`、`norm(v, 1)`、`norm(v, inf)`、`norm(A, 'fro')`。

### 2.2 转置与共轭

- `A'`（共轭转置）、`A.'`（非共轭转置）。
- `conj(A)`、`real(A)`、`imag(A)`、`abs(A)`、`angle(A)`。

### 2.3 矩阵函数

- `expm(A)`（缩放平方 + Taylor）、`sqrtm(A)`（Denman-Beavers）。
- `trace(A)`、`det(A)`、`rank(A)`、`cond(A)`、`norm(A)`。
- `inv(A)`、`pinv(A)`（伪逆）。

## 3. 线性方程组

- 左除：`x = A \ b`（解 `A x = b`）。
- 右除：`x = b / A`。
- 超定/欠定：`\` 给出最小二乘/最小范数解。
- 稀疏 A 的部分路径走稀疏内核。
- 示例：

```matlab
A = [2 1; 1 3];
b = [3; 5];
x = A \ b;                 % [0.8; 1.8]
r = norm(A * x - b);       % 残差 ~ 0
```

## 4. 矩阵分解

| 分解 | 调用 | 说明 |
|---|---|---|
| LU | `[L, U] = lu(A)` | 高斯消元 |
| QR | `[Q, R] = qr(A)` | 正交三角分解 |
| Cholesky | `R = chol(A)` | 对称正定（否则报错） |
| SVD | `[U, S, V] = svd(A)` | 奇异值分解（S 与 A 同形） |
| 特征值 | `e = eig(A)` | 特征值向量 |

- `svd`：`U` m×k、`S` 与 A 同形（对角为奇异值）、`V` k×n。
- `eig`：对称矩阵返回实特征值，可用 `sort(real(e))` 排序。
- `chol`：非正定报 `Adytum:CholeskyNotPD`。
- `rank`/`cond` 基于 SVD。

## 5. 特征值问题

- `e = eig(A)`；`[V, D] = eig(A)`（如实现支持）。
- 对称矩阵：`eig((A + A') / 2)` 保证实数。
- Rayleigh 商：`(x' * A * x) / (x' * x)`。
- 幂迭代：`y = A * x; x = y / norm(y);` 逼近主特征向量。

## 6. 稀疏矩阵

- 构造：`sparse(A)`、`sparse(i, j, v, m, n)`、`speye(n)`、`spdiags(...)`。
- 查询：`issparse(A)`、`nnz(A)`、`nonzeros(A)`、`full(A)`。
- 运算：稀疏加减乘、稀疏 `\`、`find(S)`。
- `sparse`/`full` 互转，数值一致。
- `S * v`、`S'`、`S + S` 保持稀疏。

## 7. 向量与矩阵统计

- `sum(A)`、`sum(A, dim)`；`prod`、`mean`、`median`、`std`、`var`。
- `min`/`max` 两输出：`[m, i] = max(v)`。
- `sort`、`sortrows`、`cumsum`、`cumprod`、`cummax`、`cummin`。
- 逐元素：`abs`、`sqrt`、`exp`、`log`、`floor`、`ceil`、`round`、`mod`、`rem`。
- 逻辑：`any`、`all`、`find`、`nnz`。

## 8. 多项式

- 表示：系数降幂行向量 `p = [1 -3 2]`。
- `polyval(p, x)`、`roots(p)`、`poly(r)`、`polyfit(x, y, n)`、`polyder`、`polyint`。
- `conv(p, q)`、`deconv(a, b)`。
- `fzero`、`fminsearch`、`integral`。
- `pchip`、`spline`、`interp1`。

## 9. 常用配方

### 9.1 最小二乘

```matlab
A = [1 1; 1 2; 1 3];
b = [1; 2; 2];
coef = A \ b;           % 最小二乘解
r = b - A * coef;       % 残差
```

### 9.2 解验证

```matlab
x = A \ b;
res = norm(A * x - b);
condA = cond(A);
```

### 9.3 不推荐显式求逆

- 解 `A x = b` 用 `\`；避免 `inv(A) * b`。

### 9.4 对称性检查

```matlab
sym = max(max(abs(A - A'))) < 1e-12;
```

### 9.5 维度检查

- `size(A, 2) == size(B, 1)`，否则 `DimensionMismatch`。
- 逐元素操作要求同形或标量。

## 10. 精度与稳定性

- `double`（IEEE-754 双精度）；`eps` 为机器精度。
- 条件数大时求逆不稳定；用 `\` 或 SVD 伪逆。
- `rank` 用奇异值阈值。
- 混合稀疏/稠密运算自动升格。

## 11. 常见错误与排错

- `DimensionMismatch`：检查 `size`。
- `SingularMatrix`/`RankDeficient`：检查行列式/条件数；用 `pinv`。
- `CholeskyNotPD`：只对对称正定矩阵。
- 索引越界：用 `size` 与 `end`。
- 本应实数却出现复数：对 `abs`/`real` 排序。

## 12. 小练习（可运行）

1. `A = [4 1; 1 3]; disp(det(A)); disp(trace(inv(A)));`
2. `A = magic(3); disp(rank(A)); disp(norm(A));`
3. `x = [1 2 3 4]; disp(polyfit(x, 2*x + 1, 1));`
4. `r = roots([1 -5 6]); disp(sort(real(r)));`
5. `A = [2 1; 1 2]; e = eig(A); disp(sort(real(e)));`
6. `A = [4 2; 2 5]; R = chol(A); disp(R(1, 1));`
7. `S = sparse([1 2], [2 3], [5 7], 3, 3); disp(nnz(S));`
8. `disp(norm([3 4])); disp(norm([3 4], 1)); disp(norm([3 4], inf));`
9. `v = 1:5; disp(cumsum(v)); disp([max(v), find(v == max(v))]);`
10. `x = A \ b; disp(norm(A*x - b));`

## 附录 A：常用函数速查

| 类别 | 函数 |
|---|---|
| 构造 | `zeros ones eye rand randn linspace reshape repmat cat diag kron toeplitz hilb hankel vander pascal compan magic` |
| 形状 | `size numel ndims length squeeze permute ipermute shiftdim rot90` |
| 基础 | `det inv pinv rank trace norm cond` |
| 分解 | `lu qr chol svd eig expm sqrtm` |
| 方程 | `\`、`/` |
| 稀疏 | `sparse speye spdiags issparse nnz nonzeros full` |
| 多项式 | `polyval roots poly polyfit polyder polyint conv deconv` |
| 统计 | `sum prod mean median std var cumsum cumprod sort sortrows` |

## 附录 B：维度规则

- 向量：`v`（1×n）与 n×1 形状不同；`v(:)` 变列，`v(:)'` 变行。
- `A * v`：形状由 A 决定。
- `v' * v` 内积（标量）；`v * v'` 外积（矩阵）。
- `sum(A, 1)` 按列；`sum(A, 2)` 按行。
- 单下标线性索引；双下标行/列。

## 附录 C：性能提示

- 预分配：`A = zeros(1, n)` 再填充。
- 向量化：用 `.*`/`sum` 替代逐元素循环。
- 稀疏结构用 `sparse` 构造并保持稀疏。
- 矩阵乘走专用内核。
- 标量循环可由 JIT 加速。
- 监控：`adytum bench --suite perf --json`、`--suite big`。

## 附录 D：构造速查表

| 构造 | 结果 | 说明 |
|---|---|---|
| `zeros(2, 3)` | 2×3 全 0 | |
| `ones(2, 3)` | 2×3 全 1 | |
| `eye(3)` | 单位阵 | `trace(eye(3)) == 3` |
| `magic(3)` | 幻方 | 行和相等 |
| `diag([1 2])` | 对角阵 | |
| `linspace(0, 1, 5)` | 等距 5 点 | 首 0 尾 1 |
| `repmat([1 2], 2, 2)` | 2×4 | 重复块 |
| `kron([1 2], [1; 1])` | 2×2 | Kronecker 积 |
| `reshape(1:6, 2, 3)` | 2×3 | 列主序 |
| `vander([1 2 3])` | 3×3 | Vandermonde |
| `hilb(3)` | 3×3 | 病态示例 |
| `toeplitz([1 2 3])` | 3×3 | Toeplitz |

## 附录 E：逐元素与矩阵（易错点）

| 写法 | 含义 |
|---|---|
| `A * B` | 矩阵乘法 |
| `A .* B` | 逐元素乘法 |
| `A / B` | 矩阵除法 |
| `A ./ B` | 逐元素除 |
| `A ^ 2` | 方阵幂 |
| `A .^ 2` | 逐元素平方 |
| `A'` | 共轭转置 |
| `A.'` | 非共轭转置 |
| `x' * y` | 内积 |

## 附录 F：稀疏与稠密

```matlab
S = sparse([1 2 2], [1 2 3], [4 5 6], 2, 3);
D = full(S);
n = nnz(S);
v = S * [1; 2; 3];
```

- `S(1, 1)` 支持索引读取。
- `S + 1` 的结果类型视实现而定；要确定性用 `full(S) + 1`。
- `.mat` 中稀疏保持稀疏。

## 附录 G：MATLAB 迁移注意点

- `x = A \ b` 行为一致。
- `svd` 的 `S` 与 A 同形。
- `chol` 返回上三角 `R`，`R'*R == A`。
- `eig` 返回向量（`[V, D]` 形式如支持）。
- `rank`/`cond` 基于 SVD，数值相近。
- `pinv` 默认容差 `max(size(A)) * eps(norm(A))`。

## 附录 H：更多练习

1. `A = pascal(4); disp(trace(A)); disp(det(A));`
2. `H = hilb(3); disp(round(cond(H)));`
3. `A = eye(3) * 2; disp(A \ [1; 2; 3]);`
4. `x = [1 2 3]; y = [4 5 6]; disp(dot(x, y)); disp(cross(x, y));`
5. `A = [1 2; 3 4]; [L, U] = lu(A); disp(norm(L * U - A));`
6. `A = [4 2; 2 5]; R = chol(A); disp(norm(R' * R - A));`
7. `[Q, R] = qr([1 2; 3 4]); disp(norm(Q * R - [1 2; 3 4]));`
8. `A = [1 2; 2 1]; e = eig(A); disp(sort(real(e))');`
9. `S = sparse([1 3], [2 2], [5 6], 3, 3); disp(nnz(S)); disp(S(3, 2));`
10. `p = polyfit([1 2 3], [2 4 6], 1); disp(round(p * 1e6) / 1e6);`

## 附录 I：常见问题

- **`A * B` 报维度不匹配？** 用 `.*` 做逐元素。
- **`inv(A)` 报奇异？** 用 `pinv(A)` 或 `\`。
- **`chol` 报非正定？** 检查对称性与正定性。
- **`eig` 返回复数？** 非对称矩阵可能复特征值。
- **`rank` 与 MATLAB 差 1？** 容差阈值略有差异。

## 附录 J：验证命令

```sh
./target/release/adytum eval "disp(det([1 2; 3 4]))"
./target/release/adytum oracle run --suite linalg --json
./target/release/adytum bench --suite perf --json
./target/release/adytum bench --suite big --json
```

- `linalg` 套件覆盖线性代数黄金值（41 例）。
- `perf`/`big` 提供矩阵乘、求解等基准。

## 附录 K：典型问题排查流程

1. 打印 `size` 与 `class` 确认维度/类型。
2. 检查是否误用 `*`/`.*`、`/`/`./`。
3. 检查是否需要转置（`A'` 与 `A.'`）。
4. 奇异矩阵：看 `cond`/`rank`；用 `pinv` 或 `\`。
5. 对称正定：`max(max(abs(A - A')))` 与 `eig`。
6. 稀疏：确认 `issparse`、`nnz` 是否符合预期。
7. 浮点比较：用容差 `abs(a - b) < 1e-9`。
8. 数值稳定性：避免 `inv(A) * b`；检查条件数。

## 附录 L：教学小项目

1. 用 `A \ b` 解 3×3 线性方程组并验证残差 < 1e-12。
2. 对随机 4×4 矩阵做 `qr` 并验证 `Q*R == A`（容差 1e-9）。
3. 构造对称正定矩阵 `A = M*M' + I` 并 `chol` 分解验证。
4. 用 `svd` 计算 `cond` 并与 `cond(A)` 比较。
5. 构造 5×5 稀疏三对角矩阵并统计 `nnz`。
6. 用 `polyfit` 拟合二次多项式并打印系数。
7. 用 `roots` 求 `x^2 - 5x + 6` 并排序。
8. 用 `eig` 求对称矩阵特征值并检查迹等于特征值之和。
9. 用 `cumsum` 计算前缀和并比较 `sum(v)`。
10. 用 `kron` 构造 Kronecker 积并检查维度。
