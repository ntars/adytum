function R = retime(T, tq)
% RETIME  Nearest-neighbour resampling of a timetable onto query times tq.
tt = T.Time(:);
d = T.Data;
nq = numel(tq);
out = zeros(nq, size(d, 2));
for i = 1:nq
  [~, k] = min(abs(tt - tq(i)));
  out(i, :) = d(k, :);
end
R = struct('Time', tq(:)', 'Data', out);
end
