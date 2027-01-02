classdef VideoReader < handle
%VIDEOREADER Bounded pure-Rust reader for animated GIF and uncompressed RGB24 AVI.
%   V = VIDEOREADER(FILENAME) opens a video file and exposes Width, Height,
%   FrameRate, NumberOfFrames, Duration and Name. Use READ(V, INDEX) or
%   READ(V), HASFRAME(V) and GETFILE(V) to access frames sequentially.

    properties
        Width = 0
        Height = 0
        FrameRate = 0
        NumberOfFrames = 0
        Duration = 0
        Name = ''
        SourcePath = ''
        Cursor = 0
    end
    methods
        function obj = VideoReader(filename)
            if nargin ~= 1
                error('Adytum:InvalidArgument', 'VideoReader requires a filename');
            end
            meta = video_reader_probe(filename);
            obj.Width = double(meta.Width);
            obj.Height = double(meta.Height);
            obj.FrameRate = double(meta.FrameRate);
            obj.NumberOfFrames = double(meta.NumberOfFrames);
            obj.Duration = double(meta.Duration);
            [~, base, ext] = fileparts(char(filename));
            obj.Name = [base ext];
            obj.SourcePath = char(filename);
            obj.Cursor = 0;
        end

        function frame = read(obj, index)
            if nargin < 2
                index = obj.Cursor + 1;
            end
            if ~isscalar(index) || index < 1 || index > obj.NumberOfFrames
                frame = [];
                return;
            end
            frame = video_reader_frame(obj.SourcePath, index);
            if nargin < 2
                obj.Cursor = index;
            end
        end

        function tf = hasFrame(obj)
            tf = obj.Cursor < obj.NumberOfFrames;
        end

        function name = getfile(obj)
            name = obj.SourcePath;
        end
    end
end
