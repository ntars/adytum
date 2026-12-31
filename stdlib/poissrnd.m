function k = poissrnd(lambda, varargin)
% POISSRND  Poisson random numbers (Knuth).
if nargin >= 3
    k = zeros(varargin{:});
    for i = 1:numel(k)
        k(i) = poiss_one(lambda);
    end
elseif nargin == 2
    k = zeros(varargin{1});
    for i = 1:numel(k)
        k(i) = poiss_one(lambda);
    end
else
    if numel(lambda) == 1
        k = poiss_one(lambda);
    else
        k = zeros(size(lambda));
        for i = 1:numel(k)
            k(i) = poiss_one(lambda(i));
        end
    end
end
end

function k = poiss_one(lambda)
L = exp(-lambda);
k = 0;
p = 1;
while true
    k = k + 1;
    p = p * rand;
    if p <= L
        break;
    end
end
k = k - 1;
end
