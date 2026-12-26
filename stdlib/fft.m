function y = fft(x)
% FFT  Discrete Fourier transform.
%   Uses an iterative Cooley-Tukey radix-2 algorithm (O(n log n)) when the
%   length is a power of two; otherwise falls back to the O(n^2) DFT.

n = numel(x);
if n == 0
    y = [];
    return;
elseif n == 1
    y = x;
    return;
end

if 2^nextpow2(n) ~= n
    % Naive DFT for non-power-of-two lengths.
    y = complex(zeros(size(x)));
    for k = 0:n-1
        acc = 0;
        for j = 0:n-1
            acc = acc + x(j+1) * exp(-2i*pi*k*j/n);
        end
        y(k+1) = acc;
    end
    return;
end

% Bit-reversal permutation (0-bit index j, 1-based storage y).
y = x(:).';
j = 0;
for i = 2:n
    bit = floor(n / 2);
    while j >= bit
        j = j - bit;
        bit = floor(bit / 2);
    end
    j = j + bit;
    if (i - 1) < j
        tmp = y(i);
        y(i) = y(j + 1);
        y(j + 1) = tmp;
    end
end

% Iterative radix-2 butterfly stages.
len = 2;
while len <= n
    ang = -2 * pi / len;
    wlen = complex(cos(ang), sin(ang));
    for i = 1:len:n
        w = 1;
        for j = 0:(len/2 - 1)
            u = y(i + j);
            v = y(i + j + len/2) * w;
            y(i + j) = u + v;
            y(i + j + len/2) = u - v;
            w = w * wlen;
        end
    end
    len = len * 2;
end
end
