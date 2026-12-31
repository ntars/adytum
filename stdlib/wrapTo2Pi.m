function y = wrapTo2Pi(x)
% WRAPTO2PI  Wrap angles to [0, 2*pi).
y = mod(x, 2*pi);
end
