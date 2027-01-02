classdef ordinal
% ORDINAL  Ordered categorical array (sorted level comparisons).
%   o = ordinal({'low','mid','high'}, {'low','mid','high'}) creates an
%   ordered categorical with the given level order. Comparisons (<, <=, >,
%   >=) compare category ranks and return logical scalars for scalar
%   instances.
  properties
    Categories
    Values
  end
  methods
    function obj = ordinal(x, levels)
      if nargin < 1
        obj.Categories = {};
        obj.Values = {};
        return;
      end
      if ischar(x)
        vals = {x};
      elseif iscell(x)
        vals = x;
      elseif isstring(x)
        vals = cell(size(x));
        for k = 1:numel(x)
          vals{k} = char(x(k));
        end
      else
        error('Adytum:InvalidArgument', 'ordinal: expected char or cellstr');
      end
      if nargin >= 2 && ~isempty(levels)
        if ischar(levels)
          cats = {levels};
        else
          cats = levels;
        end
      else
        cats = local_sorted_unique(vals);
      end
      for i = 1:numel(vals)
        idx = local_index(cats, vals{i});
        if idx == 0
          error('Adytum:InvalidArgument', 'ordinal: value not in category levels');
        end
      end
      % An ordinal array has one object element per input value, preserving
      % the input's shape (e.g. 1x3 cellstr -> 1x3 ordinal array).
      sd = size(vals);
      nr = sd(1);
      nc = sd(2);
      base = obj;
      for i = 1:numel(vals)
        elem = base;
        elem.Categories = cats;
        elem.Values = {vals{i}};
        if i == 1
          obj = elem;
        elseif numel(sd) <= 2 && nr >= 1 && nc >= 1
          r = mod(i - 1, nr) + 1;
          c = floor((i - 1) / nr) + 1;
          obj(r, c) = elem;
        else
          obj(i) = elem;
        end
      end
    end
    function r = lt(a, b)
      r = local_cmp(a, b) < 0;
    end
    function r = le(a, b)
      r = local_cmp(a, b) <= 0;
    end
    function r = gt(a, b)
      r = local_cmp(a, b) > 0;
    end
    function r = ge(a, b)
      r = local_cmp(a, b) >= 0;
    end
  end
end

function cats = local_sorted_unique(vals)
  u = {};
  for i = 1:numel(vals)
    s = vals{i};
    found = 0;
    for j = 1:numel(u)
      if strcmp(s, u{j})
        found = 1;
        break;
      end
    end
    if ~found
      u{numel(u) + 1} = s;
    end
  end
  cats = sort(u);
  if size(cats, 1) > 1
    cats = cats(:)';
  end
end

function idx = local_index(cats, s)
  idx = 0;
  for j = 1:numel(cats)
    if strcmp(cats{j}, s)
      idx = j;
      return;
    end
  end
end

function d = local_cmp(a, b)
  va = a.Values;
  if iscell(va)
    sa = va{1};
  else
    sa = va;
  end
  ra = local_index(a.Categories, sa);
  if isa(b, 'ordinal')
    vb = b.Values;
    if iscell(vb)
      sb = vb{1};
    else
      sb = vb;
    end
  elseif ischar(b)
    sb = b;
  else
    error('Adytum:InvalidArgument', 'ordinal: can only compare with ordinal or char');
  end
  arm = b;
  if isa(b, 'ordinal')
    cats = b.Categories;
  else
    cats = a.Categories;
  end
  rb = local_index(cats, sb);
  if ra == 0 || rb == 0
    error('Adytum:InvalidArgument', 'ordinal: value not in category levels');
  end
  d = ra - rb;
end
