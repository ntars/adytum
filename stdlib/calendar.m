function C = calendar(y, m)
% CALENDAR  Month calendar as a 6x7 matrix (Sunday first column).
if nargin == 0
    v = datevec(now);
    y = v(1); m = v(2);
elseif nargin == 1
    v = datevec(y);
    y = v(1); m = v(2);
end
C = zeros(6, 7);
nd = eomday(y, m);
w = weekday(datenum(y, m, 1));
row = 1;
col = w;
for d = 1:nd
    if row <= 6 && col <= 7
        C(row, col) = d;
    end
    col = col + 1;
    if col > 7
        col = 1;
        row = row + 1;
    end
end
end
