function r = chi2rnd(nu, varargin)
% CHI2RND  Chi-square random numbers via Marsaglia-Tsang gamma sampling.
if nargin > 2
    sz = [varargin{:}];
    r = zeros(sz);
    for k = 1:numel(r)
        r(k) = 2 * gamma_sample(nu / 2);
    end
else
    r = 2 * gamma_sample(nu / 2);
end
end

function x = gamma_sample(a)
if a < 1
    u = rand;
    x = gamma_sample(a + 1) * u^(1 / a);
    return;
end
d = a - 1/3;
c = 1 / sqrt(9 * d);
for iter = 1:1000
    z = randn;
    v = 1 + c * z;
    if v <= 0
        continue;
    end
    v = v^3;
    u = rand;
    if u < 1 - 0.0331 * z^4 || log(u) < 0.5 * z^2 + d * (1 - v + log(v))
        x = d * v;
        return;
    end
end
x = a;
end
