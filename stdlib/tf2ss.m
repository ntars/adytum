function [A, B, C, D] = tf2ss(num, den)
% TF2SS  Convert transfer function to controller canonical state space.
num = num(:).';
den = den(:).';
n = numel(den) - 1;
if numel(num) < n + 1
    num = [zeros(1, n + 1 - numel(num)), num];
end
a = den / den(1);
b = num / den(1);
if n == 0
    A = zeros(0, 0); B = zeros(0, 1); C = zeros(1, 0); D = b(1);
    return;
end
A = zeros(n, n);
A(1, :) = -a(2:end);
for i = 2:n
    A(i, i - 1) = 1;
end
B = [1; zeros(n - 1, 1)];
C = b(2:end) - b(1) * a(2:end);
D = b(1);
end
