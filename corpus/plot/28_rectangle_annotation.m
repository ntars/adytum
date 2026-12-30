clf;
plot([0 1], [0 1]);
rectangle('Position', [0.2 0.2 0.3 0.3], 'FaceColor', [0.8 0.2 0.2]);
annotation('textbox', [0.6 0.8 0.3 0.1], 'String', 'note');
saveas('/tmp/adytum_plot_28_rectangle_annotation.svg');
result = true;
