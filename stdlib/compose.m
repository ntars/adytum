function out = compose(fmt, varargin)
% COMPOSE  Format values with a sprintf format (char result).
out = sprintf(fmt, varargin{:});
end
