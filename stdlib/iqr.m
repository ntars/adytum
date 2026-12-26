function y = iqr(x)
% IQR  Interquartile range (p75 - p25).
    y = prctile(x, 75) - prctile(x, 25);
end
