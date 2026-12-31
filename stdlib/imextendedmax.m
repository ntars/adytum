function B = imextendedmax(I, h, conn)
% IMEXTENDEDMAX  Extended maxima of a grayscale image.
% B = imextendedmax(I,h) returns a logical image marking the regional
% maxima of imhmax(I,h), i.e. maxima whose height is at least h.
if nargin < 2
  error('Adytum:InvalidArgument', 'imextendedmax: requires image and h');
end
if nargin < 3 || isempty(conn)
  conn = 8;
end
J = imhmax(I, h, conn);
B = regional_extrema(J, conn, true);
end

function B = regional_extrema(A, conn, wantmax)
[m, n] = size(A);
if conn == 4
  di = [-1 1 0 0];
  dj = [0 0 -1 1];
else
  di = [-1 -1 -1 0 0 1 1 1];
  dj = [-1 0 1 -1 1 -1 0 1];
end
visited = false(m, n);
B = false(m, n);
for r = 1:m
  for c = 1:n
    if visited(r, c)
      continue;
    end
    v = A(r, c);
    queue = [r, c];
    visited(r, c) = true;
    comp = zeros(0, 2);
    isext = true;
    idx = 1;
    while idx <= size(queue, 1)
      rr = queue(idx, 1);
      cc = queue(idx, 2);
      idx = idx + 1;
      comp(end + 1, :) = [rr, cc];
      for t = 1:numel(di)
        nr = rr + di(t);
        nc = cc + dj(t);
        if nr >= 1 && nr <= m && nc >= 1 && nc <= n
          if A(nr, nc) == v
            if ~visited(nr, nc)
              visited(nr, nc) = true;
              queue(end + 1, :) = [nr, nc];
            end
          elseif wantmax
            if A(nr, nc) > v
              isext = false;
            end
          else
            if A(nr, nc) < v
              isext = false;
            end
          end
        end
      end
    end
    if isext
      for t = 1:size(comp, 1)
        B(comp(t, 1), comp(t, 2)) = true;
      end
    end
  end
end
end
