function h = zplane(z, p)
% ZPLANE  Plot poles and zeros in the complex plane.
if nargin < 2
    % single complex vector: split into zeros/poles not possible; treat as zeros
    p = [];
end
theta = linspace(0, 2*pi, 200);
h = plot(cos(theta), sin(theta), 'k');
hold on;
if ~isempty(z)
    plot(real(z), imag(z), 'o');
end
if ~isempty(p)
    plot(real(p), imag(p), 'x');
end
hold off;
end
