function q = quarter(d)
% QUARTER  Quarter of year for a date.
if ischar(d) || isstring(d)
    d = datetime(char(d));
elseif isnumeric(d)
    v = datevec(d);
    q = floor((v(2) - 1) / 3) + 1;
    return;
end
q = floor((d.Month - 1) / 3) + 1;
end
