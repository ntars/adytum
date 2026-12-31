function cd = calquarters(n)
% CALQUARTERS  Calendar duration of n quarters (vector-aware).
sz = size(n);
cd = struct('CalendarDuration', num2cell(ones(sz)), 'Months', num2cell(3 * n), ...
            'Days', num2cell(zeros(sz)), 'Milliseconds', num2cell(zeros(sz)));
end
