function d = NaT(varargin)
% NAT  Not-a-Time datetime value (scalar or requested size).
base = datetime('NaT');
if isempty(varargin)
    d = base;
elseif numel(varargin) == 1
    d = repmat(base, varargin{1});
else
    d = repmat(base, varargin{1}, varargin{2});
end
end
