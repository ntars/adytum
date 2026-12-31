function cd = calweeks(n)
% CALWEEKS  Calendar duration of n weeks (vector-aware).
sz = size(n);
cd = struct('CalendarDuration', num2cell(ones(sz)), 'Months', num2cell(zeros(sz)), ...
            'Days', num2cell(7 * n), 'Milliseconds', num2cell(zeros(sz)));
end
