function [B, L, N, A] = bwboundaries(BW, conn, option)
% BWBOUNDARIES  Trace object and hole boundaries of a binary image.
%   B = BWBOUNDARIES(BW) traces the outer boundaries and holes of the
%   foreground objects in BW using 8-connectivity and returns a cell array
%   of P-by-2 boundary coordinate matrices [row col] in clockwise order.
%   BWBOUNDARIES(BW, CONN) uses 4- or 8-connectivity. BWBOUNDARIES(BW,
%   CONN, OPTION) accepts 'holes' (default) or 'noholes'. When CONN is
%   omitted, a character second argument is interpreted as OPTION.
%   [B, L, N, A] = BWBOUNDARIES(...) also returns the label matrix L
%   (objects 1..N, holes N+1..N+H), the number of objects N, and the
%   (N+H)-by-N logical adjacency matrix A whose row k marks the object
%   owning boundary k. Hole pixels are traced as background components
%   that do not touch the image border, using the complementary
%   connectivity (4 for 8-connected objects and 8 for 4-connected).
if nargin < 1
    error('Adytum:InvalidArgument', 'bwboundaries: BW is required');
end
if ~(islogical(BW) || isnumeric(BW)) || isempty(BW) || ndims(BW) ~= 2
    error('Adytum:InvalidArgument', 'bwboundaries: BW must be a nonempty 2-D logical or numeric array');
end
if any(~isfinite(double(BW(:))))
    error('Adytum:InvalidArgument', 'bwboundaries: BW must contain only finite values');
end
BW = logical(BW);
if nargin < 2 || isempty(conn)
    conn = 8;
end
if ischar(conn) || isstring(conn)
    option = char(conn);
    conn = 8;
else
    if ~isnumeric(conn) || numel(conn) ~= 1 || (conn ~= 4 && conn ~= 8)
        error('Adytum:InvalidArgument', 'bwboundaries: CONN must be 4 or 8');
    end
    conn = double(conn);
    if nargin < 3 || isempty(option)
        option = 'holes';
    end
end
if ~(ischar(option) || isstring(option))
    error('Adytum:InvalidArgument', 'bwboundaries: OPTION must be ''holes'' or ''noholes''');
end
option = lower(char(option));
if ~strcmp(option, 'holes') && ~strcmp(option, 'noholes')
    error('Adytum:InvalidArgument', 'bwboundaries: OPTION must be ''holes'' or ''noholes''');
end
[m, n] = size(BW);
% Label foreground components.
fg_lab = zeros(m, n);
N = 0;
for i = 1:m
    for j = 1:n
        if BW(i, j) && fg_lab(i, j) == 0
            N = N + 1;
            fg_lab(i, j) = N;
            si = i;
            sj = j;
            while ~isempty(si)
                ci = si(end);
                cj = sj(end);
                si(end) = [];
                sj(end) = [];
                for di = -1:1
                    for dj = -1:1
                        if di == 0 && dj == 0
                            continue;
                        end
                        if conn == 4 && abs(di) + abs(dj) == 2
                            continue;
                        end
                        ni = ci + di;
                        nj = cj + dj;
                        if ni >= 1 && ni <= m && nj >= 1 && nj <= n && BW(ni, nj) && fg_lab(ni, nj) == 0
                            fg_lab(ni, nj) = N;
                            si(end + 1) = ni;
                            sj(end + 1) = nj;
                        end
                    end
                end
            end
        end
    end
