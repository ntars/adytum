classdef Map < handle
  properties
    keys = {}
    vals = {}
  end
  methods
    function obj = Map(ks, vs)
      if nargin == 0
        return;
      end
      if iscell(ks)
        obj.keys = ks;
      else
        obj.keys = num2cell(ks);
      end
      if nargin < 2
        obj.vals = cell(size(obj.keys));
      elseif iscell(vs)
        obj.vals = vs;
      else
        obj.vals = num2cell(vs);
      end
    end
    function r = subsref(obj, s)
      if strcmp(s.type, '()')
        key = s.subs{1};
        idx = obj.findKey(key);
        if idx == 0
          error('MATLAB:Containers:Map:NoKey', 'The specified key is not present in this container.');
        end
        r = obj.vals{idx};
      else
        error('Adytum:MapUnsupported', 'dot indexing on containers.Map is not supported');
      end
    end
    function obj = subsasgn(obj, s, v)
      key = s.subs{1};
      idx = obj.findKey(key);
      if idx == 0
        obj.keys{end+1} = key;
        obj.vals{end+1} = v;
      else
        obj.vals{idx} = v;
      end
    end
    function idx = findKey(obj, key)
      idx = 0;
      for k = 1:numel(obj.keys)
        if isequal(obj.keys{k}, key)
          idx = k;
          return;
        end
      end
    end
    function c = Count(obj)
      c = numel(obj.keys);
    end
    function tf = isKey(obj, key)
      tf = obj.findKey(key) ~= 0;
    end
    function k = KeyList(obj)
      k = obj.keys;
    end
    function v = ValueList(obj)
      v = obj.vals;
    end
    function obj = removeKey(obj, key)
      idx = obj.findKey(key);
      if idx ~= 0
        obj.keys(idx) = [];
        obj.vals(idx) = [];
      end
    end
  end
end
