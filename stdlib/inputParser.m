classdef inputParser < handle
  properties
    Required = {};
    Optional = {};
    OptDefaults = {};
    Params = {};
    ParamDefaults = {};
    Results = struct();
    UsingDefaults = {};
  end
  methods
    function obj = inputParser()
    end
    function obj = addRequired(obj, name)
      obj.Required{end + 1} = name;
    end
    function obj = addOptional(obj, name, def)
      if nargin < 3
        def = [];
      end
      obj.Optional{end + 1} = name;
      obj.OptDefaults{end + 1} = def;
    end
    function obj = addParameter(obj, name, def)
      if nargin < 3
        def = [];
      end
      obj.Params{end + 1} = name;
      obj.ParamDefaults{end + 1} = def;
    end
    function obj = parse(obj, varargin)
      args = varargin;
      obj.Results = struct();
      obj.UsingDefaults = {};
      ri = 1;
      for i = 1:numel(obj.Required)
        obj.Results.(obj.Required{i}) = args{ri};
        ri = ri + 1;
      end
      for i = 1:numel(obj.Optional)
        if ri <= numel(args)
          obj.Results.(obj.Optional{i}) = args{ri};
          ri = ri + 1;
        else
          obj.Results.(obj.Optional{i}) = obj.OptDefaults{i};
          obj.UsingDefaults{end + 1} = obj.Optional{i};
        end
      end
      given = {};
      while ri + 1 <= numel(args)
        nm = args{ri};
        obj.Results.(nm) = args{ri + 1};
        given{end + 1} = nm;
        ri = ri + 2;
      end
      for i = 1:numel(obj.Params)
        found = false;
        for j = 1:numel(given)
          if strcmp(given{j}, obj.Params{i})
            found = true;
          end
        end
        if ~found
          obj.Results.(obj.Params{i}) = obj.ParamDefaults{i};
          obj.UsingDefaults{end + 1} = obj.Params{i};
        end
      end
    end
  end
end
