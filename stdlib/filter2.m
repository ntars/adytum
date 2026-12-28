function B = filter2(h, A)
% FILTER2  2-D correlation of A with kernel h (conv2 of A and rot180(h)).
[fh, fw] = size(h);
ht = h(fh:-1:1, fw:-1:1);
C = conv2(A, ht);
[ma, na] = size(A);
r0 = floor(fh / 2);
c0 = floor(fw / 2);
B = C(r0 + 1:r0 + ma, c0 + 1:c0 + na);
end
