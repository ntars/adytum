function y = wrapToPi(x)
% WRAPTOPI  Wrap angles to (-pi, pi].
y = mod(x + pi, 2*pi) - pi;
y(y == -pi) = pi;
end
