function B = imclose(A, se)
% IMCLOSE  Morphological closing: dilation then erosion.
B = imerode(imdilate(A, se), se);
end
