function [X, map] = rgb2ind(RGB, n)
% RGB2IND  Convert RGB image to indexed image via uniform color quantization.
if nargin < 2 || isempty(n), n = 256; end
[m, w, ch] = size(RGB);
if ch ~= 3
    error('Adytum:InvalidArgument', 'rgb2ind: expected MxNx3 RGB image');
end
q = max(1, floor(n^(1/3)));
X = zeros(m, w);
for i = 1:m
    for j = 1:w
        r = min(q, floor(double(RGB(i, j, 1)) * q) + 1);
        g = min(q, floor(double(RGB(i, j, 2)) * q) + 1);
        b = min(q, floor(double(RGB(i, j, 3)) * q) + 1);
        X(i, j) = (r - 1) + (g - 1) * q + (b - 1) * q * q + 1;
    end
end
map = zeros(q^3, 3);
if q == 1
    lv = 0.5;
else
    lv = (0:q-1) / (q - 1);
end
k = 1;
for b = 1:q
    for g = 1:q
        for r = 1:q
            map(k, :) = [lv(r), lv(g), lv(b)];
            k = k + 1;
        end
    end
end
end
