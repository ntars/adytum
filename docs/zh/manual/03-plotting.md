# 03 绘图与导出（中文）

本章覆盖图形对象模型、二维/三维绘图、标注、子图、导出（PNG/SVG/PDF/EPS）、
无头（headless）约定与常见问题。1.x 无交互窗口（ADR 0016）。

## 1. 图形对象模型

- `figure` / `gcf`：创建或切换当前图窗（内存对象，无真实窗口）。
- `figure('Visible','off')`：接受（headless 常用）。
- `axes`：`subplot(m, n, k)` 选择子图；`gca` 取得当前坐标区。
- `clf` 清空当前图；`close` / `close all` 关闭图窗。
- `hold on/off`：保持/清空当前坐标区。
- `drawnow`：空操作（headless 无需刷新）。
- 批量脚本结束后用 `saveas` 导出。

## 2. 二维绘图

| 函数 | 说明 |
|---|---|
| `plot(y)` / `plot(x, y)` | 折线 |
| `plot(x, y, 'r--')` | 带样式字符 |
| `scatter(x, y)` | 散点 |
| `bar(x, h)` / `barh` | 柱状图 |
| `hist(v)` / `histogram(v)` | 直方图 |
| `area(x, y)` | 面积图 |
| `stem(x, y)` | 茎图 |
| `stairs(x, y)` | 阶梯图 |
| `errorbar(x, y, e)` | 误差棒 |
| `loglog` / `semilogx` / `semilogy` | 对数坐标 |
| `contour` / `contourf` / `contour3` | 等高线 |
| `imagesc(A)` | 矩阵颜色图 |
| `polarplot(theta, rho)` | 极坐标 |
| `pie` / `pie3` | 饼图 |
| `boxplot` | 箱线图 |

- `plot(y)` 的 x 自动为 `1:numel(y)`。
- 用法：`figure('Visible','off'); plot(x, y); saveas(gcf, 'out.svg')`。

## 3. 三维绘图

| 函数 | 说明 |
|---|---|
| `plot3(x, y, z)` | 三维折线 |
| `surf(Z)` / `surf3` | 曲面 |
| `mesh(Z)` / `meshc` | 网格 |
| `slice` / `quiver` / `scatter3` | 切片/矢量/三维散点 |
| `waterfall` / `ribbon` / `trisurf` | 瀑布/带状/三角面 |
| `bar3` / `hist3` / `stem3` | 三维柱/直方/茎 |

- 三维采用固定轴测投影（无相机/视角设置）。

## 4. 标注与版式

- `title('...')`、`xlabel`、`ylabel`、`zlabel`。
- `legend('a', 'b')`、`grid on/off`、`box on/off`。
- `axis([xmin xmax ymin ymax])`、`xlim`、`ylim`。
- `sgtitle('...')`：整个 figure 的标题。
- `colormap('...')`、`colorbar`。
- `subplot(m, n, k)` 选择子图槽位。

## 5. 导出

| 命令 | 输出 |
|---|---|
| `saveas(gcf, 'out.png')` | PNG（自研渲染） |
| `saveas(gcf, 'out.svg')` | SVG（含文字标签） |
| `saveas(gcf, 'out.pdf')` | PDF（矢量基本图形） |
| `print(gcf, 'out.eps', '-deps')` | EPS（首行 `%!PS-Adobe-3.0 EPSF-3.0`） |
| `exportgraphics(gcf, 'out.png')` | `saveas` 别名 |

- 设备开关：`-dpng` `-dsvg` `-dpdf` `-deps`（`-depsc` 同 eps）。
- 以 `-` 开头的选项串不会当作文件名。
- EPS 文本含 `%%BoundingBox: 0 0 640 480`、内容流、`showpage`、`%%EOF`。

示例：

```matlab
figure('Visible', 'off');
plot(1:9);
print(gcf, '/tmp/x.eps', '-deps');
saveas(gcf, '/tmp/x.svg');
exportgraphics(gcf, '/tmp/x.png');
```

## 6. 无头约定（1.x）

- 默认 headless：无交互窗口（ADR 0016）。
- `figure('Visible','off')` 被接受；`figure` 不阻塞。
- `drawnow` 为 no-op。
- 交互缩放/平移/数据游标不支持。
- 导出的文件用外部查看器查看。

## 7. 数据输入约定

- `plot(x, y)` 要求等长；`plot(y)` 自动 x。
- 复数值取实部（或按实现提示）。
- 矩阵逐列绘制（`plot(Y)` 每列一条）。
- `NaN`/`Inf` 点跳过（不产生线段）。
- `bar` 宽度按 x 间隔自动。
- `hist` 按分箱统计。

## 8. 图窗生命周期

