function [b, g] = sgolay(order, framelen, weights)
% SGOLAY  Savitzky-Golay smoothing filter design matrix.
% b = sgolay(order,framelen) returns a framelen-by-framelen matrix whose
% row k contains the FIR weights that estimate the fitted degree-order
% polynomial at sample k of the frame. The middle row is the standard
% smoothing kernel. [b,g] = sgolay(...) also returns the framelen-by-
% (order+1) matrix g = V*inv(V'*W*V), where V is the Vandermonde matrix of
% the frame positions and W = diag(weights). Optional weights are a length
% framelen vector (default ones).
if nargin < 2
  error('Adytum:InvalidArgument', 'sgolay: requires order and framelen');
end
if numel(order) ~= 1 || order < 0 || order ~= floor(order)
  error('Adytum:InvalidArgument', 'sgolay: order must be a nonnegative integer');
end
if numel(framelen) ~= 1 || framelen < 1 || framelen ~= floor(framelen)
  error('Adytum:InvalidArgument', 'sgolay: framelen must be a positive integer');
end
if order >= framelen
  error('Adytum:InvalidArgument', 'sgolay: order must be less than framelen');
end
if nargin < 3 || isempty(weights)
  w = ones(framelen, 1);
else
  w = weights(:);
  if numel(w) ~= framelen
    error('Adytum:InvalidArgument', 'sgolay: weights must have length framelen');
  end
end
t = (0:framelen-1)' - (framelen - 1) / 2;
V = zeros(framelen, order + 1);
for j = 1:(order + 1)
  V(:, j) = t.^(j - 1);
end
W = diag(w);
A = V' * W * V;
B = V' * W;
G = A \ B;
b = V * G;
if nargout > 1
  g = V * (A \ eye(order + 1));
end
end
