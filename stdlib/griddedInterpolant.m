classdef griddedInterpolant
  properties
    GridVectors = {};
    Values = [];
    Method = 'linear';
    ExtrapolationMethod = 'linear';
  end
  methods
    function obj = griddedInterpolant(varargin)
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
          error('Adytum:InvalidArgument', 'griddedInterpolant: options must be text');
        end
        name = lower(char(opts{k}));
        if strcmp(name, 'method')
          if k + 1 > numel(opts)
            error('Adytum:InvalidArgument', 'griddedInterpolant: Method value missing');
          end
          method = char(opts{k + 1});
          k = k + 2;
        elseif strcmp(name, 'extrapolationmethod')
          if k + 1 > numel(opts)
            error('Adytum:InvalidArgument', 'griddedInterpolant: ExtrapolationMethod value missing');
          end
          extrap = char(opts{k + 1});
          k = k + 2;
        elseif strcmp(name, 'linear') || strcmp(name, 'nearest') || strcmp(name, 'pchip') || strcmp(name, 'spline') || strcmp(name, 'cubic')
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
          error('Adytum:InvalidArgument', 'griddedInterpolant: unknown option');
        end
      end
      if isempty(data)
        error('Adytum:InvalidArgument', 'griddedInterpolant: data arguments are required');
      end
      if numel(data) == 1
        V = data{1};
        if ~(isnumeric(V) || islogical(V))
          error('Adytum:InvalidArgument', 'griddedInterpolant: Values must be numeric');
        end
        if isvector(V)
          grids = {1:numel(V)};
        else
          nd0 = ndims(V);
          grids = cell(1, nd0);
          for d = 1:nd0
            grids{d} = 1:size(V, d);
          end
        end
      elseif numel(data) == 2
        a = data{1};
        V = data{2};
        if iscell(a)
          grids = a;
        elseif isnumeric(a) && isvector(a) && (isnumeric(V) || islogical(V)) && isvector(V) && numel(a) == numel(V)
          grids = {a};
        else
          error('Adytum:InvalidArgument', 'griddedInterpolant: expected a grid vector, a cell of grid vectors or (x1,...,V)');
        end
      else
        V = data{end};
        grids = cell(1, numel(data) - 1);
        for d = 1:numel(data) - 1
          grids{d} = data{d};
        end
      end
      if ~(isnumeric(V) || islogical(V)) || isempty(V)
        error('Adytum:InvalidArgument', 'griddedInterpolant: Values must be a nonempty numeric array');
      end
      V = double(V);
      if any(~isfinite(V(:)))
        error('Adytum:InvalidArgument', 'griddedInterpolant: Values must be finite');
      end
      nd = numel(grids);
      if nd < 1
        error('Adytum:InvalidArgument', 'griddedInterpolant: at least one grid vector is required');
      end
      gv = cell(1, nd);
      lens = zeros(1, nd);
      for d = 1:nd
        g = grids{d};
        if ~isnumeric(g) || ~isvector(g) || isempty(g)
          error('Adytum:InvalidArgument', 'griddedInterpolant: grid vectors must be nonempty numeric vectors');
        end
        g = double(g(:).');
        if any(~isfinite(g))
          error('Adytum:InvalidArgument', 'griddedInterpolant: grid vectors must be finite');
        end
        if numel(g) >= 2
          dg = diff(g);
          if ~(all(dg > 0) || all(dg < 0))
            error('Adytum:InvalidArgument', 'griddedInterpolant: grid vectors must be strictly monotonic');
          end
        end
        gv{d} = g;
        lens(d) = numel(g);
      end
      if nd == 1
        if ~isvector(V) || numel(V) ~= lens(1)
          error('Adytum:InvalidArgument', 'griddedInterpolant: Values must match the grid length');
        end
      else
        if ndims(V) ~= nd || ~isequal(size(V), lens)
          error('Adytum:InvalidArgument', 'griddedInterpolant: Values size must match the grid lengths');
        end
      end
      method = lower(method);
      extrap = lower(extrap);
      if ~(strcmp(method, 'linear') || strcmp(method, 'nearest') || strcmp(method, 'pchip') || strcmp(method, 'spline') || strcmp(method, 'cubic'))
        error('Adytum:InvalidArgument', 'griddedInterpolant: unknown Method');
      end
      if ~(strcmp(extrap, 'none') || strcmp(extrap, 'linear') || strcmp(extrap, 'nearest'))
        error('Adytum:InvalidArgument', 'griddedInterpolant: unknown ExtrapolationMethod');
      end
      if (strcmp(method, 'pchip') || strcmp(method, 'spline') || strcmp(method, 'cubic')) && nd ~= 1
        error('Adytum:Unsupported', 'griddedInterpolant: pchip/spline methods are only supported for 1-D grids');
      end
      obj.GridVectors = gv;
      obj.Values = V;
      obj.Method = method;
      obj.ExtrapolationMethod = extrap;
    end

    function r = subsref(obj, s)
      if ~strcmp(s.type, '()')
        error('Adytum:InvalidArgument', 'griddedInterpolant: unsupported indexing');
      end
      args = s.subs;
      nd = numel(obj.GridVectors);
      if nd < 1 || isempty(obj.Values)
        error('Adytum:InvalidArgument', 'griddedInterpolant: object is not initialized');
      end
      method = lower(char(obj.Method));
      extrap = lower(char(obj.ExtrapolationMethod));
      if ~(strcmp(method, 'linear') || strcmp(method, 'nearest') || strcmp(method, 'pchip') || strcmp(method, 'spline') || strcmp(method, 'cubic'))
        error('Adytum:InvalidArgument', 'griddedInterpolant: unknown Method');
      end
      if ~(strcmp(extrap, 'none') || strcmp(extrap, 'linear') || strcmp(extrap, 'nearest'))
        error('Adytum:InvalidArgument', 'griddedInterpolant: unknown ExtrapolationMethod');
      end
      if (strcmp(method, 'pchip') || strcmp(method, 'spline') || strcmp(method, 'cubic')) && nd ~= 1
        error('Adytum:Unsupported', 'griddedInterpolant: pchip/spline methods are only supported for 1-D grids');
      end
      if numel(args) == 1
        Q = args{1};
        if ~isnumeric(Q) || isempty(Q)
          error('Adytum:InvalidArgument', 'griddedInterpolant: query must be numeric');
        end
        if nd == 1
          sz = size(Q);
          qv = double(Q(:));
          out = zeros(numel(qv), 1);
          for i = 1:numel(qv)
            out(i) = eval_nd(obj, qv(i), method, extrap);
          end
          r = reshape(out, sz);
          return;
        else
          if ndims(Q) ~= 2 || size(Q, 2) ~= nd
            error('Adytum:InvalidArgument', 'griddedInterpolant: N-D query matrix must have one column per dimension');
          end
          m = size(Q, 1);
          out = zeros(m, 1);
          for i = 1:m
            out(i) = eval_nd_vec(obj, double(Q(i, :)), method, extrap);
          end
          r = out;
          return;
        end
      elseif numel(args) == nd
        arrays = cell(1, nd);
        target = [];
        for d = 1:nd
          if ~isnumeric(args{d}) || isempty(args{d})
            error('Adytum:InvalidArgument', 'griddedInterpolant: query coordinates must be numeric');
          end
          arrays{d} = double(args{d});
          if numel(args{d}) > 1
            if isempty(target)
              target = size(args{d});
            elseif ~isequal(size(args{d}), target)
              error('Adytum:InvalidArgument', 'griddedInterpolant: query arrays must have the same size');
            end
          end
        end
        if isempty(target)
          target = size(args{1});
        end
        n = prod(target);
        out = zeros(n, 1);
        for idx = 1:n
          pt = zeros(1, nd);
          for d = 1:nd
            a = arrays{d};
            if numel(a) == 1
              pt(d) = a(1);
            else
              pt(d) = a(idx);
            end
          end
          out(idx) = eval_nd_vec(obj, pt, method, extrap);
        end
        r = reshape(out, target);
        return;
      else
        error('Adytum:InvalidArgument', 'griddedInterpolant: expected a query matrix or one array per dimension');
      end
    end

    function y = eval_nd(obj, q, method, extrap)
      y = eval_nd_vec(obj, q, method, extrap);
    end

    function y = eval_nd_vec(obj, pt, method, extrap)
      nd = numel(obj.GridVectors);
      if strcmp(method, 'pchip') || strcmp(method, 'spline') || strcmp(method, 'cubic')
        g = obj.GridVectors{1};
        v = double(obj.Values(:));
        if g(end) < g(1)
          g = fliplr(g);
          v = flipud(v);
        end
        xq = pt(1);
        if xq < g(1)
          if strcmp(extrap, 'none')
            y = NaN;
          elseif strcmp(extrap, 'nearest')
            if strcmp(method, 'pchip')
              y = interp1(g, v, g(1), 'pchip');
            else
              y = interp1(g, v, g(1), 'spline');
            end
          else
            y = v(1) + (xq - g(1)) * (v(2) - v(1)) / (g(2) - g(1));
          end
        elseif xq > g(end)
          if strcmp(extrap, 'none')
            y = NaN;
          elseif strcmp(extrap, 'nearest')
            if strcmp(method, 'pchip')
              y = interp1(g, v, g(end), 'pchip');
            else
              y = interp1(g, v, g(end), 'spline');
            end
          else
            y = v(end) + (xq - g(end)) * (v(end) - v(end - 1)) / (g(end) - g(end - 1));
          end
        else
          if strcmp(method, 'pchip')
            y = interp1(g, v, xq, 'pchip');
          else
            y = interp1(g, v, xq, 'spline');
          end
        end
        return;
      end
      n_d = zeros(1, nd);
      strides = zeros(1, nd);
      st = 1;
      for d = 1:nd
        g = obj.GridVectors{d};
        n_d(d) = numel(g);
        strides(d) = st;
        st = st * n_d(d);
      end
      ii = zeros(1, nd);
      tt = zeros(1, nd);
      for d = 1:nd
        g = obj.GridVectors{d};
        vq = pt(d);
        lo = min(g(1), g(end));
        hi = max(g(1), g(end));
        if vq < lo || vq > hi
          if strcmp(extrap, 'none')
            y = NaN;
            return;
          elseif strcmp(extrap, 'nearest') || strcmp(method, 'nearest')
            vq = min(max(vq, lo), hi);
          end
        end
        nv = n_d(d);
        if nv == 1
          ii(d) = 1;
          tt(d) = 0;
          continue;
        end
        asc = g(1) < g(end);
        found = 0;
        for j = 1:nv - 1
          if asc
            if vq >= g(j) && vq <= g(j + 1)
              found = j;
              break;
            end
          else
            if vq <= g(j) && vq >= g(j + 1)
              found = j;
              break;
            end
          end
        end
        if found == 0
          if asc
            if vq < g(1)
              found = 1;
            else
              found = nv - 1;
            end
          else
            if vq > g(1)
              found = 1;
            else
              found = nv - 1;
            end
          end
        end
        ii(d) = found;
        tt(d) = (vq - g(found)) / (g(found + 1) - g(found));
      end
      V = double(obj.Values);
      if strcmp(method, 'nearest')
        lin = 1;
        for d = 1:nd
          off = 0;
          if n_d(d) > 1 && tt(d) >= 0.5
            off = 1;
          end
          lin = lin + (ii(d) - 1 + off) * strides(d);
        end
        y = V(lin);
        return;
      end
      y = 0;
      ncorners = 2 ^ nd;
      for mask = 0:ncorners - 1
        w = 1;
        lin = 1;
        for d = 1:nd
          if n_d(d) == 1
            bit = 0;
            wd = 1;
          else
            bit = mod(floor(mask / 2 ^ (d - 1)), 2);
            if bit == 1
              wd = tt(d);
            else
              wd = 1 - tt(d);
            end
          end
          w = w * wd;
          lin = lin + (ii(d) - 1 + bit) * strides(d);
        end
        y = y + w * V(lin);
      end
    end
  end
end
