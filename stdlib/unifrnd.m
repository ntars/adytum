function r = unifrnd(a, b, varargin)
% UNIFRND  Uniform random numbers on [a, b].
if nargin > 2
    sz = [varargin{:}];
    r = a + (b - a) * rand(sz);
elseif nargin == 2 && (numel(a) > 1 || numel(b) > 1)
    r = a + (b - a) * rand(size(a));
else
    r = a + (b - a) * rand;
end
end
