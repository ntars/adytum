function mse = immse(A, B)
% IMMSE  Mean squared error between two images.
mse = mean((A(:) - B(:)).^2);
end
