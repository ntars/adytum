function map = gray(m)
% GRAY  Linear grayscale colormap from black to white.
if nargin < 1 || isempty(m)
    m = 64;
end
if m < 1 || m ~= fix(m)
    error('Adytum:InvalidArgument', 'gray: m must be a positive integer');
end
if m == 1
    t = 0;
else
    t = (0:m - 1)' / (m - 1);
end
map = [t t t];
end
