function B = imfilter(A, h)
% IMDIRFILTER  Simple 2-D filter (same as filter2(h, A)) with zero padding.
B = filter2(h, A);
end
