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
        vals = x(:);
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
      obj.Categories = cats;
      obj.Values = vals;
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
