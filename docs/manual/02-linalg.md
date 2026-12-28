# 02 矩阵与线性代数

- 构造：`zeros/ones/eye/linspace/repmat/reshape/colon`；`a:b:c` 区间。
- 运算：`+ - * / \ .* ./ .^ '`、比较与逻辑运算。
- 求解：`A \ b`、`A / B`、`inv`、`pinv`、`det`、`rank`、`norm`、`trace`。
- 分解：`lu`、`qr`、`chol`、`svd`、`eig`；`expm` 等。
- 稀疏：`sparse`、`full`、`nnz`、`speye`、`spdiags`，稀疏加减乘与 `S(i,j)=v`、零值删除、越界增长（CSC）。
- 索引：1 基、线性索引、`end`、逻辑掩码、`:` 切片、删除 `A(:,1)=[]`。
