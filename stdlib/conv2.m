function C = conv2(A, B, shape)
% CONV2  2-D convolution (full, same, or valid).
if nargin < 3 || isempty(shape)
    shape = 'full';
end
[ma, na] = size(A);
[mb, nb] = size(B);
C = zeros(ma + mb - 1, na + nb - 1);
for i = 1:ma
    for j = 1:na
        for k = 1:mb
            for l = 1:nb
                C(i + k - 1, j + l - 1) = C(i + k - 1, j + l - 1) + A(i, j) * B(k, l);
            end
        end
    end
end
key = lower(char(shape));
if strcmp(key, 'full')
    return;
elseif strcmp(key, 'same')
    r0 = floor(mb / 2);
    c0 = floor(nb / 2);
    C = C(r0 + 1:r0 + ma, c0 + 1:c0 + na);
elseif strcmp(key, 'valid')
    if ma < mb || na < nb
        C = [];
    else
        C = C(mb:ma, nb:na);
    end
else
    error('Adytum:InvalidArgument', 'conv2: unknown shape');
end
end
