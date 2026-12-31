function tf = isfloat(x)
% ISFLOAT  True when x is a floating-point array (double/single).
c = class(x);
tf = strcmp(c, 'double') || strcmp(c, 'single');
end
