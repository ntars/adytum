# 03 绘图与导出

本章覆盖图形对象模型、二维/三维绘图函数、标注、子图、导出（PNG/SVG/PDF/EPS）、
无头（headless）约定与常见问题。1.x 无交互窗口（ADR 0016）。

## 1. 图形对象模型

- `figure` / `gcf`：创建或切换当前图窗（内存对象，无真实窗口）。
- `figure('Visible','off')`：接受（headless 环境常用）。
- `axes`：`subplot(m, n, k)` 选择子图；`gca` 取得当前坐标区。
- `clf`：清空当前图；`close` / `close all`：关闭图窗。
- `hold on/off`：保持/清空当前坐标区（`hold on` 叠加曲线）。
- `drawnow`：空操作（headless 无需刷新）。
- 图形状态在进程内保存；批次脚本结束后可用 `saveas` 导出。

## 2. 二维绘图

| 函数 | 说明 |
|---|---|
| `plot(y)` / `plot(x, y)` | 折线（y 对标量序列时 x=1:n） |
| `plot(x, y, 'r--')` | 线型/颜色样式字符（基本） |
| `scatter(x, y)` | 散点 |
| `bar(x, h)` / `barh` | 柱状图 |
| `hist(v)` / `histogram(v)` | 直方图 |
| `area(x, y)` | 面积图 |
| `stem(x, y)` | 茎图 |
| `stairs(x, y)` | 阶梯图 |
| `errorbar(x, y, e)` | 误差棒 |
| `loglog` / `semilogx` / `semilogy` | 对数坐标 |
| `contour` / `contourf` / `contour3` | 等高线（3D） |
| `imagesc(A)` | 矩阵颜色图 |
| `polarplot(theta, rho)` | 极坐标 |
| `compass` / `feather` | 极坐标向量图 |
| `pie` / `pie3` | 饼图 |
| `boxplot` | 箱线图 |

- `plot(y)` 会绘制 `1:numel(y)` 为 x。
- 基本用法：`figure('Visible','off'); plot(x, y); saveas(gcf, 'out.svg')`。

## 3. 三维绘图

| 函数 | 说明 |
|---|---|
| `plot3(x, y, z)` | 三维折线（轴测投影） |
| `surf(Z)` / `surf3` | 曲面 |
| `mesh(Z)` / `meshc` | 网格 |
| `slice` / `quiver` / `scatter3` | 切片/矢量/三维散点 |
| `waterfall` / `ribbon` / `trisurf` | 瀑布/带状/三角面 |
| `bar3` / `hist3` / `stem3` | 三维柱/直方/茎 |
| `surfc` / `mesh` | 带等高线曲面 |

- 三维视图采用固定轴测投影（无相机/视角设置）。

## 4. 标注与版式

- `title('...')`、`xlabel`、`ylabel`、`zlabel`。
- `legend('a', 'b', ...)`、`grid on/off`、`box on/off`。
- `axis([xmin xmax ymin ymax])`、`xlim`、`ylim`。
- `sgtitle('...')`：整个 figure 的标题。
- `colormap('...')`（基本调色板）、`colorbar`。
- `subplot(m, n, k)` 选择子图槽位；`sgtitle` 与子图标题可共存。

## 5. 导出

| 命令 | 输出 |
|---|---|
| `saveas(gcf, 'out.png')` | PNG（自研渲染，无外部图形库） |
| `saveas(gcf, 'out.svg')` | SVG（含文字标签） |
| `saveas(gcf, 'out.pdf')` | PDF（矢量基本图形） |
| `print(gcf, 'out.eps', '-deps')` | EPS（首行 `%!PS-Adobe-3.0 EPSF-3.0`） |
| `exportgraphics(gcf, 'out.png')` | `saveas` 别名（png/svg/pdf/eps） |

- 设备开关：`-dpng` `-dsvg` `-dpdf` `-deps`（`-depsc` 等同 eps）。
- `print` 的选项串（以 `-` 开头）不会当作文件名。
- 导出函数：`print`、`saveas`、`exportgraphics` 都取当前图（`gcf`）。
- `-deps` 的最小 EPS 文本包含：`%%BoundingBox: 0 0 640 480`、内容流、
  `showpage`、`%%EOF`。

