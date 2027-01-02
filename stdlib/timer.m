classdef timer < handle
%TIMER Headless deterministic timer object.
%   T = TIMER('Name', value, ...) creates a timer.  In Adytum timers are
%   synchronous and headless: START runs StartFcn, TimerFcn exactly
%   TasksToExecute times, then StopFcn before returning.  Period is recorded
%   for compatibility but no real time is waited and no background thread is
%   created.

    properties
        Name = 'timer'
        Period = 1
        StartFcn = []
        StopFcn = []
        TimerFcn = []
        ExecutionMode = 'singleShot'
        TasksToExecute = 1
        TasksExecuted = 0
        Running = false
    end

    properties
        Deleted = false
    end

    methods
        function obj = timer(varargin)
            if mod(nargin, 2) ~= 0
                error('Adytum:InvalidArgument', 'timer expects property name/value pairs');
            end
            for k = 1:2:nargin
                name = varargin{k};
                value = varargin{k + 1};
                if ~(ischar(name) || isstring(name))
                    error('Adytum:InvalidArgument', 'timer property name must be text');
                end
                nm = char(name);
                if strcmpi(nm, 'Name')
                    if ~(ischar(value) || isstring(value)) || isempty(strtrim(char(value)))
                        error('Adytum:InvalidArgument', 'timer Name must be nonempty text');
                    end
                    obj.Name = char(value);
                elseif strcmpi(nm, 'Period')
                    if ~isnumeric(value) || ~isscalar(value) || ~isfinite(double(value)) || double(value) <= 0
                        error('Adytum:InvalidArgument', 'timer Period must be a positive finite scalar');
                    end
                    obj.Period = double(value);
                elseif strcmpi(nm, 'ExecutionMode')
                    if ~(ischar(value) || isstring(value))
                        error('Adytum:InvalidArgument', 'timer ExecutionMode must be text');
                    end
                    mode = char(value);
                    if ~strcmpi(mode, 'singleShot') && ~strcmpi(mode, 'fixedRate') && ~strcmpi(mode, 'fixedDelay') && ~strcmpi(mode, 'alignToNow')
                        error('Adytum:InvalidArgument', 'timer ExecutionMode must be singleShot, fixedRate, fixedDelay, or alignToNow');
                    end
                    if strcmpi(mode, 'singleShot')
                        obj.ExecutionMode = 'singleShot';
                    elseif strcmpi(mode, 'fixedRate')
                        obj.ExecutionMode = 'fixedRate';
                    elseif strcmpi(mode, 'fixedDelay')
                        obj.ExecutionMode = 'fixedDelay';
                    else
                        obj.ExecutionMode = 'alignToNow';
                    end
                elseif strcmpi(nm, 'TasksToExecute')
                    if ~isnumeric(value) || ~isscalar(value) || ~isfinite(double(value)) || double(value) ~= floor(double(value)) || double(value) < 1 || double(value) > 1000
                        error('Adytum:InvalidArgument', 'timer TasksToExecute must be an integer scalar from 1 to 1000');
                    end
                    obj.TasksToExecute = double(value);
                elseif strcmpi(nm, 'StartFcn')
                    obj.checkCallback(value, 'StartFcn');
                    obj.StartFcn = value;
                elseif strcmpi(nm, 'StopFcn')
                    obj.checkCallback(value, 'StopFcn');
                    obj.StopFcn = value;
                elseif strcmpi(nm, 'TimerFcn')
                    obj.checkCallback(value, 'TimerFcn');
                    obj.TimerFcn = value;
                elseif strcmpi(nm, 'TasksExecuted') || strcmpi(nm, 'Running') || strcmpi(nm, 'Deleted')
                    error('Adytum:InvalidArgument', 'timer property %s is read-only', nm);
                else
                    error('Adytum:InvalidArgument', 'Unknown timer property "%s"', nm);
                end
            end
            obj.TasksExecuted = 0;
            obj.Running = false;
            obj.Deleted = false;
        end

        function start(obj)
            if obj.Deleted
                error('Adytum:InvalidOperation', 'timer has been deleted');
            end
            if obj.Running
                error('Adytum:InvalidOperation', 'timer is already running');
            end
            obj.Running = true;
            obj.TasksExecuted = 0;
            try
                if ~isempty(obj.StartFcn)
                    obj.runCallback(obj.StartFcn);
                end
                for k = 1:obj.TasksToExecute
                    if ~obj.Running
                        break;
                    end
                    if ~isempty(obj.TimerFcn)
                        obj.runCallback(obj.TimerFcn);
                    end
                    obj.TasksExecuted = obj.TasksExecuted + 1;
                end
                if ~isempty(obj.StopFcn)
                    obj.runCallback(obj.StopFcn);
                end
                obj.Running = false;
            catch err
                obj.Running = false;
                if ~isempty(obj.StopFcn)
                    try
                        obj.runCallback(obj.StopFcn);
                    catch stopErr
                        % Preserve the original timer callback failure.
                    end
                end
                rethrow(err);
            end
        end

        function stop(obj)
            obj.Running = false;
        end

        function wait(obj)
            if ~obj.Running && obj.TasksExecuted == 0
                obj.start();
            end
        end

        function delete(obj)
            if obj.Deleted
                return;
            end
            obj.Deleted = true;
            obj.Running = false;
        end

        function disp(obj)
            fprintf('timer object: %s\n', obj.Name);
            fprintf('  Period: %g  ExecutionMode: %s\n', obj.Period, obj.ExecutionMode);
            fprintf('  TasksExecuted: %d of %d  Running: %d\n', obj.TasksExecuted, obj.TasksToExecute, obj.Running);
        end
    end

    methods
        function checkCallback(obj, value, prop)
            if isempty(value)
                return;
            end
            if isa(value, 'function_handle')
                return;
            end
            if ischar(value) || isstring(value)
                if isempty(strtrim(char(value)))
                    error('Adytum:InvalidArgument', 'timer %s expression must not be empty', prop);
                end
                return;
            end
            if isobject(value)
                fns = methods(value);
                if any(strcmp(fns, 'subsref')) || any(strcmp(fns, 'feval'))
                    return;
                end
            end
            error('Adytum:InvalidArgument', 'timer %s must be a function handle, callable object, or string expression', prop);
        end

        function runCallback(obj, cb)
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
                error('Adytum:CallbackError', 'timer callback failed (%s): %s', err.identifier, err.message);
            end
        end
    end
end
