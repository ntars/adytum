function Y = fftn(A)
% FFTN  N-dimensional discrete Fourier transform.
%   For matrices this equals fft2. Arrays with more than 2 dimensions
%   are not supported (N-D indexed reads are still pending).
    if ndims(A) <= 2
        Y = fft2(A);
        return;
    end
    error('Adytum:Unsupported', 'fftn: arrays with more than 2 dimensions are not supported');
end
