function B = imtophat(A, se)
% IMTOPHAT  Top-hat transform: A - opening(A).
B = double(A) - double(imopen(A, se));
end