- `figure` 递增 id；`gcf` 返回当前 id。
- `close` 关当前；`close all` 全关。
- `ishandle(id)`：是否为现存图窗；`isgraphics(id)` 只接受图形句柄。
- `clf` 清空当前坐标区数据。
- 脚本末尾导出后建议 `close all`。

## 9. 可运行示例

```matlab
x = 0:0.1:2*pi;
figure('Visible', 'off');
plot(x, sin(x));
title('sin'); xlabel('x'); ylabel('y'); grid on;
saveas(gcf, '/tmp/sin.svg');
```

```matlab
figure('Visible', 'off');
surf(magic(5));
saveas(gcf, '/tmp/surf.png');
```

```matlab
figure('Visible', 'off');
bar([3 1 4]);
saveas(gcf, '/tmp/bar.svg');
```

## 10. 常见错误

- `plot` 维度不匹配：`size(x)` 与 `size(y)` 需一致。
- 找不到图窗：先 `figure` 再 `plot`；`gcf` 会自动创建。
- EPS 首行不对：确认 `-deps` 或 `.eps` 后缀。
- 路径不存在：先 `mkdir` 或用绝对路径。
- `saveas` 未知扩展名：仅 `.png` `.svg` `.pdf` `.eps`。

## 11. 与 MATLAB 的差异

- 无交互式 GUI 窗口。
- SVG 含文字；PNG 不含文字。
- 三维固定轴测投影。
- `print` 设备仅 png/svg/pdf/eps。

## 12. 小练习

1. `figure('Visible','off'); plot(1:5); saveas(gcf, [tempname() '.svg']);`
2. `figure('Visible','off'); bar([3 1 4 1 5]); saveas(gcf, [tempname() '.png']);`
3. `figure('Visible','off'); surf(magic(4)); saveas(gcf, [tempname() '.pdf']);`
4. `figure('Visible','off'); plot(1:9); print(gcf, [tempname() '.eps'], '-deps');`
5. `figure('Visible','off'); scatter(1:5, [2 4 1 5 3]); saveas(gcf, [tempname() '.svg']);`
6. `figure('Visible','off'); subplot(1,2,1); plot(1:3); subplot(1,2,2); bar(1:3);`
7. `figure('Visible','off'); hist(rand(1,50)); saveas(gcf, [tempname() '.png']);`
8. `figure('Visible','off'); plot3(1:5,1:5,(1:5).^2); saveas(gcf, [tempname() '.svg']);`
9. `figure('Visible','off'); imagesc(magic(4)); saveas(gcf, [tempname() '.png']);`
10. `f = figure('Visible','off'); disp(ishandle(f)); close all; disp(ishandle(f));`

## 附录 A：函数分类表

| 类别 | 函数 |
|---|---|
| 图窗/轴 | `figure gcf gca clf close subplot hold grid box axis xlim ylim sgtitle drawnow` |
| 标注 | `title xlabel ylabel zlabel legend colorbar colormap` |
| 2D | `plot scatter bar barh hist histogram area stem stairs errorbar loglog semilogx semilogy` |
| 极坐标 | `polarplot compass feather pie pie3` |
| 等高线/图像 | `contour contourf contour3 imagesc` |
| 3D | `plot3 surf surf3 mesh meshc surfc waterfall ribbon trisurf slice quiver scatter3 bar3 hist3 stem3` |
| 统计图 | `boxplot histogram2` |
| 导出 | `saveas print exportgraphics` |

## 附录 B：导出设备矩阵

| 扩展/开关 | 格式 | 说明 |
|---|---|---|
| `.png` / `-dpng` | PNG | 位图，无文字 |
| `.svg` / `-dsvg` | SVG | 矢量 + 文字 |
| `.pdf` / `-dpdf` | PDF | 矢量单页 |
| `.eps` / `-deps` | EPS | PostScript 文本 |
| `-depsc` | EPS | 别名 |

## 附录 C：SVG/PNG 输出内容

- SVG：`<svg ...>`，含 `<rect>`、`<polyline>`、`<circle>`、`<text>`。
- PNG：640×480 RGB 位图（白底），坐标框、网格、折线。
- PDF：`%PDF-1.4`，单页，矢量内容流。
- EPS：纯文本，可 grep `showpage`。

## 附录 D：样式与颜色

- 线型样式：`'r--'`、`'b:'`、`'g-.'`。
- 颜色字母：`r g b k m c y`。
- 无样式时按固定调色板轮转。
- 线宽固定（PDF/EPS 内容流 2 w；SVG stroke-width）。
- 散点标记小方块；柱形用矩形填充。
- `grid on` 绘制等距网格线。
- `colormap`/`colorbar` 基本支持。

## 附录 E：坐标与刻度

