function q = imquantize(A, levels)
% IMQUANTIZE  Quantize image intensities using threshold levels.
levels = sort(levels(:).');
q = ones(size(A));
for k = 1:numel(levels)
    q(A > levels(k)) = k + 1;
end
end
