# 03 绘图

- 图形状态：`figure/gcf/clf`、`subplot(m,n,k)`、`hold`、`grid`、`gca`、`sgtitle`。
- 2D：`plot/scatter/bar/barh/hist/area/stem/stairs/errorbar/loglog/semilogx/semilogy/contour/contourf/imagesc`。
- 3D：`plot3/surf/mesh`（轴测投影）。
- 标注：`title/xlabel/ylabel/legend/axis/xlim/ylim/colormap/colorbar/box/zlabel/yyaxis`。
- 导出：`saveas('x.svg'|'x.png'|'x.pdf'|'x.eps')`、`print(gcf,'x.eps','-deps')`、`exportgraphics(gcf,'x.png')`（自研渲染，无外部图形库）；1.x 为纯无头（无交互窗口，ADR 0016）。
- 冻结黄金图：`corpus/plot/`（20 例）+ `oracle run --suite plot`。
