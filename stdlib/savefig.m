function savefig(H, filename, varargin)
% SAVEFIG  Save a figure to a file (delegates to saveas).
if nargin < 2
    filename = H;
    H = gcf;
end
saveas(H, filename, varargin{:});
end
