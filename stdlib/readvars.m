function varargout = readvars(filename, varargin)
% READVARS  Read columns of a numeric file as separate variables.
M = readmatrix(filename, varargin{:});
nc = size(M, 2);
for k = 1:nargout
    if k <= nc
        varargout{k} = M(:, k);
    else
        varargout{k} = [];
    end
end
end
