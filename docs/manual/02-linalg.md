# 02 矩阵与线性代数

本章覆盖矩阵构造、基本运算、线性方程、矩阵分解、特征值、稀疏矩阵与相关数值技巧。
所有例子都可以在 `adytum eval` 中直接运行。

## 1. 矩阵构造

- 字面量：`[1 2 3; 4 5 6]`、`[1, 2; 3, 4]`
- 生成函数：`zeros(m, n)`、`ones(m, n)`、`eye(n)`、`rand(...)`、`randn(...)`、
  `magic(n)`（幻方）、`pascal(n)`、`hilb(n)`、`vander(v)`、`hankel(c)`、
  `toeplitz(c)`、`compan(p)`、`kron(A, B)`、`diag(v)`。
- 范围：`linspace(a, b, n)`、`a:s:b`。
- 变换：`reshape(A, m, n)`、`repmat(A, r, c)`、`cat(dim, A, B)`、
  `horzcat`/`vertcat`、`rot90`、`fliplr`/`flipud`、`shiftdim`、`permute`、
  `ipermute`、`squeeze`。
- 信息：`size(A)`、`size(A, k)`、`numel(A)`、`ndims(A)`、`length(A)`。

### 1.1 列主序与线性索引

- MATLAB/Adytum 数组按列主序（column-major）存放。
- `A(:)` 线性化：`A = [1 2; 3 4]` → `A(:) = [1; 3; 2; 4]`。
- `A(i)` 是线性索引；`A(i, j)` 是二维索引；`A(i,j,k)` 为三维。
- `size(A)` 对 1×n 行向量返回 `[1 n]`，对 n×1 列向量返回 `[n 1]`。

## 2. 基本运算

### 2.1 加减与乘法

- `A + B`、`A - B`：同形维度或标量广播。
- `A * B`：矩阵乘（维度需相接）；`A .* B`：逐元素乘。
- 标量乘：`2 * A`、`A / 2`。
- 矩阵幂：`A^k`（方阵）；逐元素幂：`A.^k`。
- 叉积/点积：`cross(u, v)`、`dot(u, v)`。
- 范数：`norm(v)`（2-范数）、`norm(v, 1)`、`norm(v, inf)`、`norm(A, 'fro')`。

### 2.2 转置与共轭

- `A'`：共轭转置（实数即转置）。
- `A.'`：非共轭转置。
- `conj(A)`、`real(A)`、`imag(A)`、`abs(A)`、`angle(A)`。

### 2.3 矩阵函数

- `expm(A)`：矩阵指数（缩放平方 + Taylor）。
- `sqrtm(A)`：矩阵平方根（Denman-Beavers）。
- `trace(A)`、`det(A)`、`rank(A)`、`cond(A)`、`norm(A)`。
- `inv(A)`、`pinv(A)`（伪逆）。

## 3. 线性方程组

