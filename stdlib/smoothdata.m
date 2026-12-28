function y = smoothdata(x)
% SMOOTHDATA  Simple 3-point moving-average smoothing.
y = movmean(x, 3);
end