示例：

```matlab
figure('Visible', 'off');
plot(1:9);
print(gcf, '/tmp/x.eps', '-deps');     % 首行 %!PS-Adobe-3.0 EPSF-3.0
saveas(gcf, '/tmp/x.svg');              % SVG 文本
exportgraphics(gcf, '/tmp/x.png');      % PNG 位图
```

## 6. 无头约定（1.x）

- 默认 headless：没有交互式窗口（无 `gui` feature / `adytum-gui` crate，ADR 0016）。
- `figure('Visible','off')` 被接受；`figure` 不阻塞。
- `drawnow` 为 no-op。
- 交互缩放/平移/数据游标不支持；M3 判据以 headless 导出为准。
- 图像查看请导出文件后用外部查看器打开。

## 7. 数据输入约定

- `plot(x, y)` 要求 x、y 等长；`plot(y)` 的 x 自动为 `1:numel(y)`。
- 复数值：`plot` 取实部（或按实现提示）。
- 矩阵可逐列绘制（`plot(Y)` 每列为一条曲线）。
- `NaN`/`Inf` 点会被跳过（不产生线段）。
- `bar` 的宽度根据 x 的间隔自动计算。
- `scatter` 用不同标记；`hist` 直方图按分箱统计。

## 8. 图窗生命周期与清理

- `figure` 递增句柄 id；`gcf` 返回当前 id。
- `close`：关闭当前；`close all`：清空所有图窗。
- `ishandle(id)`：该数字是否为现存图窗；`isgraphics(id)` 只接受图形句柄。
- `clf` 清空当前坐标区的数据（保留 figure）。
- 建议脚本末尾导出后 `close all`，避免状态残留。

## 9. 命令行绘制示例（可运行）

```matlab
x = 0:0.1:2*pi;
figure('Visible', 'off');
plot(x, sin(x));
title('sin');
xlabel('x'); ylabel('y');
grid on;
saveas(gcf, '/tmp/sin.svg');
```

```matlab
Z = magic(5);
figure('Visible', 'off');
surf(Z);
saveas(gcf, '/tmp/surf.png');
```

```matlab
figure('Visible', 'off');
bar([3 1 4]);
saveas(gcf, '/tmp/bar.svg');
```

## 10. 常见错误与排错

- `plot` 维度不匹配：`size(x)` 与 `size(y)` 需一致。
- 找不到图窗：先 `figure` 再 `plot`；`gcf` 会自动创建一个。
- EPS 首行不对：确认使用 `-deps` 或文件名以 `.eps` 结尾。
- 导出路径不存在：先 `mkdir` 或用绝对路径。
- `saveas` 未知扩展名：仅 `.png` `.svg` `.pdf` `.eps` 支持。

## 11. 与 MATLAB 的差异

- 无交互式 GUI 窗口（见 §6）。
- 文字标签在 SVG 中为文本；PNG 里文字不渲染。
- 三维为固定轴测投影，无相机控制。
- 颜色/线型的完整样式语法可能是子集；常见为主。
- `print` 的输出设备仅 png/svg/pdf/eps。

## 12. 小练习

1. `figure('Visible','off'); plot(1:5); saveas(gcf, [tempname() '.svg']);`
2. `figure('Visible','off'); bar([3 1 4 1 5]); saveas(gcf, [tempname() '.png']);`
3. `figure('Visible','off'); surf(magic(4)); saveas(gcf, [tempname() '.pdf']);`
4. `figure('Visible','off'); plot(1:9); print(gcf, [tempname() '.eps'], '-deps');`
5. `figure('Visible','off'); scatter(1:5, [2 4 1 5 3]); saveas(gcf, [tempname() '.svg']);`
6. `figure('Visible','off'); subplot(1, 2, 1); plot(1:3); subplot(1, 2, 2); bar(1:3); saveas(gcf, [tempname() '.svg']);`
7. `figure('Visible','off'); hist(rand(1, 50)); saveas(gcf, [tempname() '.png']);`
8. `figure('Visible','off'); plot3(1:5, 1:5, (1:5).^2); saveas(gcf, [tempname() '.svg']);`
9. `figure('Visible','off'); imagesc(magic(4)); saveas(gcf, [tempname() '.png']);`
10. `f = figure('Visible','off'); disp(ishandle(f)); close all; disp(ishandle(f));`

