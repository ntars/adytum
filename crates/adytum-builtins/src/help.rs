//! Built-in help entries (RT-09d): 4-line reference cards for core builtins.
//!
//! Each entry is exactly four lines:
//! `<signature> — <title>` / `  说明：...` / `  示例：...` / `  参见：...`.

/// Core builtins covered by the built-in help library (RT-09d).
pub const HELP_NAMES: &[&str] = &[
    "sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "exp", "log",
    "log2", "log10", "sqrt", "abs", "sign", "floor", "ceil", "round", "mod", "rem", "fix", "real",
    "imag", "conj", "angle", "complex", "isreal", "isnan", "isinf", "isfinite", "zeros", "ones",
    "eye", "rand", "randn", "linspace", "reshape", "repmat", "size", "length", "numel", "ndims",
    "cat", "horzcat", "vertcat", "diag", "trace", "sum", "prod", "mean", "median", "std", "var",
    "min", "max", "cumsum", "diff", "sort", "find", "any", "all", "plot", "figure", "title",
    "xlabel", "ylabel", "legend", "print", "saveas", "disp", "fprintf", "sprintf", "num2str",
    "str2num", "strsplit", "strjoin", "error", "warning", "assert", "true", "false", "eig", "fft",
    "ifft", "inv", "det", "norm", "lu", "qr", "svd", "qz", "gsvd", "rank", "pinv", "roots", "poly",
];

/// Returns the 4-line help text for `name`, or `None` when unknown.
/// Explicit entries are preferred; every registered builtin falls back to a
/// generic 4-line card (RT-09e coverage).
pub fn help_text(name: &str) -> Option<String> {
    if let Some(text) = explicit_help(name) {
        return Some(text.to_string());
    }
    if crate::is_builtin(name) {
        return Some(format!(
            "{name} — 内建函数\n  说明：{name} 为 Adytum 内建函数；完整参数与行为见 docs/api-reference.md。\n  示例：help {name}\n  参见：docs/api-reference.md"
        ));
    }
    None
}

