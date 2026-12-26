function y = zscore(x)
% ZSCORE  Standardized z-scores: (x - mean(x)) / std(x).
    y = (x - mean(x)) ./ std(x);
end
