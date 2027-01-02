function m = matfile(filename)
% MATFILE  Create a struct wrapper for a MAT file.
%   M = MATFILE(FILENAME) returns a scalar struct with Properties.Source
%   set to FILENAME, for use with MATFILE_READ / MATFILE_WRITE.
%   Adytum deliberately uses a plain struct wrapper rather than a dynamic
%   matlab.io.MatFile object; properties are accessed via helper functions.
if nargin ~= 1 || (~ischar(filename) && ~isstring(filename))
    error('Adytum:InvalidArgument', 'matfile: FILENAME must be a char or string scalar.');
end
m = struct('Properties', struct('Source', char(filename)));
end
