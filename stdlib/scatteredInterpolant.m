classdef scatteredInterpolant
  properties
    Points = [];
    Values = [];
    Method = 'linear';
    ExtrapolationMethod = 'linear';
  end
  methods
    function obj = scatteredInterpolant(varargin)
      if nargin == 0
        return;
      end
      idxopt = 0;
      for k = 1:numel(varargin)
        if ischar(varargin{k}) || isstring(varargin{k})
          idxopt = k;
          break;
        end
      end
      if idxopt == 0
        data = varargin;
        opts = {};
      else
        data = varargin(1:idxopt - 1);
        opts = varargin(idxopt:end);
      end
      method = 'linear';
      extrap = 'linear';
      k = 1;
      while k <= numel(opts)
        if ~(ischar(opts{k}) || isstring(opts{k}))
          error('Adytum:InvalidArgument', 'scatteredInterpolant: options must be text');
        end
        name = lower(char(opts{k}));
        if strcmp(name, 'method')
          if k + 1 > numel(opts)
            error('Adytum:InvalidArgument', 'scatteredInterpolant: Method value missing');
          end
          method = char(opts{k + 1});
          k = k + 2;
        elseif strcmp(name, 'extrapolationmethod')
          if k + 1 > numel(opts)
            error('Adytum:InvalidArgument', 'scatteredInterpolant: ExtrapolationMethod value missing');
          end
          extrap = char(opts{k + 1});
          k = k + 2;
        elseif strcmp(name, 'linear') || strcmp(name, 'nearest') || strcmp(name, 'natural')
          method = char(opts{k});
          if k + 1 <= numel(opts) && (ischar(opts{k + 1}) || isstring(opts{k + 1})) && ...
              (strcmpi(char(opts{k + 1}), 'linear') || strcmpi(char(opts{k + 1}), 'none') || strcmpi(char(opts{k + 1}), 'nearest'))
            extrap = char(opts{k + 1});
            k = k + 2;
          else
            k = k + 1;
          end
        elseif strcmp(name, 'none')
          extrap = char(opts{k});
          k = k + 1;
        else
          error('Adytum:InvalidArgument', 'scatteredInterpolant: unknown option');
        end
      end
      if numel(data) < 2
        error('Adytum:InvalidArgument', 'scatteredInterpolant: expected (x,y,v), (x,y,z,v) or (P,v)');
      end
      if numel(data) == 2
        P = data{1};
        v = data{2};
      elseif numel(data) == 3
        x = data{1};
        y = data{2};
        v = data{3};
        if ~(isnumeric(x) && isnumeric(y))
          error('Adytum:InvalidArgument', 'scatteredInterpolant: coordinates must be numeric');
        end
        P = [double(x(:)), double(y(:))];
      elseif numel(data) == 4
        x = data{1};
        y = data{2};
        z = data{3};
        v = data{4};
        if ~(isnumeric(x) && isnumeric(y) && isnumeric(z))
          error('Adytum:InvalidArgument', 'scatteredInterpolant: coordinates must be numeric');
        end
        P = [double(x(:)), double(y(:)), double(z(:))];
      else
        error('Adytum:InvalidArgument', 'scatteredInterpolant: too many data arguments');
      end
      if ~isnumeric(P) || isempty(P) || ndims(P) ~= 2
        error('Adytum:InvalidArgument', 'scatteredInterpolant: Points must be a numeric N-by-2 or N-by-3 matrix');
      end
      P = double(P);
      dim = size(P, 2);
      if dim ~= 2 && dim ~= 3
        error('Adytum:InvalidArgument', 'scatteredInterpolant: Points must have 2 or 3 columns');
      end
      if ~isnumeric(v) || ~isvector(v) || isempty(v)
        error('Adytum:InvalidArgument', 'scatteredInterpolant: Values must be a nonempty numeric vector');
      end
      v = double(v(:));
      if numel(v) ~= size(P, 1)
        error('Adytum:InvalidArgument', 'scatteredInterpolant: Points and Values must have the same number of rows');
      end
      if any(~isfinite(P(:))) || any(~isfinite(v))
        error('Adytum:InvalidArgument', 'scatteredInterpolant: Points and Values must be finite');
      end
      N = size(P, 1);
      for i = 1:N - 1
        for j = i + 1:N
          if all(P(i, :) == P(j, :))
            error('Adytum:InvalidArgument', 'scatteredInterpolant: duplicate points are not allowed');
          end
        end
      end
      method = lower(method);
      extrap = lower(extrap);
      if strcmp(method, 'natural')
        error('Adytum:Unsupported', 'scatteredInterpolant: natural-neighbor interpolation is not supported');
      end
      if ~(strcmp(method, 'linear') || strcmp(method, 'nearest'))
        error('Adytum:InvalidArgument', 'scatteredInterpolant: unknown Method');
      end
      if ~(strcmp(extrap, 'none') || strcmp(extrap, 'linear') || strcmp(extrap, 'nearest'))
        error('Adytum:InvalidArgument', 'scatteredInterpolant: unknown ExtrapolationMethod');
      end
      if strcmp(method, 'linear') && dim ~= 2
        error('Adytum:Unsupported', 'scatteredInterpolant: linear interpolation is only supported for 2-D points; use Method ''nearest''');
      end
      obj.Points = P;
      obj.Values = v;
      obj.Method = method;
      obj.ExtrapolationMethod = extrap;
    end

    function r = subsref(obj, s)
      if ~strcmp(s.type, '()')
        error('Adytum:InvalidArgument', 'scatteredInterpolant: unsupported indexing');
      end
      args = s.subs;
      if isempty(obj.Points) || isempty(obj.Values)
        error('Adytum:InvalidArgument', 'scatteredInterpolant: object is not initialized');
      end
      dim = size(obj.Points, 2);
      method = lower(char(obj.Method));
      extrap = lower(char(obj.ExtrapolationMethod));
      if ~(strcmp(method, 'linear') || strcmp(method, 'nearest'))
        error('Adytum:InvalidArgument', 'scatteredInterpolant: unknown Method');
      end
      if ~(strcmp(extrap, 'none') || strcmp(extrap, 'linear') || strcmp(extrap, 'nearest'))
        error('Adytum:InvalidArgument', 'scatteredInterpolant: unknown ExtrapolationMethod');
      end
      if strcmp(method, 'linear') && dim ~= 2
        error('Adytum:Unsupported', 'scatteredInterpolant: linear interpolation is only supported for 2-D points; use Method ''nearest''');
      end
      T = [];
      if strcmp(method, 'linear')
        T = obj.delaunay2(obj.Points);
      end
      if numel(args) == 1
        Q = args{1};
        if ~isnumeric(Q) || isempty(Q)
          error('Adytum:InvalidArgument', 'scatteredInterpolant: query must be numeric');
        end
        if isvector(Q) && numel(Q) == dim
          Q = Q(:).';
        end
        if ndims(Q) ~= 2 || size(Q, 2) ~= dim
          error('Adytum:InvalidArgument', 'scatteredInterpolant: query matrix must have one column per dimension');
        end
        m = size(Q, 1);
        out = zeros(m, 1);
        for i = 1:m
          out(i) = eval_point(obj, double(Q(i, :)), T, method, extrap);
        end
        r = out;
        return;
      elseif numel(args) == dim
        arrays = cell(1, dim);
        target = [];
        for d = 1:dim
          if ~isnumeric(args{d}) || isempty(args{d})
            error('Adytum:InvalidArgument', 'scatteredInterpolant: query coordinates must be numeric');
          end
          arrays{d} = double(args{d});
          if numel(args{d}) > 1
            if isempty(target)
              target = size(args{d});
            elseif ~isequal(size(args{d}), target)
              error('Adytum:InvalidArgument', 'scatteredInterpolant: query arrays must have the same size');
            end
          end
        end
        if isempty(target)
          target = size(args{1});
        end
        n = prod(target);
        out = zeros(n, 1);
        for idx = 1:n
          pt = zeros(1, dim);
          for d = 1:dim
            a = arrays{d};
            if numel(a) == 1
              pt(d) = a(1);
            else
              pt(d) = a(idx);
            end
          end
          out(idx) = eval_point(obj, pt, T, method, extrap);
        end
        r = reshape(out, target);
        return;
      else
        error('Adytum:InvalidArgument', 'scatteredInterpolant: expected a query matrix or one array per dimension');
      end
    end

    function y = eval_point(obj, pt, T, method, extrap)
      if strcmp(method, 'nearest')
        y = nearest_value(obj, pt);
        return;
      end
      P = obj.Points;
      V = obj.Values;
      qx = pt(1);
      qy = pt(2);
      bestmn = -Inf;
      bl1 = 0;
      bl2 = 0;
      bl3 = 0;
      bi1 = 1;
      bi2 = 1;
      bi3 = 1;
      for t = 1:size(T, 1)
        i1 = T(t, 1);
        i2 = T(t, 2);
        i3 = T(t, 3);
        x1 = P(i1, 1);
        y1 = P(i1, 2);
        x2 = P(i2, 1);
        y2 = P(i2, 2);
        x3 = P(i3, 1);
        y3 = P(i3, 2);
        det = (y2 - y3) * (x1 - x3) + (x3 - x2) * (y1 - y3);
        if abs(det) < 1e-14
          continue;
        end
        l1 = ((y2 - y3) * (qx - x3) + (x3 - x2) * (qy - y3)) / det;
        l2 = ((y3 - y1) * (qx - x3) + (x1 - x3) * (qy - y3)) / det;
        l3 = 1 - l1 - l2;
        mn = min([l1 l2 l3]);
        if mn >= -1e-10
          y = l1 * V(i1) + l2 * V(i2) + l3 * V(i3);
          return;
        end
        if mn > bestmn
          bestmn = mn;
          bl1 = l1;
          bl2 = l2;
          bl3 = l3;
          bi1 = i1;
          bi2 = i2;
          bi3 = i3;
        end
      end
      if strcmp(extrap, 'none')
        y = NaN;
      elseif strcmp(extrap, 'nearest')
        y = nearest_value(obj, pt);
      else
        y = bl1 * V(bi1) + bl2 * V(bi2) + bl3 * V(bi3);
      end
    end

    function y = nearest_value(obj, pt)
      P = obj.Points;
      V = obj.Values;
      dim = size(P, 2);
      best = 1;
      bd = Inf;
      for i = 1:size(P, 1)
        d2 = 0;
        for d = 1:dim
          d2 = d2 + (P(i, d) - pt(d)) ^ 2;
        end
        if d2 < bd
          bd = d2;
          best = i;
        end
      end
      y = V(best);
    end

    function T = delaunay2(obj, P)
      N = size(P, 1);
      if N < 3
        error('Adytum:InvalidArgument', 'scatteredInterpolant: at least 3 points are required for linear interpolation');
      end
      Qc = P - repmat(P(1, :), N, 1);
      if rank(Qc) < 2
        error('Adytum:InvalidArgument', 'scatteredInterpolant: points must not be collinear for linear interpolation');
      end
      xmin = min(P(:, 1));
      xmax = max(P(:, 1));
      ymin = min(P(:, 2));
      ymax = max(P(:, 2));
      cx = (xmin + xmax) / 2;
      cy = (ymin + ymax) / 2;
      span = max([xmax - xmin, ymax - ymin, 1]);
      Q = [P; cx - 20 * span, cy - 20 * span; cx + 20 * span, cy - 20 * span; cx, cy + 20 * span];
      T = [N + 1, N + 2, N + 3];
      for p = 1:N
        px = Q(p, 1);
        py = Q(p, 2);
        M = size(T, 1);
        bad = false(M, 1);
        for t = 1:M
          bad(t) = obj.in_circle(Q, T(t, 1), T(t, 2), T(t, 3), px, py);
        end
        E = zeros(0, 2);
        for t = 1:M
          if bad(t)
            a = T(t, 1);
            b = T(t, 2);
            c = T(t, 3);
            E(end + 1, :) = [min(a, b), max(a, b)];
            E(end + 1, :) = [min(b, c), max(b, c)];
            E(end + 1, :) = [min(c, a), max(c, a)];
          end
        end
        Bnd = zeros(0, 2);
        for e = 1:size(E, 1)
          u = E(e, 1);
          v = E(e, 2);
          cnt = 0;
          for f = 1:size(E, 1)
            if E(f, 1) == u && E(f, 2) == v
              cnt = cnt + 1;
            end
          end
          if cnt == 1
            Bnd(end + 1, :) = [u v];
          end
        end
        Tnew = zeros(0, 3);
        for t = 1:M
          if ~bad(t)
            Tnew(end + 1, :) = T(t, :);
          end
        end
        for e = 1:size(Bnd, 1)
          Tnew(end + 1, :) = [Bnd(e, 1), Bnd(e, 2), p];
        end
        T = Tnew;
      end
      Tout = zeros(0, 3);
      for t = 1:size(T, 1)
        if T(t, 1) <= N && T(t, 2) <= N && T(t, 3) <= N
          Tout(end + 1, :) = T(t, :);
        end
      end
      T = Tout;
    end

    function tf = in_circle(obj, Q, i, j, k, px, py)
      ax = Q(i, 1);
      ay = Q(i, 2);
      bx = Q(j, 1);
      by = Q(j, 2);
      cx = Q(k, 1);
      cy = Q(k, 2);
      d = 2 * (ax * (by - cy) + bx * (cy - ay) + cx * (ay - by));
      if abs(d) < 1e-14
        tf = false;
        return;
      end
      a2 = ax * ax + ay * ay;
      b2 = bx * bx + by * by;
      c2 = cx * cx + cy * cy;
      ux = (a2 * (by - cy) + b2 * (cy - ay) + c2 * (ay - by)) / d;
      uy = (a2 * (cx - bx) + b2 * (ax - cx) + c2 * (bx - ax)) / d;
      r2 = (ax - ux) ^ 2 + (ay - uy) ^ 2;
      dist2 = (px - ux) ^ 2 + (py - uy) ^ 2;
      tf = dist2 <= r2 + 1e-10 * max(1, r2);
    end
  end
end
