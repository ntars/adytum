function tf = isleap(y)
% ISLEAP  True when year y is a Gregorian leap year.
tf = (mod(y, 4) == 0 && mod(y, 100) ~= 0) || mod(y, 400) == 0;
end
