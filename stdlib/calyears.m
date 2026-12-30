function cd = calyears(n)
% CALYEARS  Calendar duration of n years.
    cd = struct('CalendarDuration', 1, 'Months', 12 * n, 'Days', 0, 'Milliseconds', 0);
end
