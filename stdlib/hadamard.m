function H = hadamard(n)
% HADAMARD  Hadamard matrix (Sylvester construction, n a power of 2).
if 2^nextpow2(n) ~= n
    error('Adytum:InvalidArgument', 'hadamard: n must be a power of 2');
end
if n == 1
    H = 1;
    return;
end
h = hadamard(n / 2);
H = [h, h; h, -h];
end
