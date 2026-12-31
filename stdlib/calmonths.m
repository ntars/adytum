function cd = calmonths(n)
% CALMONTHS  Calendar duration of n months (vector-aware).
sz = size(n);
cd = struct('CalendarDuration', num2cell(ones(sz)), 'Months', num2cell(n), ...
            'Days', num2cell(zeros(sz)), 'Milliseconds', num2cell(zeros(sz)));
end
