function Y = fftn(A)
% FFTN  N-dimensional discrete Fourier transform.
%   Up to 3 dimensions: sequential 1-D FFTs along each dimension; 2-D uses
%   fft2; higher dimensions are not supported.
d = ndims(A);
if d <= 2
    Y = fft2(A);
    return;
end
if d > 3
    error('Adytum:Unsupported', 'fftn: arrays with more than 3 dimensions are not supported');
end
sz = size(A);
T1 = complex(zeros(sz));
for c = 1:sz(2)
    for p = 1:sz(3)
        T1(:, c, p) = fft(A(:, c, p));
    end
end
T2 = complex(zeros(sz));
for r = 1:sz(1)
    for p = 1:sz(3)
        T2(r, :, p) = fft(T1(r, :, p));
    end
end
Y = complex(zeros(sz));
for r = 1:sz(1)
    for c = 1:sz(2)
        Y(r, c, :) = fft(T2(r, c, :));
    end
end
end
