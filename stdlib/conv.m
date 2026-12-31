function y = conv(a, b, shape)
% CONV  1-D convolution (full, same, or valid).
if nargin < 3 || isempty(shape)
    shape = 'full';
end
na = numel(a); nb = numel(b);
y = zeros(1, na + nb - 1);
for i = 1:na
  for j = 1:nb
    y(i+j-1) = y(i+j-1) + a(i)*b(j);
  end
end
key = lower(char(shape));
if strcmp(key, 'full')
    return;
elseif strcmp(key, 'same')
    start = floor(nb / 2);
    if na <= numel(y)
        y = y(start+1:start+na);
    end
elseif strcmp(key, 'valid')
    len = na - nb + 1;
    if len <= 0
        y = [];
    else
        y = y(nb:na);
    end
else
    error('Adytum:InvalidArgument', 'conv: unknown shape');
end
end
