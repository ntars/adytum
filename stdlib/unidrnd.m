function r = unidrnd(n, varargin)
% UNIDRND  Discrete uniform random integers on 1..n.
if nargin > 1
    sz = [varargin{:}];
    r = floor(rand(sz) * n) + 1;
else
    r = floor(rand * n) + 1;
end
end
