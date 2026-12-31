function tf = isbetween(x, lo, hi, inclusive)
% ISBETWEEN  Element-wise membership in [lo, hi] (or open interval).
if nargin < 4
    inclusive = 'closed';
end
inc = lower(inclusive);
if strcmp(inc, 'open')
    tf = (x > lo) & (x < hi);
elseif strcmp(inc, 'openleft')
    tf = (x > lo) & (x <= hi);
elseif strcmp(inc, 'openright')
    tf = (x >= lo) & (x < hi);
else
    tf = (x >= lo) & (x <= hi);
end
end