- `xlim`/`ylim`/`axis` 显式设范围。
- 自动范围：数据最小/最大加边距。
- 刻度数：固定 4 等分（网格）。
- 对数坐标：`semilogx` 等变换 x/y。
- 等高线：`contour`/`contourf`/`contour3`。
- `hold on` 后继续叠加。

## 附录 F：子图布局

- `subplot(m, n, k)`：行优先编号。
- 每个坐标区独立维护 lines/points/bars/标题/标签/网格。
- `sgtitle` 属于整个 figure。
- `gca` 返回当前坐标区。
- `clf` 只清空当前坐标区数据。
- 导出整张 figure 包含所有子图。

## 附录 G：常见问题

- **导出空白？** 确认 `figure` 后已画图且用 `gcf`。
- **PNG 没文字？** PNG 渲染不含文字，用 SVG。
- **`plot` 只出一条线？** `plot(Y)` 逐列画；`plot(x, y)` 需等长。
- **颜色顺序固定？** 是（无 colororder）。
- **多张图怎么保存？** 每次 `figure` 新建，分别 `saveas`。
- **重跑脚本图会叠加？** 用 `close all` 或 `clf` 清。
- **支持 3D 相机？** 固定轴测投影。
- **支持 `.gif`/`.jpg`？** 仅 png/svg/pdf/eps。

## 附录 H：诊断技巧

- `gcf`/`gca` 打印图窗/坐标区。
- `ishandle(f)` 判断图窗是否还在。
- 导出文件为空：检查是否 `close all` 后又画图。
- `saveas` 报 `Adytum:Unsupported`：检查后缀。
- 多图内存增大：脚本结束进程即释放。

## 附录 I：MATLAB 迁移对照

| MATLAB | Adytum |
|---|---|
| `figure; plot(x, y); print('-dpng', 'out.png')` | ✓ |
| `subplot(2,2,1); plot(1:3)` | ✓ |
| `title/xlabel/ylabel/grid on` | ✓ |
| `saveas(gcf, 'out.svg')` | ✓ |
| `exportgraphics(gcf, 'out.png')` | ✓ |
| `plot(x, y, 'r--')` | 基本样式 ✓ |
| `legend('a','b')` | ✓ |
| `contour(Z)` / `surf(Z)` | ✓ |
| `figure('Visible','off')` | ✓ |
| `drawnow` / `close all` | ✓ |
| `print('-deps', 'out.eps')` | ✓ |
| 交互窗口/事件 | ✗（headless） |

## 附录 J：验证命令

```sh
./target/release/adytum oracle run --suite plot --json
./target/release/adytum oracle run --suite io --json
```

- `plot` 套件 20 例；`io` 套件 50 例（含 EPS 导出）。

## 附录 K：更多练习

1. 画 `y = x.^2` 并导出 SVG。
2. `subplot(1,3,k)` 画三条曲线导出 PNG。
3. `bar` 画柱状图再 `hold on` 叠折线。
4. `surf(magic(4))` 导出 PDF。
5. `hist(rand(1,100))` 导出 EPS。
6. `scatter` 加 `grid on`。
7. `semilogy` 画指数曲线。
8. `contour(magic(5))` 导出 SVG。
9. `pie([1 2 3])` 导出 PNG。
10. `stem([1 2 3])` 导出 SVG。

## 附录 L：导出实现说明

- `render_svg(fig)`：xml 文本；`<svg viewBox="0 0 640 480">`、背景 `<rect>`、
  坐标框、网格 `<line>`、曲线 `<polyline>`、散点 `<circle>`、文字 `<text>`。
- `render_pdf(fig)`：`%PDF-1.4`，对象 1–5（catalog/pages/page/contents/font），
  内容流为矢量指令（re/m/l/S/BT/Tj/ET）。
- `render_eps(fig)`：EPS 头 + 与 PDF 共用的内容流 + `showpage`。
- `render_png(fig)`：640×480 RGB 位图，flate2 压缩（自研 PNG 编码）。
- `svg`/`pdf`/`eps` 含文字框；`png` 位图不含文字。

## 附录 M：常用脚本片段

```matlab
% 多子图
figure('Visible','off');
subplot(2, 1, 1); plot(1:5, [1 4 9 16 25]);
subplot(2, 1, 2); bar(1:5);
saveas(gcf, '/tmp/multi.svg');

% 叠加曲线 + 图例
figure('Visible','off');
plot(1:10, 1:10); hold on; plot(1:10, 10:-1:1, 'r--');
legend('up', 'down');
saveas(gcf, '/tmp/overlay.svg');

% 网格 + 标题
figure('Visible','off');
x = 0:0.05:1; plot(x, x.^2);
grid on; title('x^2'); xlabel('x'); ylabel('y');
saveas(gcf, '/tmp/square.svg');
```
