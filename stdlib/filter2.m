function B = filter2(h, A, shape)
% FILTER2  2-D correlation of A with kernel h (conv2 of A and rot180(h)).
%   B = filter2(h, A) uses the 'same' shape (size of A).
%   B = filter2(h, A, shape) supports 'full', 'same' and 'valid'.
if nargin < 3 || isempty(shape)
    shape = 'same';
end
if ~ischar(shape) && ~isstring(shape)
    error('Adytum:InvalidArgument', 'filter2: shape must be ''full'', ''same'' or ''valid''');
end
key = lower(char(shape));
if ~strcmp(key, 'full') && ~strcmp(key, 'same') && ~strcmp(key, 'valid')
    error('Adytum:InvalidArgument', 'filter2: shape must be ''full'', ''same'' or ''valid''');
end
[fh, fw] = size(h);
ht = h(fh:-1:1, fw:-1:1);
B = conv2(A, ht, key);
end
