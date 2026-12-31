function y = wrapTo360(x)
% WRAPTO360  Wrap angles to [0, 360) degrees.
y = mod(x, 360);
end
