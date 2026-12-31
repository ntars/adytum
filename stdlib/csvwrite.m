function csvwrite(filename, M, r0, c0)
% CSVWRITE  Write numeric matrix to CSV (optional 0-based offsets).
if nargin < 3, r0 = 0; end
if nargin < 4, c0 = 0; end
if r0 > 0 || c0 > 0
    P = zeros(r0 + size(M, 1), c0 + size(M, 2));
    P(r0+1:end, c0+1:end) = M;
    M = P;
end
writematrix(M, filename);
end
