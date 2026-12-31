function B = imbothat(A, se)
% IMBOTHAT  Bottom-hat transform: closing(A) - A.
B = double(imclose(A, se)) - double(A);
end
