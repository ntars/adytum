function Y = ifftn(A)
% IFFTN  N-dimensional inverse discrete Fourier transform (up to 3-D).
d = ndims(A);
if d <= 2
    if isvector(A)
        Y = ifft(A);
    else
        Y = ifft2(A);
    end
    return;
end
if d > 3
    error('Adytum:Unsupported', 'ifftn: arrays with more than 3 dimensions are not supported');
end
sz = size(A);
T1 = complex(zeros(sz));
for c = 1:sz(2)
    for p = 1:sz(3)
        T1(:, c, p) = ifft(A(:, c, p));
    end
end
T2 = complex(zeros(sz));
for r = 1:sz(1)
    for p = 1:sz(3)
        T2(r, :, p) = ifft(T1(r, :, p));
    end
end
Y = complex(zeros(sz));
for r = 1:sz(1)
    for c = 1:sz(2)
        Y(r, c, :) = ifft(T2(r, c, :));
    end
end
end
