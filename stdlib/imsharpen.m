function B = imsharpen(A)
% IMSHARPEN  Unsharp-mask sharpening.
if max(A(:)) == min(A(:))
    B = A;
    return;
end
amount = 1.0;
sigma = 1.0;
G = imgaussfilt(double(A), sigma);
B = double(A) + amount * (double(A) - G);
end
