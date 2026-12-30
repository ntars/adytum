clf;
fplot(@(x) sin(x), [0 2*pi], 'b-');
text(3, 0.8, 'sin(x)');
saveas('/tmp/adytum_plot_23_fplot_text.svg');
result = true;
