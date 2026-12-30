function cd = calweeks(n)
% CALWEEKS  Calendar duration of n weeks.
    cd = struct('CalendarDuration', 1, 'Months', 0, 'Days', 7 * n, 'Milliseconds', 0);
end
