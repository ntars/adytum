function c = centrality(G, type)
% CENTRALITY  Node centrality (degree supported).
if nargin < 2 || isempty(type), type = 'degree'; end
c = degree(G);
if ~strcmpi(type, 'degree')
    error('Adytum:Unsupported', 'centrality: only degree type supported');
end
n = size(G.Adj, 1);
if n > 1
    c = c / (n - 1);
end
end
