function G = im2gray(A)
% IM2GRAY  Convert RGB image to grayscale.
if size(A, 3) == 3
    G = rgb2gray(A);
else
    G = A;
end
end
