function z = standardize(x)
% STANDARDIZE  Center to zero mean and scale to unit standard deviation.
m = mean(x);
s = std(x);
if s == 0
    z = x - m;
else
    z = (x - m) ./ s;
end
end
