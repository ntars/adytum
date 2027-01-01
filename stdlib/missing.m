function v = missing(varargin)
% MISSING  Missing value placeholder.
% For numeric arrays this is a NaN carrying the Adytum missing sentinel
% payload; string(missing) becomes a missing string element.
v = typecast(uint32([1 2146959360]), 'double');
if ~isempty(varargin)
    sz = zeros(1, numel(varargin));
    for k = 1:numel(varargin)
        sz(k) = double(varargin{k});
    end
    if numel(sz) == 1
        sz = [sz sz];
    end
    v = repmat(v, sz);
end
end
