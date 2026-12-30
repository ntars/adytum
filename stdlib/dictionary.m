classdef dictionary
  properties
    ks = {};
    vals = {};
  end
  methods
    function obj = dictionary(ks, vs)
      if nargin >= 1
        if iscell(ks)
          obj.ks = ks;
        else
          obj.ks = num2cell(ks);
        end
        if nargin >= 2
          if iscell(vs)
            obj.vals = vs;
          else
            obj.vals = num2cell(vs);
          end
        else
          obj.vals = cell(size(obj.ks));
        end
      end
    end
    function r = subsref(obj, s)
      if strcmp(s.type, '()')
        key = s.subs{1};
        idx = obj.findKey(key);
        if idx == 0
          error('Adytum:Dictionary:NoKey', 'The specified key is not present in this dictionary.');
        end
        r = obj.vals{idx};
      else
        error('Adytum:Dictionary:Unsupported', 'dot indexing on dictionary is not supported');
      end
    end
    function obj = subsasgn(obj, s, v)
      key = s.subs{1};
      idx = obj.findKey(key);
      if idx == 0
        obj.ks{end+1} = key;
        obj.vals{end+1} = v;
      else
        obj.vals{idx} = v;
      end
    end
    function idx = findKey(obj, key)
      idx = 0;
      for k = 1:numel(obj.ks)
        if dicteq(obj.ks{k}, key)
          idx = k;
          return;
        end
      end
    end
    function k = keys(obj)
      k = obj.ks;
    end
    function v = values(obj)
      v = obj.vals;
    end
    function tf = isKey(obj, key)
      tf = obj.findKey(key) ~= 0;
    end
  end
end
