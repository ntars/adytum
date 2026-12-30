classdef MException
  properties
    identifier
    message
    stack
  end
  methods
    function obj = MException(id, msg)
      if nargin >= 1
        obj.identifier = id;
      end
      if nargin >= 2
        obj.message = msg;
      end
    end
    function s = getReport(obj, style)
      if nargin < 2
        style = 'basic';
      end
      id = obj.identifier;
      msg = obj.message;
      if isempty(id)
        id = 'Adytum:Error';
      end
      s = sprintf('Error using MException\n%s\nError: %s', msg, id);
    end
  end
end
