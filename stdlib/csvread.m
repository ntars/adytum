function M = csvread(filename, r0, c0)
% CSVREAD  Read numeric CSV matrix (optional 0-based row/column offsets).
if nargin < 2, r0 = 0; end
if nargin < 3, c0 = 0; end
M = readmatrix(filename);
if r0 > 0 || c0 > 0
    M = M(r0+1:end, c0+1:end);
end
end
