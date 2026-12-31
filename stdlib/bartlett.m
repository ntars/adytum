function w = bartlett(n)
% BARTLETT  Bartlett (triangular) window.
if n == 1
    w = 1;
    return;
end
k = (0:n-1)' / (n - 1);
w = 1 - abs(2*k - 1);
end
