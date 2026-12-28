function k = geoinv(p, prob)
% GEOINV  Inverse geometric CDF.
if p <= 0
    k = 0;
    return;
end
k = ceil(log(1 - p) / log(1 - prob));
end
