function jd = juliandate(d)
% JULIANDATE  Convert datetime/date to astronomical Julian date.
if isnumeric(d)
    dn = d;
else
    dn = datenum(d);
end
jd = dn + 1721058.5;
end
