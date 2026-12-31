function R = retime(T, tq, method)
% RETIME  Resample a timetable onto query times tq.
%   R = retime(T, tq)              nearest-neighbour (default)
%   R = retime(T, tq, method)      nearest | linear | previous | next | spline | pchip
if nargin < 3 || isempty(method)
    method = 'nearest';
end
tt = T.Time(:);
q = tq(:);
nq = numel(q);
d = T.Data;
out = resample_matrix(tt, d, q, method);
cols = cell(1, 1);
cols{1} = out;
names = {};
names{1} = 'Data';
fnames = fieldnames(T);
for k = 1:numel(fnames)
    nm = fnames{k};
    if strcmp(nm, 'Time') || strcmp(nm, 'Data')
        continue;
    end
    col = T.(nm);
    if isnumeric(col) && size(col, 1) == numel(tt)
        cols{numel(cols) + 1} = resample_matrix(tt, col, q, method);
        names{numel(names) + 1} = nm;
    end
end
R = struct('Time', tq(:)', 'Data', cols{1});
for k = 2:numel(cols)
    R.(names{k}) = cols{k};
end
end

function out = resample_matrix(tt, d, q, method)
if isvector(d)
    d = d(:);
end
nq = numel(q);
nc = size(d, 2);
out = NaN(nq, nc);
lm = lower(char(method));
for j = 1:nc
    col = d(:, j);
    if strcmp(lm, 'nearest')
        for i = 1:nq
            [~, k] = min(abs(tt - q(i)));
            out(i, j) = col(k);
        end
    elseif strcmp(lm, 'linear') || strcmp(lm, 'spline') || strcmp(lm, 'pchip')
        out(:, j) = interp1(tt, col, q, lm);
    elseif strcmp(lm, 'previous')
        for i = 1:nq
            idx = find(tt <= q(i), 1, 'last');
            if ~isempty(idx)
                out(i, j) = col(idx);
            end
        end
    elseif strcmp(lm, 'next')
        for i = 1:nq
            idx = find(tt >= q(i), 1, 'first');
            if ~isempty(idx)
                out(i, j) = col(idx);
            end
        end
    else
        error('Adytum:InvalidArgument', 'retime: unknown method ''%s''', method);
    end
end
end
