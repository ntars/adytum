classdef onCleanup < handle
%ONCLEANUP Handle object whose callback runs when the object is deleted.
%   C = ONCLEANUP(FN) creates a cleanup object.  FN may be a function handle,
%   a callable object, or a character/string expression.  Deleting C (or
%   clearing it from a workspace / returning from the owning function) invokes
%   FN exactly once.  Repeat delete calls are idempotent.

    properties
        Callback = []
        Executed = false
    end

    methods
        function obj = onCleanup(fn)
            if nargin ~= 1
                error('Adytum:InvalidArgument', 'onCleanup requires exactly one callback argument');
            end
            if isa(fn, 'function_handle')
                % Callable function handle.
            elseif ischar(fn) || isstring(fn)
                text = char(fn);
                if isempty(strtrim(text))
                    error('Adytum:InvalidArgument', 'onCleanup expression must not be empty');
                end
            elseif isobject(fn)
                fns = methods(fn);
                if ~any(strcmp(fns, 'subsref')) && ~any(strcmp(fns, 'feval'))
                    error('Adytum:InvalidArgument', 'onCleanup object argument is not callable');
                end
            else
                error('Adytum:InvalidArgument', 'onCleanup callback must be a function handle, callable object, or string expression');
            end
            obj.Callback = fn;
            obj.Executed = false;
        end

        function delete(obj)
            if obj.Executed
                return;
            end
            obj.Executed = true;
            cb = obj.Callback;
            if isempty(cb)
                return;
            end
            try
                if isa(cb, 'function_handle')
                    feval(cb);
                elseif ischar(cb) || isstring(cb)
                    eval(char(cb));
                else
                    cb();
                end
            catch err
                error('Adytum:CallbackError', 'onCleanup callback failed (%s): %s', err.identifier, err.message);
            end
        end

        function disp(obj)
            if obj.Executed
                state = 'executed';
            else
                state = 'pending';
            end
            fprintf('onCleanup object (%s)\n', state);
        end
    end
end
