function w = hamming(n)
% Hamming window of length n.
k = (0:n-1)';
w = 0.54 - 0.46 * cos(2*pi*k/(n-1));
end
