classdef Map < handle
  properties
    ks = {}
    vs = {}
    Count = 0
  end
  methods
    function obj = Map(varargin)
      obj.ks = {};
      obj.vs = {};
      obj.Count = 0;
      if nargin == 0
        return;
      end
      if (ischar(varargin{1}) || isstring(varargin{1})) && ...
         (strcmpi(char(varargin{1}), 'KeyType') || strcmpi(char(varargin{1}), 'ValueType') || strcmpi(char(varargin{1}), 'UniformValues'))
        return;
      end
      ks = varargin{1};
      if iscell(ks)
        obj.ks = ks;
      else
        obj.ks = num2cell(ks);
      end
      if nargin < 2
        obj.vs = cell(size(obj.ks));
      else
        vs = varargin{2};
        if iscell(vs)
          obj.vs = vs;
        else
          obj.vs = num2cell(vs);
        end
      end
      obj.Count = numel(obj.ks);
    end
    function r = subsref(obj, s)
      if strcmp(s.type, '()')
        if numel(s.subs) == 0
          r = obj.Count;
          return;
        end
        key = s.subs{1};
        idx = obj.findKey(key);
        if idx == 0
          error('MATLAB:Containers:Map:NoKey', 'The specified key is not present in this container.');
        end
        r = obj.vs{idx};
      else
        error('Adytum:MapUnsupported', 'dot indexing on containers.Map is not supported');
      end
    end
    function obj = subsasgn(obj, s, v)
      key = s.subs{1};
      idx = obj.findKey(key);
      if idx == 0
        obj.ks{end+1} = key;
        obj.vs{end+1} = v;
        obj.Count = obj.Count + 1;
      else
        obj.vs{idx} = v;
      end
    end
    function idx = findKey(obj, key)
      idx = 0;
      for k = 1:numel(obj.ks)
        if isequal(obj.ks{k}, key)
          idx = k;
          return;
        end
      end
    end
    function k = keys(obj)
      k = obj.ks;
    end
    function v = values(obj)
      v = obj.vs;
    end
    function tf = isKey(obj, key)
      tf = obj.findKey(key) ~= 0;
    end
    function obj = remove(obj, key)
      idx = obj.findKey(key);
      if idx == 0
        error('MATLAB:Containers:Map:NoKey', 'The specified key is not present in this container.');
      end
      obj.ks(idx) = [];
      obj.vs(idx) = [];
      obj.Count = obj.Count - 1;
    end
    function obj = removeKey(obj, key)
      obj = obj.remove(key);
    end
    function n = numEntries(obj)
      n = obj.Count;
    end
    function n = length(obj)
      n = obj.Count;
    end
    function tf = isempty(obj)
      tf = obj.Count == 0;
    end
    function k = KeyList(obj)
      k = obj.ks;
    end
    function v = ValueList(obj)
      v = obj.vs;
    end
  end
end
