function y = wrapTo180(x)
% WRAPTO180  Wrap angles to [-180, 180) degrees.
y = mod(x + 180, 360) - 180;
end
