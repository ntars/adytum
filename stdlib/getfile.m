function name = getfile(v)
%GETFILE Returns the source file name of a VideoReader object.
%   GETFILE(V) returns the path passed to the VideoReader constructor.

    if ~isa(v, 'VideoReader')
        error('Adytum:InvalidArgument', 'getfile requires a VideoReader object');
    end
    name = v.getfile();
end
