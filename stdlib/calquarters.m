function cd = calquarters(n)
% CALQUARTERS  Calendar duration of n quarters.
    cd = struct('CalendarDuration', 1, 'Months', 3 * n, 'Days', 0, 'Milliseconds', 0);
end