- 左除：`x = A \ b`（求解 `A x = b`）。
- 右除：`x = b / A`（等价 `x A = b`）。
- `A` 方阵且非奇异：等价 `inv(A) * b`（但更快更稳）。
- 超定/欠定：`\` 给出最小二乘/最小范数解。
- 稀疏 A 的部分路径走稀疏内核。
- 示例：

```matlab
A = [2 1; 1 3];
b = [3; 5];
x = A \ b;       % x = [0.8; 1.8]
r = norm(A * x - b);   % 残差 ~ 0
```

## 4. 矩阵分解

| 分解 | 调用 | 说明 |
|---|---|---|
| LU | `[L, U] = lu(A)` | 高斯消元（置换/单位下三角） |
| QR | `[Q, R] = qr(A)` | 正交三角分解 |
| Cholesky | `R = chol(A)` | 对称正定（否则 `CholeskyNotPD`） |
| SVD | `[U, S, V] = svd(A)` | 奇异值分解（`S` 与 A 同形，对角为奇异值） |
| 特征值 | `e = eig(A)` | 特征值向量 |

- `svd` 返回 `U` m×k、`S` 与 A 同形对角阵、`V` k×n（k = min(m,n)）。
- `eig` 对对称矩阵返回实特征值；可用 `sort(real(e))` 排序。
- `chol` 在非正定矩阵上报 `Adytum:CholeskyNotPD`。
- `rank` 用 SVD；`cond` 用奇异值比。

## 5. 特征值问题

- `e = eig(A)`：特征值（可能复）。
- `[V, D] = eig(A)`：特征向量/对角阵（如实现支持）。
- 对称矩阵：`e = eig((A + A')/2)` 保证实数。
- Rayleigh 商：`(x' * A * x) / (x' * x)`。
- 幂迭代（手写）：反复 `y = A*x; x = y / norm(y);` 逼近主特征向量。

## 6. 稀疏矩阵

- 构造：`sparse(A)`、`sparse(i, j, v, m, n)`、`speye(n)`、`spdiags(...)`。
- 查询：`issparse(A)`、`nnz(A)`、`nonzeros(A)`、`full(A)`。
- 运算：稀疏加减乘、稀疏 \（部分路径直接解）、`find(S)` 返回索引。
- `sparse`/`full` 互相转换；输出与稠密矩阵在数值上一致。
- `S * v`、`S'`、`S + S` 等保持稀疏。

## 7. 向量与矩阵统计

- `sum(A)`、`sum(A, dim)`；`prod`、`mean`、`median`、`std`、`var`。
- `min`/`max` 带两输出：`[m, i] = max(v)` 返回最大值及其下标。
- `sort(v)`、`sortrows(A, k)`、`cumsum`、`cumprod`、`cummax`、`cummin`。
- 逐元素：`abs`、`sqrt`、`exp`、`log`、`floor`、`ceil`、`round`、`mod`、`rem`。
- 逻辑：`any(A)`、`all(A)`、`find(A)`、`nnz(A)`。

## 8. 多项式

- 表示：系数降幂行向量 `p = [1 -3 2]`（`x^2 - 3x + 2`）。
- `polyval(p, x)` 求值；`roots(p)` 求根；`poly(r)` 由根构造。
- `polyfit(x, y, n)` 最小二乘拟合；`polyder(p)`、`polyint(p)`。
- `conv(p, q)` 卷积（多项式乘法）；`deconv(a, b)` 除法。
- `fzero(f, x0)` 求根；`fminsearch(f, x0)` 极小值；`integral(f, a, b)` 积分。
- `pchip`、`spline`、`interp1` 插值（分段 Hermite/样条/线性）。

## 9. 常用线性代数配方

### 9.1 最小二乘

```matlab
A = [1 1; 1 2; 1 3];
b = [1; 2; 2];
coef = A \ b;             % 最小二乘解
r = b - A * coef;         % 残差
```

### 9.2 正则方程 / 解验证

```matlab
x = A \ b;
res = norm(A * x - b);
condA = cond(A);
```

### 9.3 矩阵求逆不推荐

- 求解 `A x = b` 用 `\`；避免显式 `inv(A) * b`。
- 仅在需要矩阵逆本身时用 `inv(A)` 或 `pinv(A)`。

### 9.4 对称矩阵检查

```matlab
sym = max(max(abs(A - A'))) < 1e-12;
```

### 9.5 矩阵乘的维度检查

- `size(A, 2) == size(B, 1)`，否则 `DimensionMismatch`。
- 逐元素操作要求同形或标量。

## 10. 精度与稳定性

- 浮点 `double`（IEEE-754 双精度）；`eps` 给出机器精度。
- 条件数大时求逆不稳定；用 `\` 或 SVD 伪逆。
- `rank` 用奇异值阈值；`rcond` 近似。
- 与整数运算：`int32(7) / 2` 饱和/取整语义见语言章。
- 稀疏矩阵与稠密矩阵混合运算自动升格。

## 11. 常见错误与排错

- `DimensionMismatch`：检查 `size`。
- `SingularMatrix` / `RankDeficient`：检查行列式/条件数；改用 `pinv`。
- `CholeskyNotPD`：`chol` 只对对称正定；检查对称性。
- 索引越界：`size` 检查 + 使用 `end`。
- 复数出现于本应实数处：对 `abs`/`real` 排序或比较。

## 12. 小练习（可运行）

1. `A = [4 1; 1 3]; disp(det(A)); disp(trace(inv(A)));`
2. `A = magic(3); disp(rank(A)); disp(norm(A));`
3. `x = [1 2 3 4]; disp(polyfit(x, 2*x + 1, 1));`
4. `r = roots([1 -5 6]); disp(sort(real(r)));`
5. `A = [2 1; 1 2]; e = eig(A); disp(sort(real(e)));`
6. `A = [4 2; 2 5]; R = chol(A); disp(R(1, 1));`
7. `S = sparse([1 2], [2 3], [5 7], 3, 3); disp(nnz(S)); disp(full(S)(2, 3));`
8. `disp(norm([3 4])); disp(norm([3 4], 1)); disp(norm([3 4], inf));`
9. `v = 1:5; disp(cumsum(v)); disp([max(v), find(v == max(v))]);`
10. `x = A \ b` 的残差：`disp(norm(A*x - b))`。

## 附录 A：常用函数速查

| 类别 | 函数 |
|---|---|
| 构造 | `zeros ones eye rand randn linspace reshape repmat cat diag kron toeplitz hilb hankel vander pascal compan magic` |
| 形状 | `size numel ndims length squeeze permute ipermute shiftdim rot90` |
| 基础 | `det inv pinv rank trace norm cond` |
| 分解 | `lu qr chol svd eig expm sqrtm` |
| 方程 | `\`（左除）、`/`（右除） |
| 稀疏 | `sparse speye spdiags issarse nnz nonzeros full` |
| 多项式 | `polyval roots poly polyfit polyder polyint conv deconv` |
| 统计 | `sum prod mean median std var cumsum cumprod sort sortrows` |

## 附录 B：维度规则

- 向量：`v` 1×n 与 n×1 是不同形状；`v(:)` 变列向量；`v(:)'` 变行向量。
- `A * v`：向量的形状由 A 决定（行/列）。
- `v' * v`：内积（标量）；`v * v'`：外积（矩阵）。
- `sum(A, 1)` 按列求和（行向量）；`sum(A, 2)` 按行求和（列向量）。
- 单下标 `A(i)` 用线性索引；双下标 `A(i, j)` 用行/列下标。

## 附录 C：性能提示

- 预分配：`A = zeros(1, n)` 后再填充，避免在循环中 `A(end+1)` 扩容。
- 向量化：用 `.*`/`sum` 替代逐元素循环。
- 稀疏结构优先用 `sparse` 构造并保持稀疏。
- 矩阵乘走专用内核，比逐元素循环快得多。
- 标量循环可由 Cranelift JIT 加速（见 `docs/architecture.md`）。
- 监控性能：`adytum bench --suite perf --json` 和 `--suite big`。

## 附录 D：矩阵构造速查表

| 构造 | 结果 | 示例 |
|---|---|---|
| `zeros(2, 3)` | 2×3 全 0 | `sum(zeros(2,3)(:)) == 0` |
| `ones(2, 3)` | 2×3 全 1 | 同上为 6 |
| `eye(3)` | 3×3 单位阵 | `trace(eye(3)) == 3` |
| `magic(3)` | 3×3 幻方 | 行和相等 |
| `diag([1 2])` | 对角阵 | `diag(diag(A)) == A` |
| `linspace(0, 1, 5)` | 等距 5 点 | 首 0 尾 1 |
| `repmat([1 2], 2, 2)` | 2×4 重复块 | 2×2 块复制 |
| `kron([1 2], [1; 1])` | Kronecker 积 | 2×2 |
| `reshape(1:6, 2, 3)` | 2×3 重排 | 列主序 |
| `vander([1 2 3])` | Vandermonde | 3×3 |
| `hilb(3)` | Hilbert 矩阵 | 病态示例 |
| `toeplitz([1 2 3])` | Toeplitz | 3×3 |

## 附录 E：逐元素 vs 矩阵（易错点）

| 写法 | 含义 |
|---|---|
| `A * B` | 矩阵乘法 |
| `A .* B` | 逐元素乘法（同形或标量） |
| `A / B` | 等价 `A * inv(B)`（矩阵除法） |
| `A ./ B` | 逐元素除 |
| `A ^ 2` | 方阵幂 |
| `A .^ 2` | 每个元素平方 |
| `A'` | 共轭转置 |
| `A.'` | 非共轭转置 |
| `x * y`（x 行、y 列） | 标量内积 |
| `x' * y`（同列） | 内积 |

- 混用 `*` 与 `.*` 是最常见的维度错误来源。
- 标量乘矩阵用 `2 * A`，不必写 `2 .* A`。

## 附录 F：典型 LU/QR 数值示例

```matlab
A = [4 3; 6 3];
d = det(A);            % -6
iA = inv(A);
[q, r] = qr(A);
[u, s, v] = svd(A);     % s(1,1) 为最大奇异值
```

- 对病态矩阵（如 `hilb(6)`）行列式小、条件数大，求逆不稳定。
- `pinv` 对秩亏矩阵给出最小范数解。
- `chol` 只接受对称正定：`chol(A*A')` 通常可用。

## 附录 G：稀疏与稠密混合

```matlab
S = sparse([1 2 2], [1 2 3], [4 5 6], 2, 3);   % 2x3 稀疏
D = full(S);                                    % 转稠密
n = nnz(S);                                     % 3
v = S * [1; 2; 3];                              % 稀疏-向量乘
```

- `S(1, 1)` 支持索引读取。
- `S + 1`（稀疏 + 标量）会生成稠密或稀疏视实现而定；要确定性用 `full(S) + 1`。
- 保存/加载：稀疏矩阵在 `.mat` 中保持稀疏。

## 附录 H：从 MATLAB 迁移的注意点

- `x = A \ b` 的行为一致（左除求解）。
- `svd` 的 `S` 与 A 同形（MATLAB 在 economy 模式可能只给方阵）。
- `chol` 返回上三角 `R` 使 `R'*R == A`。
- `eig` 返回向量（不返回对角阵，除非 `[V,D]` 形式）。
- `rank`/`cond` 基于 SVD，与 MATLAB 数值相近（浮点误差内）。
- `norm(A, 'fro')` 等字符串参数请照写。
- `pinv(A)` 默认容差 = `max(size(A)) * eps(norm(A))`。
- 稀疏函数名：`speye`、`spdiags`、`sparse`、`full`、`issparse`、`nnz`、`nonzeros`。

## 附录 I：更多可运行练习

1. `A = pascal(4); disp(trace(A)); disp(det(A));`
2. `H = hilb(3); disp(round(cond(H)));`
3. `A = eye(3) * 2; disp(A \ [1; 2; 3]);`
4. `x = [1 2 3]; y = [4 5 6]; disp(dot(x, y)); disp(cross(x, y));`
5. `A = [1 2; 3 4]; [L, U] = lu(A); disp(norm(L * U - A));`
6. `A = [4 2; 2 5]; R = chol(A); disp(norm(R' * R - A));`
7. `[Q, R] = qr([1 2; 3 4]); disp(norm(Q * R - [1 2; 3 4]));`
8. `A = [1 2; 2 1]; e = eig(A); disp(sort(real(e))');`
9. `v = [3 1 2]; [s, i] = sort(v); disp([s; i]);`
10. `S = sparse([1 3], [2 2], [5 6], 3, 3); disp(nnz(S)); disp(S(3, 2));`
11. `A = rand(3); disp(rank(A));`（随机矩阵一般满秩）
12. `p = polyfit([1 2 3], [2 4 6], 1); disp(round(p * 1e6) / 1e6);`

## 附录 J：常见问题

- **为什么 `A * B` 报维度不匹配？** 矩阵乘要求 `size(A,2) == size(B,1)`；
  逐元素想用 `.*`。
- **`inv(A)` 报奇异？** A 不可逆；用 `pinv(A)` 或改用 `\`。
- **`chol` 报非正定？** 检查对称性 `A == A'` 与特征值正性。
- **`svd` 的第三输出与第二输出尺寸不一致？** 本实现 `S` 与 A 同形。
- **`eig` 返回复数？** 非对称矩阵可能有复特征值；取 `real`/`abs` 排序。
- **稀疏矩阵显示为稠密？** 用 `full(S)` 明确转换；`sparse` 显示为稀疏。
- **`rank` 与 MATLAB 差 1？** 浮点容差与阈值略不同；以 `svd` 奇异值判断为准。
- **为什么没有 `linsolve`/`inv` 的某些选项？** 见 `docs/compat.md` 的差异表。