end
% Label holes with complementary connectivity.
conn_h = 12 - conn;
holes = false(m, n);
bg_lab = zeros(m, n);
H = 0;
if strcmp(option, 'holes')
    for i = 1:m
        for j = 1:n
            if ~BW(i, j) && bg_lab(i, j) == 0
                % Flood the background component and note border contact.
                pix_r = i;
                pix_c = j;
                comp_r = i;
                comp_c = j;
                bg_lab(i, j) = -1;
                touches = (i == 1 || i == m || j == 1 || j == n);
                while ~isempty(pix_r)
                    ci = pix_r(end);
                    cj = pix_c(end);
                    pix_r(end) = [];
                    pix_c(end) = [];
                    for di = -1:1
                        for dj = -1:1
                            if di == 0 && dj == 0
                                continue;
                            end
                            if conn_h == 4 && abs(di) + abs(dj) == 2
                                continue;
                            end
                            ni = ci + di;
                            nj = cj + dj;
                            if ni >= 1 && ni <= m && nj >= 1 && nj <= n && ~BW(ni, nj) && bg_lab(ni, nj) == 0
                                bg_lab(ni, nj) = -1;
                                pix_r(end + 1) = ni;
                                pix_c(end + 1) = nj;
                                comp_r(end + 1) = ni;
                                comp_c(end + 1) = nj;
                                if ni == 1 || ni == m || nj == 1 || nj == n
                                    touches = true;
                                end
                            end
                        end
                    end
                end
                if ~touches
                    H = H + 1;
                    for k = 1:numel(comp_r)
                        bg_lab(comp_r(k), comp_c(k)) = H;
                        holes(comp_r(k), comp_c(k)) = true;
                    end
                else
                    for k = 1:numel(comp_r)
                        bg_lab(comp_r(k), comp_c(k)) = -2;
                    end
                end
            end
        end
    end
end
L = zeros(m, n);
for k = 1:N
    L(fg_lab == k) = k;
end
% Assign hole labels from bg_lab.
for i = 1:m
    for j = 1:n
        if bg_lab(i, j) > 0
            L(i, j) = N + bg_lab(i, j);
        end
    end
end
K = N + H;
B = cell(K, 1);
A = false(K, N);
for k = 1:N
    mask = (fg_lab == k);
    [sr, sc] = first_pixel(mask);
    B{k} = trace_boundary(mask, sr, sc, conn);
    A(k, k) = true;
end
for h = 1:H
    mask = (bg_lab == h);
    [sr, sc] = first_pixel(mask);
    B{N + h} = trace_boundary(mask, sr, sc, conn_h);
    % Find the enclosing object label by adjacent foreground pixels.
    counts = zeros(1, N);
    for i = 1:m
        for j = 1:n
            if mask(i, j)
                for di = -1:1
                    for dj = -1:1
                        ni = i + di;
                        nj = j + dj;
                        if ni >= 1 && ni <= m && nj >= 1 && nj <= n && fg_lab(ni, nj) > 0
                            counts(fg_lab(ni, nj)) = counts(fg_lab(ni, nj)) + 1;
                        end
                    end
                end
            end
        end
    end
    best = 0;
    bestc = 0;
    for lab = 1:N
        if counts(lab) > bestc
            bestc = counts(lab);
            best = lab;
        end
    end
    if best > 0
        A(N + h, best) = true;
    end
end
end

function [r, c] = first_pixel(mask)
[m, n] = size(mask);
r = 1;
c = 1;
for i = 1:m
    for j = 1:n
        if mask(i, j)
            r = i;
            c = j;
            return;
        end
    end
end
end

function bnd = trace_boundary(mask, sr, sc, conn)
if conn == 8
    dirs = [0 -1; -1 -1; -1 0; -1 1; 0 1; 1 1; 1 0; 1 -1];
else
    dirs = [0 -1; -1 0; 0 1; 1 0];
end
nDirs = size(dirs, 1);
[m, n] = size(mask);
bnd = [sr sc];
found = 0;
nxt = [sr sc];
for k = 1:nDirs - 1
    d = k + 1;
    nr = sr + dirs(d, 1);
    nc = sc + dirs(d, 2);
    if nr >= 1 && nr <= m && nc >= 1 && nc <= n && mask(nr, nc)
        found = d;
        nxt = [nr nc];
        break;
    end
end
if found == 0
    return;
end
bnd = [sr sc; nxt];
step = found;
cur = nxt;
guard = 0;
maxsteps = 4 * m * n + 10;
while true
    guard = guard + 1;
    if guard > maxsteps
        break;
    end
    back = mod(step - 1 + nDirs / 2, nDirs) + 1;
    nf = 0;
    nn = cur;
    for k = 1:nDirs
        d = mod(back - 1 + k, nDirs) + 1;
        nr = cur(1) + dirs(d, 1);
        nc = cur(2) + dirs(d, 2);
        if nr >= 1 && nr <= m && nc >= 1 && nc <= n && mask(nr, nc)
            nf = d;
            nn = [nr nc];
            break;
        end
    end
    if nf == 0
        break;
    end
    if nn(1) == sr && nn(2) == sc
        break;
    end
    bnd = [bnd; nn];
    cur = nn;
    step = nf;
end
end
