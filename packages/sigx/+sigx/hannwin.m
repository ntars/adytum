function w = hannwin(n)
% HANNWIN  Hann window of length n.
k = (0:n - 1)';
w = 0.5 * (1 - cos(2 * pi * k / (n - 1)));
end
