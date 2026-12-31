function B = imopen(A, se)
% IMOPEN  Morphological opening: erosion then dilation.
B = imdilate(imerode(A, se), se);
end
