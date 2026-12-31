function [bins, binsizes] = conncomp(G)
% CONNCOMP  Connected components of a graph descriptor.
A = G.Adj;
n = size(A, 1);
bins = zeros(1, n);
num = 0;
sizes = [];
for s = 1:n
    if bins(s) == 0
        num = num + 1;
        count = 0;
        stack = [s];
        bins(s) = num;
        while ~isempty(stack)
            v = stack(end);
            stack(end) = [];
            count = count + 1;
            for j = 1:n
                if bins(j) == 0 && (A(v, j) ~= 0 || A(j, v) ~= 0)
                    bins(j) = num;
                    stack(end + 1) = j;
                end
            end
        end
        sizes(end + 1) = count;
    end
end
binsizes = sizes;
end
