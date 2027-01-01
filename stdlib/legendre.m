function p = legendre(n, x, normtype)
% LEGENDRE  Associated Legendre functions P_n^m(x), m = 0..n.
%   P = legendre(n, x)          unnormalized
%   P = legendre(n, x, 'sch')   Schmidt semi-normalized
%   P = legendre(n, x, 'norm')  fully normalized
if nargin < 3 || isempty(normtype), normtype = 'unnorm'; end
if ~isscalar(n) || n < 0 || n ~= floor(n)
    error('Adytum:InvalidArgument', 'legendre: degree must be a non-negative integer');
end
if ~isnumeric(x) || ~isreal(x)
    error('Adytum:InvalidArgument', 'legendre: X must be real');
end
xs = x(:).';
N = numel(xs);
M = zeros(n + 1, N);
for j = 1:N
    xx = double(xs(j));
    if xx < -1 || xx > 1
        error('Adytum:InvalidArgument', 'legendre: X must be in [-1, 1]');
    end
    s = sqrt(1 - xx * xx);
    for m = 0:n
        if m == 0
            pmm = 1;
        else
            pmm = -pmm * (2 * m - 1) * s;
        end
        prev2 = 0;
        prev1 = pmm;
        if n >= m + 1
            for l = m + 1:n
                cur = ((2 * l - 1) * xx * prev1 - (l + m - 1) * prev2) / (l - m);
                prev2 = prev1;
                prev1 = cur;
            end
        end
        val = prev1;
        if strcmpi(char(normtype), 'sch')
            val = val * sqrt((2 - (m == 0)) * fact(n - m) / fact(n + m));
        elseif strcmpi(char(normtype), 'norm')
            val = val * sqrt((2 * n + 1) / 2 * fact(n - m) / fact(n + m));
        end
        M(m + 1, j) = val;
    end
end
if isscalar(x)
    p = M.';
else
    p = M;
end
end

function f = fact(k)
f = 1;
for i = 2:k
    f = f * i;
end
end
