function tf = istimetable(x)
% ISTIMETABLE  True when x is a timetable descriptor.
tf = isstruct(x) && isfield(x, 'Time') && isfield(x, 'Data');
end
