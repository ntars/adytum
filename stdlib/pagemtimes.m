function C = pagemtimes(A, B)
% PAGEMTIMES  Page-wise matrix product for 3-D arrays (2-D = one page).
sa = size(A);
sb = size(B);
if numel(sa) < 3
    pa = 1;
else
    pa = sa(3);
end
if numel(sb) < 3
    pb = 1;
else
    pb = sb(3);
end
p = max(pa, pb);
C1 = A(:, :, 1) * B(:, :, 1);
[m, q] = size(C1);
C = zeros(m, q, p);
for idx = 1:p
    ia = min(idx, pa);
    ib = min(idx, pb);
    C(:, :, idx) = A(:, :, ia) * B(:, :, ib);
end
end
