function frame = read(v, index)
%READ Reads a frame from a VideoReader object.
%   READ(V, INDEX) reads the 1-based INDEX-th frame as a uint8 HxWx3 array.
%   READ(V) reads the next sequential frame and advances the reader cursor.

    if ~isa(v, 'VideoReader')
        error('Adytum:InvalidArgument', 'read requires a VideoReader object');
    end
    if nargin < 2
        frame = v.read();
    else
        frame = v.read(index);
    end
end