## 附录 A：绘图函数分类表

| 类别 | 函数 |
|---|---|
| 图窗/坐标轴 | `figure gcf gca clf close subplot hold grid box axis xlim ylim sgtitle drawnow` |
| 标注 | `title xlabel ylabel zlabel legend colorbar colormap` |
| 2D 曲线 | `plot scatter bar barh hist histogram area stem stairs errorbar loglog semilogx semilogy` |
| 极坐标 | `polarplot compass feather pie pie3` |
| 等高线/图像 | `contour contourf contour3 imagesc` |
| 3D | `plot3 surf surf3 mesh meshc surfc waterfall ribbon trisurf slice quiver scatter3 bar3 hist3 stem3` |
| 统计图 | `boxplot histc histogram2` |
| 导出 | `saveas print exportgraphics` |

## 附录 B：导出设备矩阵

| 扩展名/开关 | 格式 | 说明 |
|---|---|---|
| `.png` / `-dpng` | PNG | 位图（flate2 压缩），文字不含 |
| `.svg` / `-dsvg` | SVG | 矢量 + 文字标签 |
| `.pdf` / `-dpdf` | PDF | 矢量基本图形（单页） |
| `.eps` / `-deps` | EPS | PostScript 文本，首行 `%!PS-Adobe-3.0 EPSF-3.0` |
| `-depsc` / `-eps2` | EPS | 同上（别名） |

## 附录 C：SVG/PNG 输出内容说明

- SVG：`<svg ...>` 开头，包含 `<rect>`（背景/坐标框）、`<polyline>`（曲线）、
  `<circle>`（散点）、`<text>`（标签/标题/图例）。
- PNG：固定 640×480，RGB（白底），含坐标框、网格、曲线折线。
- PDF：`%PDF-1.4` 头，1 页，内容流为矢量操作。
- EPS：纯文本，可被 `grep -c showpage` 等检查。

## 附录 D：常见用例脚本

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

## 附录 E：常见问题

- **导出后图片是空白？** 确认 `figure` 后已画图，且用的是 `gcf`。
- **为什么中文/特殊字符在 PNG 里没有？** PNG 渲染不含文字，改用 SVG。
- **`plot` 只出了一条线？** `plot(Y)` 按列画；`plot(x, y)` 需等长向量。
- **颜色顺序固定？** 是的，固定调色板（无 `colororder`）。
- **保存多张图？** 每次 `figure` 新建（id 递增），导出时分别 `saveas`。
- **重新运行脚本，图形会叠加？** `close all` 或 `clf` 清理后再画。
- **支持 3D 相机/视角设置？** 1.x 为固定轴测投影。
- **导出 `.gif`/`.jpg`？** 不支持；仅 png/svg/pdf/eps。

## 附录 F：样式与颜色

- 线型样式串可组合：`'r--'`（红虚线）、`'b:'`（蓝点线）、`'g-.'`（绿点划线）。
- 颜色字母：`r` 红、`g` 绿、`b` 蓝、`k` 黑、`m` 品红、`c` 青、`y` 黄。
- 无样式时按固定调色板轮转（`PALETTE`）。
- 线宽：当前实现使用固定线宽（2 w 于 PDF/EPS 内容流；SVG stroke-width）。
- 散点标记：小方块（scatter/points）；柱形用矩形填充。
- 网格：`grid on` 后在坐标框内绘制等距网格线。
- 颜色映射：`colormap('parula')` 等（基本调色板）；`colorbar` 显示图例条。

## 附录 G：坐标与刻度

