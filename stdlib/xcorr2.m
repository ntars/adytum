function C = xcorr2(A, B)
% XCORR2  Two-dimensional cross-correlation.
if nargin < 2, B = A; end
C = conv2(A, rot90(conj(B), 2));
end
