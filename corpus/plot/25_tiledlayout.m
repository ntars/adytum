clf;
tiledlayout(2, 2);
for k = 1:4
  nexttile;
  plot([1 2 3], [k k + 1 k]);
end
saveas('/tmp/adytum_plot_25_tiledlayout.svg');
result = true;