fn explicit_help(name: &str) -> Option<&'static str> {
    match name {
        "sin" => Some(
            "sin(x) — 正弦（弧度）\n  说明：对标量/数组逐元素求 sin；复数输入按复正弦。\n  示例：y = sin(pi/6); disp(y)\n  参见：cos, sind, asin",
        ),
        "cos" => Some(
            "cos(x) — 余弦（弧度）\n  说明：对标量/数组逐元素求 cos；复数输入按复余弦。\n  示例：y = cos(0); disp(y)\n  参见：sin, cosd, acos",
        ),
        "tan" => Some(
            "tan(x) — 正切（弧度）\n  说明：逐元素求 tan；奇异点附近数值较大。\n  示例：y = tan(pi/4); disp(y)\n  参见：sin, cos, tand",
        ),
        "asin" => Some(
            "asin(x) — 反正弦\n  说明：逐元素求 asin（弧度）；|x|>1 给复结果/NaN。\n  示例：y = asin(1); disp(y)\n  参见：sin, acos, atan",
        ),
        "acos" => Some(
            "acos(x) — 反余弦\n  说明：逐元素求 acos（弧度）。\n  示例：y = acos(1); disp(y)\n  参见：cos, asin, atan",
        ),
        "atan" => Some(
            "atan(x) — 反正切\n  说明：逐元素求 atan（弧度）。\n  示例：y = atan(1); disp(y)\n  参见：atan2, tan, asin",
        ),
        "atan2" => Some(
            "atan2(y, x) — 四象限反正切\n  说明：按 (y,x) 符号返回 (-pi, pi] 范围角度。\n  示例：y = atan2(1, 1); disp(y)\n  参见：atan, sin, cos",
        ),
        "sinh" => Some(
            "sinh(x) — 双曲正弦\n  说明：逐元素求 sinh。\n  示例：y = sinh(1); disp(y)\n  参见：cosh, tanh, asinh",
        ),
        "cosh" => Some(
            "cosh(x) — 双曲余弦\n  说明：逐元素求 cosh。\n  示例：y = cosh(1); disp(y)\n  参见：sinh, tanh",
        ),
        "tanh" => Some(
            "tanh(x) — 双曲正切\n  说明：逐元素求 tanh。\n  示例：y = tanh(1); disp(y)\n  参见：sinh, cosh",
        ),
        "exp" => Some(
            "exp(x) — 指数函数\n  说明：逐元素求 e^x。\n  示例：y = exp(1); disp(y)\n  参见：log, log2, log10",
        ),
        "log" => Some(
            "log(x) — 自然对数\n  说明：逐元素求 ln x；负数给复结果。\n  示例：y = log(exp(3)); disp(y)\n  参见：log2, log10, exp",
        ),
        "log2" => Some(
            "log2(x) — 以 2 为底对数\n  说明：逐元素求 log2 x。\n  示例：y = log2(8); disp(y)\n  参见：log, log10",
        ),
        "log10" => Some(
            "log10(x) — 以 10 为底对数\n  说明：逐元素求 log10 x。\n  示例：y = log10(1000); disp(y)\n  参见：log, log2",
        ),
        "sqrt" => Some(
            "sqrt(x) — 平方根\n  说明：逐元素平方根；负数给复主根。\n  示例：y = sqrt(9); disp(y)\n  参见：abs, power, nthroot",
        ),
        "abs" => Some(
            "abs(x) — 绝对值/模\n  说明：实数取绝对值，复数取模 |z|。\n  示例：y = abs(3 + 4i); disp(y)\n  参见：sign, angle, norm",
        ),
        "sign" => Some(
            "sign(x) — 符号函数\n  说明：正数 1、负数 -1、零 0。\n  示例：y = sign(-2); disp(y)\n  参见：abs, sqrt",
        ),
        "floor" => Some(
            "floor(x) — 向下取整\n  说明：逐元素取不大于 x 的最大整数。\n  示例：y = floor(2.7); disp(y)\n  参见：ceil, round, fix",
        ),
        "ceil" => Some(
            "ceil(x) — 向上取整\n  说明：逐元素取不小于 x 的最小整数。\n  示例：y = ceil(2.1); disp(y)\n  参见：floor, round, fix",
        ),
        "round" => Some(
            "round(x) — 四舍五入\n  说明：逐元素取最近整数（.5 远离零）。\n  示例：y = round(2.5); disp(y)\n  参见：floor, ceil, fix",
        ),
        "mod" => Some(
            "mod(x, m) — 取模\n  说明：结果符号随 m（与 rem 不同）。\n  示例：y = mod(-1, 3); disp(y)\n  参见：rem, floor, idivide",
        ),
        "rem" => Some(
            "rem(x, m) — 取余\n  说明：结果符号随 x。\n  示例：y = rem(-1, 3); disp(y)\n  参见：mod, floor",
        ),
        "fix" => Some(
            "fix(x) — 向零取整\n  说明：逐元素向零截断。\n  示例：y = fix(-2.7); disp(y)\n  参见：floor, ceil, round",
        ),
        "real" => Some(
            "real(z) — 复数的实部\n  说明：返回实部；实数输入原样返回。\n  示例：y = real(1 + 2i); disp(y)\n  参见：imag, conj, angle",
        ),
        "imag" => Some(
            "imag(z) — 复数的虚部\n  说明：返回虚部；实数输入为 0。\n  示例：y = imag(1 + 2i); disp(y)\n  参见：real, conj",
        ),
        "conj" => Some(
            "conj(z) — 复共轭\n  说明：虚部取反。\n  示例：y = conj(1 + 2i); disp(y)\n  参见：real, imag, transpose",
        ),
        "angle" => Some(
            "angle(z) — 相位角\n  说明：返回 atan2(imag, real)，范围 (-pi, pi]。\n  示例：y = angle(1i); disp(y)\n  参见：abs, atan2, real",
        ),
        "complex" => Some(
            "complex(a, b) — 构造复数\n  说明：由实部 a 与虚部 b 构造复数组。\n  示例：z = complex(1, 2); disp(z)\n  参见：real, imag, conj",
        ),
        "isreal" => Some(
            "isreal(x) — 是否实数\n  说明：复数存储但虚部为零仍为 false。\n  示例：disp(isreal(1 + 2i))\n  参见：isnan, isinf, isfinite",
        ),
        "isnan" => Some(
            "isnan(x) — 是否 NaN\n  说明：逐元素判断 NaN，返回逻辑数组。\n  示例：disp(isnan(NaN))\n  参见：isinf, isfinite",
        ),
        "isinf" => Some(
            "isinf(x) — 是否无穷\n  说明：逐元素判断 ±Inf。\n  示例：disp(isinf(1/0))\n  参见：isnan, isfinite",
        ),
        "isfinite" => Some(
            "isfinite(x) — 是否有限\n  说明：逐元素判断非 NaN 且非 Inf。\n  示例：disp(isfinite(1))\n  参见：isnan, isinf",
        ),
        "zeros" => Some(
            "zeros(m, n, ...) — 全零数组\n  说明：生成指定尺寸的全零数组（默认 double）。\n  示例：A = zeros(2, 3); disp(size(A))\n  参见：ones, eye, rand",
        ),
        "ones" => Some(
            "ones(m, n, ...) — 全一数组\n  说明：生成指定尺寸的全一数组。\n  示例：A = ones(2); disp(A)\n  参见：zeros, eye, fill",
        ),
        "eye" => Some(
            "eye(n) — 单位矩阵\n  说明：生成 n×n 单位矩阵（可指定 m,n）。\n  示例：I = eye(3); disp(trace(I))\n  参见：zeros, ones, diag",
        ),
        "rand" => Some(
            "rand(m, n, ...) — 均匀随机数\n  说明：生成 (0,1) 均匀分布随机数（可设 rng 种子）。\n  示例：x = rand(1000, 1); disp(mean(x) > 0)\n  参见：randn, rng, randperm",
        ),
        "randn" => Some(
            "randn(m, n, ...) — 标准正态随机数\n  说明：生成 N(0,1) 正态分布随机数。\n  示例：x = randn(1000, 1); disp(std(x) > 0)\n  参见：rand, rng",
        ),
        "linspace" => Some(
            "linspace(a, b, n) — 线性等分\n  说明：在 [a,b] 上生成 n 个等距点（默认 100）。\n  示例：x = linspace(0, 1, 5); disp(x)\n  参见：colon, logspace",
        ),
        "reshape" => Some(
            "reshape(A, m, n, ...) — 重排形状\n  说明：按列优先把 A 重排为指定尺寸（元素数不变）。\n  示例：A = reshape(1:6, 2, 3); disp(size(A))\n  参见：size, squeeze, permute",
        ),
        "repmat" => Some(
            "repmat(A, m, n) — 复制平铺\n  说明：把 A 按 m×n 平铺复制。\n  示例：B = repmat([1 2], 2, 2); disp(size(B))\n  参见：cat, kron, reshape",
        ),
        "size" => Some(
            "size(A [, dim]) — 数组尺寸\n  说明：[m, n] = size(A) 返回各维长度；可只取某维。\n  示例：[m, n] = size(zeros(2, 3)); disp(m)\n  参见：length, numel, ndims",
        ),
        "length" => Some(
            "length(A) — 最大维长度\n  说明：返回各维中的最大长度（向量即元素数）。\n  示例：disp(length([1 2 3]))\n  参见：size, numel, ndims",
        ),
        "numel" => Some(
            "numel(A) — 元素总数\n  说明：返回元素总个数。\n  示例：disp(numel(zeros(2, 3)))\n  参见：size, length, ndims",
        ),
        "ndims" => Some(
            "ndims(A) — 维数\n  说明：返回数组维数（不小于 2）。\n  示例：disp(ndims(zeros(2, 3)))\n  参见：size, length, numel",
        ),
        "cat" => Some(
            "cat(dim, A, B, ...) — 按维拼接\n  说明：沿第 dim 维拼接数组。\n  示例：C = cat(1, [1 2], [3 4]); disp(size(C))\n  参见：horzcat, vertcat",
        ),
        "horzcat" => Some(
            "horzcat(A, B, ...) / [A, B] — 水平拼接\n  说明：沿列方向拼接（列数相加）。\n  示例：C = horzcat([1;2], [3;4]); disp(size(C))\n  参见：vertcat, cat",
        ),
        "vertcat" => Some(
            "vertcat(A, B, ...) / [A; B] — 垂直拼接\n  说明：沿行方向拼接（行数相加）。\n  示例：C = vertcat([1 2], [3 4]); disp(size(C))\n  参见：horzcat, cat",
        ),
        "diag" => Some(
            "diag(v) / diag(A, k) — 对角矩阵/对角线\n  说明：向量生成对角阵；矩阵提取第 k 条对角线。\n  示例：d = diag([1 2 3]); disp(trace(d))\n  参见：trace, eye, triu",
        ),
        "trace" => Some(
            "trace(A) — 矩阵的迹\n  说明：对角线元素之和（等于特征值之和）。\n  示例：disp(trace([1 2; 3 4]))\n  参见：diag, det, eig",
        ),
        "sum" => Some(
            "sum(A [, dim]) / sum(A, 'all') — 求和\n  说明：沿默认首非单元素维求和；支持 'all'/'omitnan'。\n  示例：disp(sum([1 2 3]))\n  参见：prod, cumsum, mean",
        ),
        "prod" => Some(
            "prod(A [, dim]) — 连乘\n  说明：沿默认首非单元素维求积；'all' 返回总积。\n  示例：disp(prod([1 2 3]))\n  参见：sum, cumprod",
        ),
        "mean" => Some(
            "mean(A [, dim]) / mean(A, 'all') — 算术平均\n  说明：沿维求平均；omitnan 忽略 NaN。\n  示例：disp(mean([1 2 3]))\n  参见：sum, median, std",
        ),
        "median" => Some(
            "median(A [, dim]) — 中位数\n  说明：排序取中位；复数按 (|z|,arg) 排序。\n  示例：disp(median([3 1 2]))\n  参见：mean, sort, quantile",
        ),
        "std" => Some(
            "std(A [, w, dim]) — 标准差\n  说明：默认按 N-1 归一；支持 'omitnan'/'all'。\n  示例：disp(std([1 2 3]))\n  参见：var, mean, rms",
        ),
        "var" => Some(
            "var(A [, w, dim]) — 方差\n  说明：默认按 N-1 归一；复数用 |z-mean|^2。\n  示例：disp(var([1 2 3]))\n  参见：std, mean",
        ),
        "min" => Some(
            "min(A [, B]) / [m, i] = min(A) — 最小值\n  说明：逐元素或沿维取最小；默认忽略 NaN。\n  示例：[m, i] = min([3 1 2]); disp(m)\n  参见：max, sort, bounds",
        ),
        "max" => Some(
            "max(A [, B]) / [m, i] = max(A) — 最大值\n  说明：逐元素或沿维取最大；默认忽略 NaN。\n  示例：[m, i] = max([3 1 2]); disp(m)\n  参见：min, sort, bounds",
        ),
        "cumsum" => Some(
            "cumsum(A [, dim]) — 累积和\n  说明：沿维累积求和（不接受 omitnan 标志）。\n  示例：disp(cumsum([1 2 3]))\n  参见：cumprod, sum, diff",
        ),
        "diff" => Some(
            "diff(A [, n]) — 差分\n  说明：沿首非单元素维做 n 阶前向差分。\n  示例：disp(diff([1 3 6]))\n  参见：cumsum, gradient",
        ),
        "sort" => Some(
            "sort(A [, descend]) / [s, i] = sort(A) — 排序\n  说明：升序或 'descend'；支持 cellstr 字典序。\n  示例：[s, i] = sort([3 1 2]); disp(s)\n  参见：sortrows, max, min",
        ),
        "find" => Some(
            "find(A [, k]) — 非零下标\n  说明：返回非零元素的线性下标（可限制个数）。\n  示例：disp(find([0 1 0 1]))\n  参见：any, all, nonzeros",
        ),
        "any" => Some(
            "any(A [, dim]) — 任一非零\n  说明：逐行/整体判断是否存在非零元素。\n  示例：disp(any([0 1]))\n  参见：all, find",
        ),
        "all" => Some(
            "all(A [, dim]) — 全部非零\n  说明：逐行/整体判断是否全部非零。\n  示例：disp(all([1 1 0]))\n  参见：any, find",
        ),
        "plot" => Some(
            "plot(x, y [, LineSpec]) / plot(y) — 二维曲线\n  说明：绘制曲线；支持线型/颜色/线宽 Name-Value。\n  示例：x = 0:0.1:1; plot(x, sin(x));\n  参见：figure, xlabel, ylabel, legend",
        ),
        "figure" => Some(
            "figure([h]) / figure('Visible','off') — 创建图形窗口\n  说明：新建或切换图窗；headless 模式仅离屏渲染。\n  示例：figure('Visible', 'off'); plot(1:5);\n  参见：plot, saveas, print",
        ),
        "title" => Some(
            "title('text') — 图标题\n  说明：设置当前坐标轴标题（支持中文）。\n  示例：plot(1:3); title('Sin 正弦');\n  参见：xlabel, ylabel, legend",
        ),
        "xlabel" => Some(
            "xlabel('text') — x 轴标签\n  说明：设置当前坐标轴 x 轴标签。\n  示例：plot(1:3); xlabel('t');\n  参见：ylabel, title",
        ),
        "ylabel" => Some(
            "ylabel('text') — y 轴标签\n  说明：设置当前坐标轴 y 轴标签。\n  示例：plot(1:3); ylabel('y');\n  参见：xlabel, title",
        ),
        "legend" => Some(
            "legend('a', 'b', ...) — 图例\n  说明：为曲线添加图例条目。\n  示例：plot(1:3); legend('sin');\n  参见：title, plot",
        ),
        "print" => Some(
            "print(fig, file, '-dpng') — 输出图形\n  说明：把图窗导出为 PNG/SVG/PDF 文件。\n  示例：figure('Visible','off'); plot(1:3); print(gcf, 'a.png', '-dpng');\n  参见：saveas, figure",
        ),
        "saveas" => Some(
            "saveas(fig, file, format) — 另存图形\n  说明：按扩展名/格式保存当前图窗。\n  示例：figure('Visible','off'); plot(1:3); saveas(gcf, 'a.svg');\n  参见：print, figure",
        ),
        "disp" => Some(
            "disp(x) — 显示值\n  说明：打印变量值或文本（不显示变量名）。\n  示例：disp(2 + 3)\n  参见：fprintf, sprintf, num2str",
        ),
        "fprintf" => Some(
            "fprintf(fmt, a, ...) — 格式化输出\n  说明：按 printf 风格格式化并打印到输出流。\n  示例：fprintf('%d\n', 7)\n  参见：sprintf, disp",
        ),
        "sprintf" => Some(
            "sprintf(fmt, a, ...) — 格式化字符串\n  说明：返回格式化后的字符串（不打印）。\n  示例：s = sprintf('%d-%d', 1, 2); disp(s)\n  参见：fprintf, num2str",
        ),
        "num2str" => Some(
            "num2str(x [, prec]) — 数字转文本\n  说明：把数值转换为可读字符串（可指定精度）。\n  示例：s = num2str(pi, 4); disp(s)\n  参见：str2num, sprintf, str2double",
        ),
        "str2num" => Some(
            "str2num(s) — 文本转数字\n  说明：把字符串解析为数值（可含矩阵）。\n  示例：x = str2num('2 + 3'); disp(x)\n  参见：num2str, str2double",
        ),
        "strsplit" => Some(
            "strsplit(s, delim) — 拆分字符串\n  说明：按分隔符拆分，返回 cellstr。\n  示例：c = strsplit('a,b', ','); disp(c{2})\n  参见：strjoin, strtok",
        ),
        "strjoin" => Some(
            "strjoin(c, delim) — 拼接 cellstr\n  说明：用分隔符把 cellstr 拼成一个字符串。\n  示例：s = strjoin({'a','b'}, ','); disp(s)\n  参见：strsplit, strcat",
        ),
        "error" => Some(
            "error(id, fmt, ...) / error(msg) — 抛出错误\n  说明：抛出带标识与消息的错误（可被 try/catch 捕获）。\n  示例：try; error('my:id', 'boom'); catch e; disp(e.message); end\n  参见：warning, assert, MException",
        ),
        "warning" => Some(
            "warning(id, fmt, ...) / warning('on'|'off'|'query', id) — 发出警告\n  说明：输出警告消息并记录到 lastwarn。\n  示例：warning('my:id', 'watch out');\n  参见：error, lastwarn",
        ),
        "assert" => Some(
            "assert(cond [, msg]) — 断言\n  说明：条件为假时抛错终止。\n  示例：assert(1 + 1 == 2);\n  参见：error, warning",
        ),
        "true" => Some(
            "true(m, n, ...) — 逻辑真\n  说明：生成逻辑 1（可指定尺寸）。\n  示例：A = true(2); disp(class(A))\n  参见：false, logical",
        ),
        "false" => Some(
            "false(m, n, ...) — 逻辑假\n  说明：生成逻辑 0（可指定尺寸）。\n  示例：A = false(2); disp(A)\n  参见：true, logical",
        ),
        "eig" => Some(
            "eig(A) / [V, D] = eig(A) — 特征值与特征向量\n  说明：一般方阵用平衡复位移 QR；[V,D] 保证残差；对称矩阵用 Jacobi。\n  示例：[V, D] = eig([1 2; 3 4]); disp(norm([1 2; 3 4]*V - V*D) < 1e-9)\n  参见：eigs, svd, poly",
        ),
        "fft" => Some(
            "fft(x [, n, dim]) — 离散傅里叶变换\n  说明：按行/列维做 DFT（radix-2/混合基/Bluestein），保持输入形状。\n  示例：y = fft([1 2 3 4]); disp(abs(y(1)))\n  参见：ifft, fft2, fftn",
        ),
        "ifft" => Some(
            "ifft(x [, n, dim]) — 逆离散傅里叶变换\n  说明：fft 的逆变换，按维除以长度归一。\n  示例：x = ifft(fft([1 2 3 4])); disp(max(abs(round(x) - [1 2 3 4])))\n  参见：fft, ifft2",
        ),
        "inv" => Some(
            "inv(A) — 矩阵求逆\n  说明：方阵逆（LU 求解）；奇异时报错。\n  示例：B = inv([2 1; 1 2]); disp(B(1,1))\n  参见：pinv, lu, det",
        ),
        "det" => Some(
            "det(A) — 行列式\n  说明：LU 分解求行列式（含置换符号）。\n  示例：disp(det([1 2; 3 4]))\n  参见：inv, lu, poly",
        ),
        "norm" => Some(
            "norm(A [, p]) — 范数\n  说明：向量/矩阵的 2-范数、'fro'、inf、1 范数；复数取模。\n  示例：disp(norm([3 4]))\n  参见：abs, cond, svd",
        ),
        "lu" => Some(
            "lu(A) / [L, U, P] = lu(A) — LU 分解\n  说明：带部分主元分解，满足 P*A = L*U（排列用置换向量表示）。\n  示例：[L, U, P] = lu([4 3; 6 3]); disp(trace(L))\n  参见：qr, chol, inv",
        ),
        "qr" => Some(
            "qr(A) / [Q, R] = qr(A) — QR 分解\n  说明：正交/酉 Q 与上三角 R，A = Q*R。\n  示例：[Q, R] = qr([1 2; 3 4]); disp(norm(Q*R - [1 2; 3 4]) < 1e-9)\n  参见：lu, svd, orth",
        ),
        "svd" => Some(
            "svd(A) / [U, S, V] = svd(A) — 奇异值分解\n  说明：奇异值降序；经济型 [U,S,V] 满足 A = U*S*V'。\n  示例：s = svd([1 2; 3 4]); disp(s(1) > s(2))\n  参见：eig, qr, pinv",
        ),
        "qz" => Some(
            "qz(A,B) / [AA,BB,Q,Z] = qz(A,B) — 广义 Schur 分解\n  说明：A=Q*AA*Z'、B=Q*BB*Z'；默认实拟上三角，'complex' 严格上三角。\n  示例：[AA,BB,Q,Z] = qz([1 2;3 4],[2 1;1 3]); disp(norm(Q'*Q-eye(2)) < 1e-9)\n  参见：schur, eig, gsvd",
        ),
        "gsvd" => Some(
            "gsvd(A,B) / [U,V,X,C,S] = gsvd(A,B) — 广义奇异值分解\n  说明：A=U*C*X'、B=V*S*X'，C'C+S'S=I；支持满秩与欠定形状。\n  示例：[U,V,X,C,S] = gsvd([1 2;3 4],eye(2)); disp(norm(U*C*X'-[1 2;3 4]) < 1e-9)\n  参见：svd, qz, eig",
        ),
        "rank" => Some(
            "rank(A) — 秩\n  说明：按 SVD 容差统计非零奇异值个数。\n  示例：disp(rank([1 2; 2 4]))\n  参见：svd, det, rref",
        ),
        "pinv" => Some(
            "pinv(A) — 伪逆（Moore-Penrose）\n  说明：由 SVD 构造极小范数最小二乘解。\n  示例：x = pinv([1 2]) * [1; 2]; disp(size(x))\n  参见：inv, svd, lsqminnorm",
        ),
        "roots" => Some(
            "roots(p) — 多项式求根\n  说明：companion 特征值 + Newton 抛光；实系数保持共轭成对。\n  示例：r = roots([1 -3 2]); disp(sort(r))\n  参见：poly, polyval, fzero",
        ),
        "poly" => Some(
            "poly(r) / poly(A) — 多项式构造/特征多项式\n  说明：向量为根做卷积；方阵用 Hessenberg 特征多项式递推。\n  示例：disp(poly([1 2 3]))\n  参见：roots, polyval, charpoly",
        ),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_entries_have_four_lines() {
        for name in HELP_NAMES {
            let text = help_text(name).unwrap_or_else(|| panic!("missing help entry for {name}"));
            let lines: Vec<&str> = text.lines().collect();
            assert!(lines.len() >= 4, "{name}: {text}");
            assert!(text.contains(" 说明："), "{name}");
            assert!(
                text.contains(" 示例：") || text.contains("Example"),
                "{name}"
            );
            assert!(
                text.contains(" 参见：") || text.contains("See also"),
                "{name}"
            );
        }
    }

    #[test]
    fn every_builtin_has_help() {
        let mut missing = Vec::new();
        for name in crate::builtin_names() {
            if name.starts_with('_') {
                continue;
            }
            let Some(text) = help_text(name) else {
                missing.push(*name);
                continue;
            };
            let lines: Vec<&str> = text.lines().collect();
            if lines.len() < 4
                || !text.contains(" 说明：")
                || !text.contains(" 示例：")
                || !text.contains(" 参见：")
                || (HELP_NAMES.contains(name) && explicit_help(name).is_none())
            {
                missing.push(*name);
            }
        }
        assert!(
            missing.is_empty(),
            "builtins lacking 4-line help: {missing:?}"
        );
    }

    #[test]
    fn required_names_present() {
        for name in ["sin", "plot", "mean", "eig"] {
            let text = help_text(name).expect(name);
            assert!(text.lines().count() >= 4);
            assert!(text.contains("("));
        }
        assert!(help_text("no_such_builtin").is_none());
    }
}