- `xlim([lo hi])` / `ylim([lo hi])` 显式设定范围；`axis([xmin xmax ymin ymax])`。
- 自动范围：根据数据最小/最大值并留边距（`bounds(axes)` 计算）。
- 坐标轴刻度数：固定 4 等分（网格 k=1..4）。
- 对数坐标：`semilogx`/`semilogy`/`loglog` 变换 x/y 轴映射。
- 等高线：`contour`/`contourf`/`contour3` 按 z 的层次绘制。
- 多点同图：`hold on` 后继续 `plot`，`hold off` 恢复默认。

## 附录 H：子图布局细节

- `subplot(m, n, k)`：按行优先编号的格子。
- 第 k 个坐标区独立维护自己的 `lines`/`points`/`bars`/标题/标签/网格状态。
- `sgtitle` 属于整个 figure（不是某个 subplot）。
- `gca` 返回当前坐标区的结构（Type/Title/XLim 等字段）。
- `clf` 清空当前坐标区的数据；不会删除 figure 本身。
- 导出整张 figure 时包含所有子图。

## 附录 I：导出实现说明

- `render_svg(fig)`：xml 文本；含 `<svg viewBox="0 0 640 480">`、背景 `<rect>`、
  坐标框、网格线 `<line>`、曲线 `<polyline>`、散点 `<circle>`、文字 `<text>`。
- `render_pdf(fig)`：`%PDF-1.4`，对象 1..5（catalog/pages/page/contents/font）；
  内容流为 PostScript 风格矢量指令（re/m/l/S/BT/Tj/ET）。
- `render_eps(fig)`：EPS 头 + `pdf_content` 内容流（同一套矢量指令）+ `showpage`。
- `render_png(fig)`：640×480 RGB 位图；`flate2` 压缩（自研 PNG 编码）。
- `svg`/`pdf`/`eps` 含文字框；`png` 位图不含文字。

## 附录 J：从 MATLAB 常见绘图脚本迁移

| MATLAB 写法 | Adytum 支持 |
|---|---|
| `figure; plot(x, y); print('-dpng', 'out.png');` | ✓（`print`/`saveas`） |
| `subplot(2,2,1); plot(1:3);` | ✓ |
| `title('t'); xlabel('x'); ylabel('y'); grid on;` | ✓ |
| `saveas(gcf, 'out.svg')` | ✓ |
| `exportgraphics(gcf, 'out.png')` | ✓ |
| `plot(x, y, 'r--')` | 基本样式 ✓ |
| `legend('a','b')` | ✓ |
| `contour(Z)` / `surf(Z)` | ✓ |
| `figure('Visible','off')` | ✓（headless） |
| `drawnow` | ✓（no-op） |
| `close all` | ✓ |
| `colormap('hot')` | 基本 ✓ |
| `colorbar` | ✓ |
| `annotation`/`rectangle` | 视实现（可能未支持） |
| 交互窗口/鼠标事件 | ✗（1.x headless） |
| `print('-dpdf', 'out.pdf')` | ✓ |
| `print('-deps', 'out.eps')` | ✓ |

## 附录 K：更多小练习

1. 画 `y = x.^2` 并加标题/轴标签后导出 SVG。
2. 用 `subplot(1,3,k)` 画三条不同曲线并导出 PNG。
3. 用 `bar` 画柱状图，`hold on` 再用 `plot` 叠加折线。
4. 用 `surf(magic(4))` 导出 PDF。
5. 用 `hist(rand(1,100))` 导出 EPS（`print -deps`）。
6. 用 `scatter` 画散点并 `grid on`。
7. 用 `semilogy` 画指数曲线。
8. 用 `contour(magic(5))` 导出 SVG。
9. 用 `pie([1 2 3])` 导出 PNG。
10. 用 `stem([1 2 3])` 导出 SVG。

## 附录 L：诊断技巧

- `gcf`/`gca` 打印图窗/坐标区句柄（数字/结构）帮助确认当前状态。
- `ishandle(f)` 可判断图窗是否还存在。
- 导出文件为空：检查 `close all` 之后是否又画了图。
- 若 `saveas` 报 `Adytum:Unsupported`：文件名后缀是否为 png/svg/pdf/eps。
- 图形数量多时内存增长：每个 figure 是独立内存对象，脚本结束进程即释放。
