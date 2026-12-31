function v = missing(varargin)
% MISSING  Missing value placeholder (numeric NaN in this runtime).
if isempty(varargin)
    v = NaN;
else
    sz = zeros(1, numel(varargin));
    for k = 1:numel(varargin)
        sz(k) = double(varargin{k});
    end
    v = NaN(sz);
end
end
