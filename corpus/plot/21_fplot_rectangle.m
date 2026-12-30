clf;
fplot(@(x) sin(x), [0 2*pi], 'b-');
hold on;
rectangle('Position', [1 0.2 2 0.5], 'FaceColor', [0.8 0.3 0.2], 'EdgeColor', 'k');
text(3, 0.8, 'sin');
annotation('textbox', [0.6 0.8 0.25 0.1], 'String', 'note');
saveas('/tmp/adytum_plot_21_fplot_rectangle.svg');
result = 1;
