function y = month(d)
% MONTH  Month component of a datetime struct or date string.
if ischar(d) || isstring(d), d = datetime(char(d)); end
y = d.Month;
if isstruct(d) && isfield(d, 'NaT')
    nat = d.NaT;
    if iscell(nat)
        if isscalar(y)
            y = repmat(y, size(nat));
        end
        for k = 1:numel(nat)
            if logical(nat{k})
                y(k) = NaN;
            end
        end
    elseif isscalar(nat)
        if logical(nat)
            y = NaN;
        end
    else
        if isscalar(y)
            y = repmat(y, size(nat));
        end
        y(logical(nat)) = NaN;
    end
end
end
