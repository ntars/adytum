function r = geornd(p)
% GEORND  Geometric random numbers (number of failures before success).
if p >= 1
    r = 0;
else
    r = floor(log(rand) / log(1 - p));
end
end
