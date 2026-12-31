function mse = immse(A, B)
% IMMSE  Mean squared error between two images (computed in double precision).
Ad = double(A);
Bd = double(B);
mse = mean((Ad(:) - Bd(:)).^2);
end
