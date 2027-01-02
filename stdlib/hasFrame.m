function tf = hasFrame(v)
%HASFRAME True while sequential reads remain available.
%   HASFRAME(V) returns true when READ(V) can return another frame.

    if ~isa(v, 'VideoReader')
        error('Adytum:InvalidArgument', 'hasFrame requires a VideoReader object');
    end
    tf = v.hasFrame();
end
