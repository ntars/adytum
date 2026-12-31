function CC = bwconncomp(BW, conn)
% BWCONNCOMP  4- or 8-connected component labelling metadata.
if nargin < 2 || isempty(conn), conn = 8; end
BW = logical(BW);
[m, n] = size(BW);
seen = false(m, n);
list = {};
num = 0;
for i = 1:m
    for j = 1:n
        if BW(i, j) && ~seen(i, j)
            num = num + 1;
            seen(i, j) = true;
            si = i; sj = j;
            pix = [];
            while ~isempty(si)
                ci = si(end); cj = sj(end);
                si(end) = []; sj(end) = [];
                pix(end + 1) = ci + (cj - 1) * m;
                for di = -1:1
                    for dj = -1:1
                        if di == 0 && dj == 0, continue; end
                        if conn == 4 && abs(di) + abs(dj) == 2, continue; end
                        ni = ci + di; nj = cj + dj;
                        if ni >= 1 && ni <= m && nj >= 1 && nj <= n && BW(ni, nj) && ~seen(ni, nj)
                            seen(ni, nj) = true;
                            si(end + 1) = ni; sj(end + 1) = nj;
                        end
                    end
                end
            end
            list{num} = pix;
        end
    end
end
CC = struct();
CC.Connectivity = conn;
CC.ImageSize = [m, n];
CC.NumObjects = num;
CC.PixelIdxList = list;
end
